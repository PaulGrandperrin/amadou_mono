use std::cmp;
use std::fmt::Debug;
use std::sync::atomic::{AtomicBool, Ordering};

use amadou_common_lib::newtypes::bytes_of::BytesOf;
use amadou_common_lib::rpc::{
  ProfileBirthSex, ProfileGender, ProfileSexGender, QueryBirthSex, QueryGender, QuerySexGender,
  UserMasterkeySealed, UserMatchingProfile, UserMatchingQuery, UserSecretDataSealed,
};
use borsh::{BorshDeserialize, BorshSerialize};
use color_eyre::eyre::{self, bail, OptionExt};
use data_encoding::HEXUPPER;
use foundationdb::options::{self, StreamingMode};
use foundationdb::tuple::{Element, TupleUnpack};
use foundationdb::RangeOption;
use foundationdb::{directory::DirectorySubspace, tuple::TuplePack};
use futures::TryStreamExt;
use num_derive::{FromPrimitive, ToPrimitive};
use num_traits::FromPrimitive;
use num_traits::ToPrimitive;
use opaque_ke::rand::rngs::StdRng;
use opaque_ke::rand::{Rng, SeedableRng};
use tracing::{error, instrument};

use super::geospatial;

pub struct Txn {
  inner: Option<foundationdb::Transaction>,
  dss: DirectorySubspace,
  dirty: AtomicBool,
}

impl Drop for Txn {
  fn drop(&mut self) {
    if self.inner.is_some() && self.dirty.load(Ordering::SeqCst) {
      tracing::warn!("Dirty transaction neither committed nor canceled (probably because of an error interrupting the request)");
    }
  }
}

#[must_use]
pub enum CreateUserRet {
  Created,
  EMailAlreadyRegistered,
  UserIDAlreaderRegistered,
}

impl Txn {
  pub fn from_parts(inner: foundationdb::Transaction, dss: DirectorySubspace) -> Self {
    Self {
      inner: Some(inner),
      dss,
      dirty: AtomicBool::new(false),
    }
  }

  fn ref_inner(&self) -> &foundationdb::Transaction {
    self.inner.as_ref().unwrap() // can't logically be empty
  }

  fn take_inner(&mut self) -> foundationdb::Transaction {
    self.inner.take().unwrap() // can't logically be empty
  }

  fn dirty(&self) {
    self.dirty.store(true, Ordering::SeqCst);
  }

  pub async fn commit(mut self) -> eyre::Result<()> {
    if self.dirty.load(Ordering::SeqCst) {
      self
        .take_inner()
        .commit()
        .await
        .map_err(|e| eyre::eyre!("Transaction failed: {}", e))?;
    } else {
      tracing::warn!("Commit on clean transaction");
    }
    Ok(())
  }

  pub fn cancel(mut self) {
    if self.dirty.load(Ordering::SeqCst) {
      self.take_inner().cancel();
    } else {
      tracing::warn!("Cancel on clean transaction");
    }
  }

  fn set(&self, key: &(impl TuplePack + Debug), value: &[u8]) {
    tracing::trace!("Inserting key: {:?}, value: {:?}", key, value);
    self.dirty();
    self.ref_inner().set(&self.dss.pack(key), value);
  }

  fn atomic_add_u64(&self, key: &(impl TuplePack + Debug), value: u64) {
    tracing::trace!("Atomic add to key: {:?}, value: {:?}", key, value);
    self.dirty();
    self.ref_inner().atomic_op(
      &self.dss.pack(key),
      &value.to_be_bytes(),
      options::MutationType::Add,
    );
  }

  fn delete(&self, key: &(impl TuplePack + Debug)) {
    tracing::trace!("Deleting key: {:?}", key);
    self.dirty();
    self.ref_inner().clear(&self.dss.pack(key));
  }

  async fn get(&self, key: &(impl TuplePack + Debug)) -> eyre::Result<Option<Vec<u8>>> {
    let value = self
      .ref_inner()
      .get(&self.dss.pack(key), false)
      .await
      .map_err(|e| eyre::eyre!("Transaction failed: {}", e))?;
    let value = value.map(|v| v.to_vec());
    tracing::trace!("Retrieved key: {:?}, value: {:?}", key, value);
    Ok(value)
  }

