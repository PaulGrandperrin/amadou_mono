use std::cmp;
use std::fmt::Debug;
use std::sync::atomic::{AtomicBool, Ordering};

use amadou_common_lib::newtypes::bytes_of::BytesOf;
use amadou_common_lib::rpc::{UserMasterkeySealed, UserSearchParameters, UserSecretDataSealed};
use color_eyre::eyre::{self, bail, OptionExt};
use data_encoding::HEXUPPER;
use foundationdb::options::{self, StreamingMode};
use foundationdb::tuple::Element;
use foundationdb::RangeOption;
use foundationdb::{directory::DirectorySubspace, tuple::TuplePack};
use futures::TryStreamExt;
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

  async fn get_with_conv_res<T: TryFrom<Vec<u8>>, U, F: FnOnce(T) -> eyre::Result<U>>(
    &self,
    key: &(impl TuplePack + Debug),
    f: F,
  ) -> eyre::Result<Option<U>> {
    self
      .get_with_conv(key, f)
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

  /// returns true if the key didn't exist yet and was created with the given value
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
      ["idx_search", date] => {
        self
          .get_starts_with(&("idx_search", date.parse::<u16>()?), true)
          .await?
      }
      ["idx_search", date, geo] => {
        self
          .get_starts_with(
            &(
              "idx_search",
              date.parse::<u16>()?,
              HEXUPPER.decode(geo[2..].as_bytes())?,
            ),
            true,
          )
          .await?
      }
      ["idx_search", date, geo, user_id] => {
        self
          .get_starts_with(
            &(
              "idx_search",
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
    let value = self
      .get(&("counter", &name))
      .await?
      .map(|v| v.try_into().map(u64::from_le_bytes))
      .transpose()
      .map_err(|_| eyre::eyre!("Invalid counter format"))?;

    Ok(value)
  }

  pub fn set_counter(&self, name: &str, value: u64) {
    self.set(&("counter", &name), &value.to_le_bytes());
  }

  pub async fn create_user(
    &self,
    user_id: &[u8],
    email: &str,
    secret_data: &BytesOf<UserSecretDataSealed>,
    birth_year: u16,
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
    self.set_user_birth_year(user_id, birth_year).await?;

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
    let value = self.get(&("user_id", user_id, "email")).await?;
    let value = value.ok_or_else(|| eyre::eyre!("User ID not found"))?;
    String::from_utf8(value).map_err(|_| eyre::eyre!("Invalid UTF-8"))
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
      .get(&("user_id", user_id, "masterkey"))
      .await
      .map(|o| o.map(Into::into))
  }

  pub fn set_user_masterkey(&self, user_id: &[u8], masterkey: &[u8]) {
    self.set(&("user_id", user_id, "masterkey"), masterkey);
  }

  pub async fn get_user_secret_data(
    &self,
    user_id: &[u8],
  ) -> eyre::Result<Option<BytesOf<UserSecretDataSealed>>> {
    self
      .get(&("user_id", user_id, "secret_data"))
      .await
      .map(|o| o.map(Into::into))
  }

  pub fn set_user_secret_data(&self, user_id: &[u8], secret_data: &BytesOf<UserSecretDataSealed>) {
    self.set(&("user_id", user_id, "secret_data"), secret_data);
  }

  pub async fn get_user_geolocalisation(&self, user_id: &[u8]) -> eyre::Result<Option<(f64, f64)>> {
    let lat = self
      .get(&("user_id", user_id, "geoloc_lat"))
      .await?
      .map(|v| {
        v.try_into()
          .map_err(|_| eyre::eyre!("Invalid latitude format"))
          .map(f64::from_be_bytes)
      })
      .transpose()?;
    let lng = self
      .get(&("user_id", user_id, "geoloc_lng"))
      .await?
      .map(|v| {
        v.try_into()
          .map_err(|_| eyre::eyre!("Invalid longitude format"))
          .map(f64::from_be_bytes)
      })
      .transpose()?;
    Ok(lat.zip(lng))
  }

  pub async fn set_user_geolocalisation(
    &self,
    user_id: &[u8],
    geolocalisation: &Option<(f64, f64)>,
  ) -> eyre::Result<()> {
    let before = self.update_idx_search_before(user_id).await?;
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
    self.update_idx_search_after(before).await?;

    Ok(())
  }

  pub async fn set_user_birth_year(&self, user_id: &[u8], birth_year: u16) -> eyre::Result<()> {
    let before = self.update_idx_search_before(user_id).await?;
    self.set(
      &("user_id", user_id, "birth_year"),
      &birth_year.to_be_bytes(),
    );
    self.update_idx_search_after(before).await?;

    Ok(())
  }

  pub async fn get_user_birth_year(&self, user_id: &[u8]) -> eyre::Result<Option<u16>> {
    let value = self.get(&("user_id", user_id, "birth_year")).await?;
    let value: Option<_> = value
      .map(|v| {
        v.try_into()
          .map_err(|_| eyre::eyre!("Invalid birth year format"))
          .map(u16::from_be_bytes)
      })
      .transpose()?;
    Ok(value)
  }

  pub async fn set_user_search_parameters(
    &self,
    user_id: &[u8],
    parameters: UserSearchParameters,
  ) -> eyre::Result<()> {
    let UserSearchParameters {
      distance,
      birth_year_min,
      birth_year_max,
    } = parameters;

    self.set(
      &("user_id", user_id, "search_distance"),
      &distance.to_be_bytes(),
    );
    self.set(
      &("user_id", user_id, "search_birth_year_min"),
      &birth_year_min.to_be_bytes(),
    );
    self.set(
      &("user_id", user_id, "search_birth_year_max"),
      &birth_year_max.to_be_bytes(),
    );

    Ok(())
  }

  pub async fn get_user_search_parameters(
    &self,
    user_id: &[u8],
  ) -> eyre::Result<UserSearchParameters> {
    let distance = self
      .get(&("user_id", user_id, "search_distance"))
      .await?
      .ok_or_eyre(eyre::eyre!("distance not found"))?
      .try_into()
      .map(f64::from_be_bytes)
      .map_err(|_| eyre::eyre!("Invalid distance format"))?;
    let birth_year_min = self
      .get(&("user_id", user_id, "search_birth_year_min"))
      .await?
      .ok_or_eyre(eyre::eyre!("search_birth_year_min not found"))?
      .try_into()
      .map(u16::from_be_bytes)
      .map_err(|_| eyre::eyre!("Invalid birth year format"))?;
    let birth_year_max = self
      .get(&("user_id", user_id, "search_birth_year_max"))
      .await?
      .ok_or_eyre(eyre::eyre!("search_birth_year_max not found"))?
      .try_into()
      .map(u16::from_be_bytes)
      .map_err(|_| eyre::eyre!("Invalid birth year format"))?;
    Ok(UserSearchParameters {
      distance,
      birth_year_min,
      birth_year_max,
    })
  }

  pub fn set_user_search_batch_counter(&self, user_id: &[u8], value: u64) {
    self.set(
      &("user_id", user_id, "search_batch_counter"),
      &value.to_be_bytes(),
    );
  }

  pub async fn get_user_search_batch_counter(&self, user_id: &[u8]) -> eyre::Result<Option<u64>> {
    let value = self
      .get(&("user_id", user_id, "search_batch_counter"))
      .await?;
    let value: Option<_> = value
      .map(|v| {
        v.try_into()
          .map_err(|_| eyre::eyre!("Invalid birth year format"))
          .map(u64::from_be_bytes)
      })
      .transpose()?;
    Ok(value)
  }

  // indexes

  async fn update_idx_search_before(&self, user_id: &[u8]) -> eyre::Result<UpdateIdxSearchState> {
    Ok(UpdateIdxSearchState {
      user_id: user_id.to_owned(),
      birth_year: self.get_user_birth_year(user_id).await?,
      geolocalisation: self.get_user_geolocalisation(user_id).await?,
    })
  }

  async fn update_idx_search_after(&self, before: UpdateIdxSearchState) -> eyre::Result<()> {
    let UpdateIdxSearchState {
      user_id,
      birth_year,
      geolocalisation,
    } = before;
    if let (Some(birth_year), Some((lat, lng))) = (birth_year, geolocalisation) {
      let geo = geospatial::coords_to_h3prefix(lat, lng)?;
      self.delete(&("idx_search", birth_year, geo.as_slice(), &user_id));
    }

    let birth_year = self.get_user_birth_year(&user_id).await?;
    let geolocalisation = self.get_user_geolocalisation(&user_id).await?;

    if let (Some(birth_year), Some((lat, lng))) = (birth_year, geolocalisation) {
      let geo = geospatial::coords_to_h3prefix(lat, lng)?;
      self.set(&("idx_search", birth_year, geo.as_slice(), &user_id), b"");
    }

    Ok(())
  }

  pub async fn query_idx_search(
    &self,
    geolocalisation: (f64, f64),
    parameters: UserSearchParameters,
    batch_counter: u64,
  ) -> eyre::Result<Vec<Vec<u8>>> {
    let (lat, lng) = geolocalisation;
    let UserSearchParameters {
      distance,
      birth_year_min,
      birth_year_max,
    } = parameters;

    let mut ranges = geospatial::distance_search_to_geo_prefixes(lat, lng, distance)?
      .flat_map(move |geoprefix| {
        (birth_year_min..=birth_year_max).map(move |birth_year| (birth_year, geoprefix.clone()))
      })
      .collect::<Vec<_>>();

    let mut rng = StdRng::seed_from_u64(0);

    for i in (1..ranges.len()).rev() {
      let j = rng.gen_range(0..=i);
      ranges.swap(i, j);
    }

    let (birth_year, geoprefix) = ranges[(batch_counter % ranges.len() as u64) as usize].clone();

    let mut user_ids = Vec::new();
    let kvs = self
      .get_starts_with(&("idx_search", birth_year, geoprefix), true)
      .await?;
    for (key, _) in kvs {
      let (_, _, _, user_id): (String, u16, Vec<u8>, Vec<u8>) = self.dss.unpack(&key)?;
      user_ids.push(user_id);
    }

    Ok(user_ids)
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

#[derive(Debug)]
struct UpdateIdxEmailState {
  user_id: Vec<u8>,
  email: Option<Vec<u8>>,
}

#[derive(Debug)]
struct UpdateIdxSearchState {
  user_id: Vec<u8>,
  birth_year: Option<u16>,
  geolocalisation: Option<(f64, f64)>,
}