  async fn get_with_conv_opt<T: TryFrom<Vec<u8>>, U, F: FnOnce(T) -> Option<U>>(
    &self,
    key: &(impl TuplePack + Debug),
    f: F,
  ) -> eyre::Result<Option<U>> {
    self.get_with_conv(key, f).await.map(Option::flatten)
  }

  async fn get_with_conv_res<
    T: TryFrom<Vec<u8>>,
    U,
    F: FnOnce(T) -> Result<U, E>,
    E: Into<eyre::Report>,
  >(
    &self,
    key: &(impl TuplePack + Debug),
    f: F,
  ) -> eyre::Result<Option<U>> {
    self
      .get_with_conv(key, |e| f(e).map_err(E::into))
      .await
      .map(Option::transpose)
      .and_then(|r| r)
  }

  #[instrument(skip(self, f))]
  async fn get_with_conv<T: TryFrom<Vec<u8>>, U, F: FnOnce(T) -> U>(
    &self,
    key: &(impl TuplePack + Debug),
    f: F,
  ) -> eyre::Result<Option<U>> {
    self
      .get(key)
      .await?
      .map(|v| {
        v.try_into()
          .map_err(|_| eyre::eyre!("TryInto conversion failed"))
          .map(|v| f(v))
      })
      .transpose()
  }

  async fn _get_range(
    &self,
    start: &[u8],
    end: &[u8],
    snapshot: bool,
  ) -> eyre::Result<Vec<(Vec<u8>, Vec<u8>)>> {
    let opt = RangeOption {
      limit: None,
      mode: StreamingMode::WantAll,
      ..RangeOption::from((start, end))
    };
    let stream = self.ref_inner().get_ranges_keyvalues(opt, snapshot); // TODO use get_ranges() which is supposed to be slightly faster
    let iter = stream
      .map_ok(|kv| {
        tracing::trace!("Retrieved key: {:?}, value: {:?}", kv.key(), kv.value());
        (kv.key().to_vec(), kv.value().to_vec())
      })
      .try_collect::<Vec<_>>()
      .await?;

    Ok(iter)
  }

  async fn get_range(
    &self,
    start: &(impl TuplePack + Debug),
    end: &(impl TuplePack + Debug),
    snapshot: bool,
  ) -> eyre::Result<Vec<(Vec<u8>, Vec<u8>)>> {
    let start = self.dss.pack(start);
    let end = self.dss.pack(end);

    self._get_range(&start, &end, snapshot).await
  }

  fn _prefix_tuple_to_range(
    &self,
    prefix: &(impl TuplePack + Debug),
  ) -> eyre::Result<(Vec<u8>, Vec<u8>)> {
    let mut prefix = self.dss.pack(prefix);
    let start = prefix.clone();
    let _term_byte = prefix.pop_if(|last| *last == 0x00); // remove the \x00 added for terminating the variable length data (string or bytes)

    // if term_byte.is_none() {
    //   bail!("Key must end with 0xFF: last element of tuple must be of variable length like String and Bytes");
    // }

    while prefix.pop_if(|last| *last == 0xFF).is_some() {}

    if let Some(last) = prefix.last_mut() {
      *last += 1;
    } else {
      bail!("Key must contain at least one byte not equal to 0xFF");
    }

    Ok((start, prefix))
  }

  async fn get_starts_with(
    &self,
    prefix: &(impl TuplePack + Debug),
    snapshot: bool,
  ) -> eyre::Result<Vec<(Vec<u8>, Vec<u8>)>> {
    let (start, end) = self._prefix_tuple_to_range(prefix)?;

    self._get_range(&start, &end, snapshot).await
  }

  /// returns previous value if the key didn't exist yet and was created with the given value
  /// a shame we can't do this in a single transaction: https://github.com/apple/foundationdb/wiki/Proposal:-compare_and_set-mutation
  async fn create(&self, key: &(impl TuplePack + Debug), value: &[u8]) -> eyre::Result<bool> {
    if self.get(key).await?.is_none() {
      self.set(key, value);
      Ok(true)
    } else {
      Ok(false)
    }
  }

  fn _element_to_pretty_string(e: Element) -> String {
    match e {
      Element::String(s) => format!("\"{}\"", s.to_string()),
      Element::Bytes(b) => format!("0x{}", HEXUPPER.encode(&b)),
      Element::Int(i) => i.to_string(),
      Element::Double(d) => d.to_string(),
      Element::Bool(b) => b.to_string(),
      Element::Nil => "null".to_string(),
      Element::Tuple(v) => v
        .into_iter()
        .map(Self::_element_to_pretty_string)
        .collect::<Vec<_>>()
        .join(" | "), // ·
      e @ _ => format!("{:?}", e),
    }
  }

  fn key_to_pretty_string(&self, key: &[u8]) -> eyre::Result<String> {
    Ok(Self::_element_to_pretty_string(self.dss.unpack(key)?))
  }

  // public api

  pub async fn debug_starts_with(&self, line: &str) -> eyre::Result<Vec<(String, String)>> {
    let split_line = line.split_ascii_whitespace().collect::<Vec<_>>();
    let res = match split_line.as_slice() {
      ["idx_email", email] => self.get_starts_with(&("idx_email", email), true).await?,
      ["idx_matching", date] => {
        self
          .get_starts_with(&("idx_matching", date.parse::<u16>()?), true)
          .await?
      }
      ["idx_matching", date, geo] => {
        self
          .get_starts_with(
            &(
              "idx_matching",
              date.parse::<u16>()?,
              HEXUPPER.decode(geo[2..].as_bytes())?,
            ),
            true,
          )
          .await?
      }
      ["idx_matching", date, geo, user_id] => {
        self
          .get_starts_with(
            &(
              "idx_matching",
              date.parse::<u16>()?,
              HEXUPPER.decode(geo[2..].as_bytes())?,
              HEXUPPER.decode(user_id[2..].as_bytes())?,
            ),
            true,
          )
          .await?
      }
      ["user_id", user_id] => {
        self
          .get_starts_with(
            &("user_id", HEXUPPER.decode(user_id[2..].as_bytes())?),
            true,
          )
          .await?
      }
      ["user_id", user_id, field] => {
        self
          .get_starts_with(
            &("user_id", HEXUPPER.decode(user_id[2..].as_bytes())?, field),
            true,
          )
          .await?
      }
      [prefix] => self.get_starts_with(prefix, true).await?,
      _ => {
        error!("invalid command");
        vec![]
      }
    };
    let res = res
      .into_iter()
      .map(|(k, v)| {
        Ok((
          self.key_to_pretty_string(&k)?,
          format!(
            "{}B 0x{}{}",
            v.len(),
            HEXUPPER.encode(&v[..(cmp::min(v.len(), 20))]),
            if v.len() > 20 { ".." } else { "" }
          ),
        ))
      })
      .collect::<eyre::Result<Vec<_>>>()?;

    Ok(res)
  }

  pub fn drop_database(&self) {
    #[cfg(not(debug_assertions))]
    panic!("Attempted to drop database in release mode !!!");
    self.dirty();
    self
      .ref_inner()
      .clear_range(&self.dss.range().0, &self.dss.range().1);
  }

  pub async fn create_opaque_setup(&self, key: &[u8]) -> eyre::Result<bool> {
    self.create(&"opaque_setup", key).await
  }

  pub async fn get_opaque_setup(&self) -> eyre::Result<Option<Vec<u8>>> {
    self.get(&"opaque_setup").await
  }

  pub async fn create_server_secret_key(&self, key: &[u8]) -> eyre::Result<bool> {
    self.create(&"server_secret", key).await
  }

  pub async fn get_server_secret_key(&self) -> eyre::Result<Option<Vec<u8>>> {
    self.get(&"server_secret").await
  }

  pub async fn get_counter(&self, name: &str) -> eyre::Result<Option<u64>> {
    self
      .get_with_conv(&("counter", &name), u64::from_le_bytes)
      .await
  }

  pub fn set_counter(&self, name: &str, value: u64) {
    self.set(&("counter", &name), &value.to_le_bytes());
  }

  pub async fn create_user(
    &self,
    user_id: &[u8],
    email: &str,
    secret_data: &BytesOf<UserSecretDataSealed>,
    matching_profile: &UserMatchingProfile,
  ) -> eyre::Result<CreateUserRet> {
    if self.get(&("idx_email", email, "user_id")).await?.is_some() {
      return Ok(CreateUserRet::EMailAlreadyRegistered);
    }

    if self.get(&("user_id", user_id, "email")).await?.is_some() {
      return Ok(CreateUserRet::UserIDAlreaderRegistered);
    }

    let before_email = self.update_idx_email_before(user_id).await?;
    // let before_search = self.update_idx_search_before(user_id).await?; // useless because at this point geoloc is None so no entry is created

    self.set(&("user_id", user_id, "email"), email.as_bytes());
    self.set_user_secret_data(user_id, secret_data);
    self
      .set_user_matching_profile(user_id, matching_profile)
      .await?;

    // self.update_idx_search_after(before_search).await?;
    self.update_idx_email_after(before_email).await?;

    Ok(CreateUserRet::Created)
  }

  pub async fn update_user_email(&self, user_id: &[u8], email: &str) -> eyre::Result<()> {
    // check that the new email is not already in use
    if let Some(old_user_id) = self.get(&("idx_email", email, "user_id")).await? {
      if old_user_id != user_id {
        return Err(eyre::eyre!("Email already in use"));
      }
    }

    let before = self.update_idx_email_before(user_id).await?;

    // create the new email association
    self.set(&("user_id", user_id, "email"), email.as_bytes());

    self.update_idx_email_after(before).await?;
    Ok(())
  }

  pub async fn get_user_id(&self, email: &str) -> eyre::Result<Option<Vec<u8>>> {
    self.get(&("idx_email", email, "user_id")).await
  }

  pub async fn get_user_email(&self, user_id: &[u8]) -> eyre::Result<String> {
    self
      .get_with_conv_res(&("user_id", user_id, "email"), String::from_utf8)
      .await?
      .ok_or_eyre("user_id not found")
  }

  pub async fn get_user_opaque_registration(
    &self,
    user_id: &[u8],
  ) -> eyre::Result<Option<Vec<u8>>> {
    self.get(&("user_id", user_id, "opaque_registration")).await
  }

  pub fn set_user_opaque_registration(&self, user_id: &[u8], opaque_registration: &[u8]) {
    self.set(
      &("user_id", user_id, "opaque_registration"),
      opaque_registration,
    );
  }

  pub async fn get_user_masterkey(
    &self,
    user_id: &[u8],
  ) -> eyre::Result<Option<BytesOf<UserMasterkeySealed>>> {
    self
      .get_with_conv(&("user_id", user_id, "masterkey"), Vec::<u8>::into)
      .await
  }

  pub fn set_user_masterkey(&self, user_id: &[u8], masterkey: &[u8]) {
    self.set(&("user_id", user_id, "masterkey"), masterkey);
  }

  pub async fn get_user_secret_data(
    &self,
    user_id: &[u8],
  ) -> eyre::Result<Option<BytesOf<UserSecretDataSealed>>> {
    self
      .get_with_conv(&("user_id", user_id, "secret_data"), Vec::<u8>::into)
      .await
  }

  pub fn set_user_secret_data(&self, user_id: &[u8], secret_data: &BytesOf<UserSecretDataSealed>) {
    self.set(&("user_id", user_id, "secret_data"), secret_data);
  }

  pub async fn get_user_geolocalisation(&self, user_id: &[u8]) -> eyre::Result<Option<(f64, f64)>> {
    let lat = self
      .get_with_conv(&("user_id", user_id, "geoloc_lat"), f64::from_be_bytes)
      .await?;
    let lng = self
      .get_with_conv(&("user_id", user_id, "geoloc_lng"), f64::from_be_bytes)
      .await?;

    Ok(lat.zip(lng))
  }

  pub async fn set_user_geolocalisation(
    &self,
    user_id: &[u8],
    geolocalisation: &Option<(f64, f64)>,
  ) -> eyre::Result<()> {
    let before = self.update_idx_matching_before(user_id).await?;
    if let Some(geolocalisation) = geolocalisation {
      self.set(
        &("user_id", user_id, "geoloc_lat"),
        &geolocalisation.0.to_be_bytes(),
      );
      self.set(
        &("user_id", user_id, "geoloc_lng"),
        &geolocalisation.1.to_be_bytes(),
      );
    } else {
      self.delete(&("user_id", user_id, "geoloc_lat"));
      self.delete(&("user_id", user_id, "geoloc_lng"));
    }
    self.update_idx_matching_after(before).await?;

    Ok(())
  }

  pub async fn set_user_matching_profile(
    &self,
    user_id: &[u8],
    profile: &UserMatchingProfile,
  ) -> eyre::Result<()> {
    let UserMatchingProfile {
      birth_year,
      sex_gender,
    } = profile;

    let before = self.update_idx_matching_before(user_id).await?;

    self.set(
      &("user_id", user_id, "matching_profile_birth_year"),
      &birth_year.to_be_bytes(),
    );
    self.set(
      &("user_id", user_id, "matching_profile_sex_gender"),
      &borsh::to_vec(sex_gender)?,
    );

    self.update_idx_matching_after(before).await?;

    Ok(())
  }

  pub async fn get_user_matching_profile(
    &self,
    user_id: &[u8],
  ) -> eyre::Result<Option<UserMatchingProfile>> {
    let birth_year = self
      .get_with_conv(
        &("user_id", user_id, "matching_profile_birth_year"),
        u16::from_be_bytes,
      )
      .await?;

    let sex_gender = self
      .get_with_conv_res(
        &("user_id", user_id, "matching_profile_sex_gender"),
        |v: Vec<_>| ProfileSexGender::try_from_slice(&v),
      )
      .await?;

    Ok(birth_year.and_then(|birth_year| {
      sex_gender.map(|sex_gender| UserMatchingProfile {
        birth_year,
        sex_gender,
      })
    }))
  }

  pub async fn set_user_matching_query(
    &self,
    user_id: &[u8],
    query: &UserMatchingQuery,
  ) -> eyre::Result<()> {
    let UserMatchingQuery {
      distance,
      birth_year_min,
      birth_year_max,
      sex_gender,
    } = query;

    let before = self.update_idx_matching_before(user_id).await?;

    self.set(
      &("user_id", user_id, "matching_query_distance"),
      &distance.to_be_bytes(),
    );
    self.set(
      &("user_id", user_id, "matching_query_birth_year_min"),
      &birth_year_min.to_be_bytes(),
    );
    self.set(
      &("user_id", user_id, "matching_query_birth_year_max"),
      &birth_year_max.to_be_bytes(),
    );
    self.set(
      &("user_id", user_id, "matching_query_sex_gender"),
      &borsh::to_vec(&sex_gender)?,
    );

    self.update_idx_matching_after(before).await?;

    Ok(())
  }

  pub async fn get_user_matching_query(
    &self,
    user_id: &[u8],
  ) -> eyre::Result<Option<UserMatchingQuery>> {
    let distance = self
      .get_with_conv(
        &("user_id", user_id, "matching_query_distance"),
        f64::from_be_bytes,
      )
      .await?;

    let birth_year_min = self
      .get_with_conv(
        &("user_id", user_id, "matching_query_birth_year_min"),
        u16::from_be_bytes,
      )
      .await?;

    let birth_year_max = self
      .get_with_conv(
        &("user_id", user_id, "matching_query_birth_year_max"),
        u16::from_be_bytes,
      )
      .await?;

    let sex_gender = self
      .get_with_conv_res(
        &("user_id", user_id, "matching_query_sex_gender"),
        |v: Vec<u8>| QuerySexGender::try_from_slice(&v),
      )
      .await?;

    Ok(distance.and_then(|distance| {
      birth_year_min.and_then(|birth_year_min| {
        birth_year_max.and_then(|birth_year_max| {
          sex_gender.map(|sex_gender| UserMatchingQuery {
            distance,
            birth_year_min,
            birth_year_max,
            sex_gender,
          })
        })
      })
    }))
  }

  pub fn set_user_search_batch_counter(&self, user_id: &[u8], value: u64) {
    self.set(
      &("user_id", user_id, "search_batch_counter"),
      &value.to_be_bytes(),
    );
  }

  pub async fn get_user_search_batch_counter(&self, user_id: &[u8]) -> eyre::Result<Option<u64>> {
    self
      .get_with_conv(
        &("user_id", user_id, "search_batch_counter"),
        u64::from_be_bytes,
      )
      .await
  }

  // indexes

  async fn update_idx_matching_before(&self, user_id: &[u8]) -> eyre::Result<UpdateIdxSearchState> {
    Ok(UpdateIdxSearchState {
      user_id: user_id.to_owned(),
      geolocalisation: self.get_user_geolocalisation(user_id).await?,
      matching_profile: self.get_user_matching_profile(user_id).await?,
      matching_query: self.get_user_matching_query(user_id).await?,
    })
  }

  async fn update_idx_matching_after(&self, before: UpdateIdxSearchState) -> eyre::Result<()> {
    let UpdateIdxSearchState {
      user_id,
      geolocalisation,
      matching_profile,
      matching_query,
    } = before;
    if let (Some((lat, lng)), Some(matching_profile), Some(matching_query)) =
      (geolocalisation, matching_profile, matching_query)
    {
      let geo = geospatial::coords_to_h3prefix(lat, lng)?;
      let idx_sex_gender =
        IdxSexGender::from((matching_profile.sex_gender, matching_query.sex_gender));
      self.delete(&(
        "idx_matching",
        idx_sex_gender,
        geo.as_slice(),
        "dist",
        matching_query.distance,
        &user_id,
      ));
    }

    let matching_profile = self.get_user_matching_profile(&user_id).await?;
    let matching_query = self.get_user_matching_query(&user_id).await?;
    let geolocalisation = self.get_user_geolocalisation(&user_id).await?;

    if let (Some((lat, lng)), Some(matching_profile), Some(matching_query)) =
      (geolocalisation, matching_profile, matching_query)
    {
      let geo = geospatial::coords_to_h3prefix(lat, lng)?;
      let idx_sex_gender = IdxSexGender::from((
        matching_profile.sex_gender.clone(),
        matching_query.sex_gender.clone(),
      ));
      let distance = matching_query.distance;
      let idx_matching_value = IdxMatchingValue {
        profile: matching_profile,
        query: matching_query,
      };

      self.set(
        &(
          "idx_matching",
          idx_sex_gender,
          geo.as_slice(),
          "dist",
          distance,
          &user_id,
        ),
        &borsh::to_vec(&idx_matching_value)?,
      );
    }

    Ok(())
  }

  pub async fn query_idx_search(
    &self,
    geolocalisation: (f64, f64),
    matching_profile: UserMatchingProfile,
    matching_query: UserMatchingQuery,
    batch_counter: u64,
  ) -> eyre::Result<Vec<Vec<u8>>> {
    let (lat, lng) = geolocalisation;

    let UserMatchingProfile {
      sex_gender: profile_sex_gender,
      ..
    } = matching_profile.clone();

    let UserMatchingQuery {
      distance: query_distance,
      sex_gender: query_sex_gender,
      ..
    } = matching_query.clone();

    // construct all the ranges/batch in the index that contain some part of the query's result
    let mut ranges = Vec::new();
    for idx_sex_gender in
      IdxSexGender::iter_from_sex_gender_prefs(&profile_sex_gender, &query_sex_gender)
    {
      for (geoprefix, geoprefix_distance) in
        geospatial::distance_search_to_geo_prefixes_and_distances(lat, lng, query_distance)?
      {
        ranges.push((idx_sex_gender.clone(), geoprefix, geoprefix_distance));
      }
    }

    // deterministically shuffle (=pseudorandomly sort) the ranges/batches
    let mut rng = StdRng::seed_from_u64(0);
    for i in (1..ranges.len()).rev() {
      let j = rng.gen_range(0..=i);
      ranges.swap(i, j);
    }

    if ranges.is_empty() {
      bail!("unexpected empty range list")
    }

    // select one range/batch using the user's batch counter
    let (idx_sex_gender, geoprefix, cell_distance) =
      ranges[(batch_counter % ranges.len() as u64) as usize].clone();

    let mut matched_user_ids = Vec::new();
    let kvs = self
      .get_range(
        &(
          "idx_matching",
          idx_sex_gender.clone(),
          geoprefix.clone(),
          "dist",
          cell_distance, // the people we query should also query as far as we are from them
        ),
        &(
          "idx_matching",
          idx_sex_gender.clone(),
          geoprefix.clone(),
          "dist",
          f64::INFINITY,
        ),
        true,
      )
      .await?;
    for (key, value) in kvs {
      // the index will overmatch by design, we need to filter out the surplus
      // we stored the matching profile and query of the indexed user in the value of the entry,
      // so use that to check for a reciprocal match
      let matched = IdxMatchingValue::try_from_slice(&value)?;

      // check if the 2 users are a fully reciprocal match
      if UserMatchingQuery::reciprocal_match(
        &matching_query,
        &matching_profile,
        &matched.query,
        &matched.profile,
      ) {
        // extract the user_id from the key
        let (_, _, _, _, _, user_id): (String, IdxSexGender, Vec<u8>, String, f64, Vec<u8>) =
          self.dss.unpack(&key)?;
        // add the user_id to the list of matches
        matched_user_ids.push(user_id);
      }
    }

    Ok(matched_user_ids)
  }

  async fn update_idx_email_before(&self, user_id: &[u8]) -> eyre::Result<UpdateIdxEmailState> {
    Ok(UpdateIdxEmailState {
      user_id: user_id.to_owned(),
      email: self.get(&("user_id", user_id, "email")).await?,
    })
  }

  async fn update_idx_email_after(&self, before: UpdateIdxEmailState) -> eyre::Result<()> {
    let UpdateIdxEmailState { user_id, email } = before;
    if let Some(email) = email {
      self.delete(&("idx_email", email, "user_id"));
    }
    let email = self.get_user_email(&user_id).await?;
    self.set(&("idx_email", email, "user_id"), &user_id);
    Ok(())
  }
}

// TODO wrap in version enum
#[derive(Debug, BorshSerialize, BorshDeserialize)]
struct IdxMatchingValue {
  profile: UserMatchingProfile,
  query: UserMatchingQuery,
}

#[derive(Debug)]
struct UpdateIdxEmailState {
  user_id: Vec<u8>,
  email: Option<Vec<u8>>,
}

#[derive(Debug)]
struct UpdateIdxSearchState {
  user_id: Vec<u8>,
  geolocalisation: Option<(f64, f64)>,
  matching_profile: Option<UserMatchingProfile>,
  matching_query: Option<UserMatchingQuery>,
}

#[derive(FromPrimitive, ToPrimitive, Debug, Clone)]
enum IdxSexGender {
  CisFemaleHetCis = 0, // cisgender female exclusively interested in cisgender males
  CisMaleHetCis = 1,   // cisgender male exclusively interested in cisgender females
  Other = 2,
}

impl From<(ProfileSexGender, QuerySexGender)> for IdxSexGender {
  fn from(value: (ProfileSexGender, QuerySexGender)) -> Self {
    match value {
      (
        ProfileSexGender {
          birth_sex: ProfileBirthSex::Female,
          gender: ProfileGender::Female,
        },
        QuerySexGender {
          birth_sex:
            QueryBirthSex {
              female: false,
              male: true,
              other_or_unspecified: false,
            },
          gender:
            QueryGender {
              female: false,
              male: true,
              other_or_unspecified: false,
            },
        },
      ) => Self::CisFemaleHetCis,
      (
        ProfileSexGender {
          birth_sex: ProfileBirthSex::Male,
          gender: ProfileGender::Male,
        },
        QuerySexGender {
          birth_sex:
            QueryBirthSex {
              female: true,
              male: false,
              other_or_unspecified: false,
            },
          gender:
            QueryGender {
              female: true,
              male: false,
              other_or_unspecified: false,
            },
        },
      ) => Self::CisMaleHetCis,
      _ => Self::Other,
    }
  }
}

impl IdxSexGender {
  fn iter_from_sex_gender_prefs(
    profile: &ProfileSexGender,
    query: &QuerySexGender,
  ) -> impl Iterator<Item = Self> {
    vec![
      (
        IdxSexGender::CisFemaleHetCis,
        matches!(
          (profile, query),
          (
            ProfileSexGender {
              birth_sex: ProfileBirthSex::Male,
              gender: ProfileGender::Male,
            },
            QuerySexGender {
              birth_sex: QueryBirthSex { female: true, .. },
              gender: QueryGender { female: true, .. },
            }
          )
        ),
      ),
      (
        IdxSexGender::CisMaleHetCis,
        matches!(
          (profile, query),
          (
            ProfileSexGender {
              birth_sex: ProfileBirthSex::Female,
              gender: ProfileGender::Female,
            },
            QuerySexGender {
              birth_sex: QueryBirthSex { male: true, .. },
              gender: QueryGender { male: true, .. },
            }
          )
        ),
      ),
      (
        IdxSexGender::Other,
        matches!(
          (profile, query),
          (
            // is transfemale
            ProfileSexGender {
              birth_sex: ProfileBirthSex::Male,
              gender: ProfileGender::Female,
            } | // or transmale
            ProfileSexGender {
              birth_sex: ProfileBirthSex::Female,
              gender: ProfileGender::Male,
            } | // or other birth sex
            ProfileSexGender {
              birth_sex: ProfileBirthSex::OtherOrUnspecified,
              gender: _,
            } | // or other genre
            ProfileSexGender {
              birth_sex: _,
              gender: ProfileGender::OtherOrUnspecified,
            },
            _
          ) | // or is cis female but is interested at least one category of non-cis men
          (
            ProfileSexGender {
              birth_sex: ProfileBirthSex::Female,
              gender: ProfileGender::Female,
            },
            QuerySexGender {
              birth_sex:
                QueryBirthSex { female: true, .. }
              | QueryBirthSex { other_or_unspecified: true, .. },
              ..
            } |
            QuerySexGender {
              gender:
                QueryGender { female: true, .. }
              | QueryGender { other_or_unspecified: true, .. },
              ..
            }
          ) | // or is cis male but is interested at least one category of non-cis women
          (
            ProfileSexGender {
              birth_sex: ProfileBirthSex::Male,
              gender: ProfileGender::Male,
            },
            QuerySexGender {
              birth_sex:
                QueryBirthSex { male: true, .. }
              | QueryBirthSex { other_or_unspecified: true, .. },
              ..
            } |
            QuerySexGender {
              gender:
                QueryGender { male: true, .. }
              | QueryGender { other_or_unspecified: true, .. },
              ..
            }
          )
        ),
      ),
    ]
    .into_iter()
    .filter_map(|(c, b)| b.then_some(c))
  }
}

impl TuplePack for IdxSexGender {
  fn pack<W: std::io::Write>(
    &self,
    w: &mut W,
    tuple_depth: foundationdb::tuple::TupleDepth,
  ) -> std::io::Result<foundationdb::tuple::VersionstampOffset> {
    TuplePack::pack(&self.to_u16(), w, tuple_depth)
  }
}

impl<'de> TupleUnpack<'de> for IdxSexGender {
  fn unpack(
    input: &'de [u8],
    tuple_depth: foundationdb::tuple::TupleDepth,
  ) -> foundationdb::tuple::PackResult<(&'de [u8], Self)> {
    TupleUnpack::unpack(input, tuple_depth)
      .map(|(s, u)| (s, Self::from_u16(u).expect("no overflow")))
  }
}
