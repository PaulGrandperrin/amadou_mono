use std::{
  cmp::{self},
  fmt::Debug,
  sync::atomic::{AtomicBool, Ordering},
};

use amadou_common_lib::{
  api::{
    markers::{UserId, UserMasterkeySealed, UserSecretDataSealed},
    matching_profile::MatchingProfile,
    matching_query::MatchingQuery,
    profile_sex_gender::ProfileSexGender,
    query_sex_gender::QuerySexGender,
  },
  newtypes::bytes_of::BytesOf,
};
use borsh::BorshDeserialize;
use color_eyre::eyre::{self, bail, OptionExt};
use data_encoding::HEXUPPER;
use foundationdb::{
  directory::DirectorySubspace,
  tuple::{Element, TuplePack},
};
use tracing::{error, instrument};

use super::traits::TxnTrait;

mod email;
mod matching;

#[must_use]
pub enum CreateUserRet {
  Created,
  EMailAlreadyRegistered,
  UserIDAlreaderRegistered,
}

pub struct TxnBusiness<T> {
  dss: DirectorySubspace,
  inner: Option<T>,
  dirty: AtomicBool,
}

impl<T> Drop for TxnBusiness<T> {
  fn drop(&mut self) {
    if self.inner.is_some() && self.dirty.load(Ordering::SeqCst) {
      tracing::warn!("Dirty transaction neither committed nor canceled (probably because of an error interrupting the request)");
    }
  }
}

impl<T: TxnTrait> TxnBusiness<T> {
  fn dirty(&self) {
    self.dirty.store(true, Ordering::SeqCst);
  }

  fn ref_inner(&self) -> &T {
    self.inner.as_ref().expect("CheckedTxn is not empty")
  }

  fn take_inner(&mut self) -> T {
    self.inner.take().expect("CheckedTxn is not empty")
  }

  fn prefix_tuple_to_range(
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

  fn set(&self, key: &(impl TuplePack + Debug), value: &[u8]) {
    tracing::trace!("Inserting key: {:?}, value: {:?}", key, value);
    self.dirty();
    self.ref_inner().set(&self.dss.pack(key), value);
  }

  fn atomic_add_u64(&self, key: &(impl TuplePack + Debug), value: u64) {
    tracing::trace!("Atomic add to key: {:?}, value: {:?}", key, value);
    self.dirty();
    self
      .ref_inner()
      .atomic_add(&self.dss.pack(key), &value.to_be_bytes());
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
    tracing::trace!("Retrieved key: {:?}, value: {:?}", key, value);
    Ok(value)
  }

  async fn get_with_conv_opt<TT: TryFrom<Vec<u8>>, U, F: FnOnce(TT) -> Option<U>>(
    &self,
    key: &(impl TuplePack + Debug),
    f: F,
  ) -> eyre::Result<Option<U>> {
    self.get_with_conv(key, f).await.map(Option::flatten)
  }

  async fn get_with_conv_res<
    TT: TryFrom<Vec<u8>>,
    U,
    F: FnOnce(TT) -> Result<U, E>,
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
  async fn get_with_conv<TT: TryFrom<Vec<u8>>, U, F: FnOnce(TT) -> U>(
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

  async fn get_range(
    &self,
    start: &(impl TuplePack + Debug),
    end: &(impl TuplePack + Debug),
    limit: Option<usize>,
    snapshot: bool,
  ) -> eyre::Result<Vec<(Vec<u8>, Vec<u8>)>> {
    let start = self.dss.pack(start);
    let end = self.dss.pack(end);

    self
      .ref_inner()
      .get_range(&start, &end, limit, snapshot)
      .await
  }

  async fn get_starts_with(
    &self,
    prefix: &(impl TuplePack + Debug),
    limit: Option<usize>,
    snapshot: bool,
  ) -> eyre::Result<Vec<(Vec<u8>, Vec<u8>)>> {
    let (start, end) = self.prefix_tuple_to_range(prefix)?;

    self
      .ref_inner()
      .get_range(&start, &end, limit, snapshot)
      .await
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

  fn element_to_pretty_string(e: Element) -> String {
    match e {
      Element::String(s) => format!("\"{}\"", s.to_string()),
      Element::Bytes(b) => format!("0x{}", HEXUPPER.encode(&b)),
      Element::Int(i) => i.to_string(),
      Element::Double(d) => d.to_string(),
      Element::Bool(b) => b.to_string(),
      Element::Nil => "null".to_string(),
      Element::Tuple(v) => v
        .into_iter()
        .map(Self::element_to_pretty_string)
        .collect::<Vec<_>>()
        .join(" | "), // ·
      e @ _ => format!("{:?}", e),
    }
  }

  fn key_to_pretty_string(&self, key: &[u8]) -> eyre::Result<String> {
    Ok(Self::element_to_pretty_string(self.dss.unpack(key)?))
  }

  fn _drop_database(&self) {
    #[cfg(not(debug_assertions))]
    panic!("Attempted to drop database in release mode !!!");
    self.dirty();
    self
      .ref_inner()
      .clear_range(&self.dss.range().0, &self.dss.range().1);
  }

  async fn _commit(mut self) -> eyre::Result<()> {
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

  fn _cancel(mut self) {
    if self.dirty.load(Ordering::SeqCst) {
      self.take_inner().cancel();
    } else {
      tracing::warn!("Cancel on clean transaction");
    }
  }

  // public

  pub fn from_parts(inner: T, dss: DirectorySubspace) -> Self {
    Self {
      inner: Some(inner),
      dss,
      dirty: AtomicBool::new(false),
    }
  }

  pub fn drop_database(&self) {
    self._drop_database();
  }

  pub async fn commit(self) -> eyre::Result<()> {
    self._commit().await
  }

  pub fn cancel(self) {
    self._cancel();
  }

  pub async fn debug_starts_with(&self, line: &str) -> eyre::Result<Vec<(String, String)>> {
    let limit = Some(100);
    let split_line = line.split_ascii_whitespace().collect::<Vec<_>>();
    let res = match split_line.as_slice() {
      ["idx_email", email] => {
        self
          .get_starts_with(&("idx_email", email), limit, true)
          .await?
      }
      ["idx_matching", date] => {
        self
          .get_starts_with(&("idx_matching", date.parse::<u16>()?), limit, true)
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
            limit,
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
            limit,
            true,
          )
          .await?
      }
      ["user_id", user_id] => {
        self
          .get_starts_with(
            &("user_id", HEXUPPER.decode(user_id[2..].as_bytes())?),
            limit,
            true,
          )
          .await?
      }
      ["user_id", user_id, field] => {
        self
          .get_starts_with(
            &("user_id", HEXUPPER.decode(user_id[2..].as_bytes())?, field),
            limit,
            true,
          )
          .await?
      }
      [prefix] => self.get_starts_with(prefix, limit, true).await?,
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
    user_id: &BytesOf<UserId>,
    email: &str,
    secret_data: &BytesOf<UserSecretDataSealed>,
    matching_profile: &MatchingProfile,
  ) -> eyre::Result<CreateUserRet> {
    if self.get(&("idx_email", email, "user_id")).await?.is_some() {
      return Ok(CreateUserRet::EMailAlreadyRegistered);
    }

    if self
      .get(&("user_id", user_id.as_ref(), "email"))
      .await?
      .is_some()
    {
      return Ok(CreateUserRet::UserIDAlreaderRegistered);
    }

    let before_email = self.update_idx_email_before(user_id).await?;
    // let before_search = self.inner.update_idx_search_before(user_id).await?; // useless because at this point geoloc is None so no entry is created

    self.set(&("user_id", user_id.as_ref(), "email"), email.as_bytes());
    self.set_user_secret_data(user_id, secret_data);
    self
      .set_user_matching_profile(user_id, matching_profile)
      .await?;

    // self.update_idx_search_after(before_search).await?;
    self.update_idx_email_after(before_email).await?;

    Ok(CreateUserRet::Created)
  }

  pub async fn update_user_email(
    &self,
    user_id: &BytesOf<UserId>,
    email: &str,
  ) -> eyre::Result<()> {
    // check that the new email is not already in use
    if let Some(old_user_id) = self
      .get(&("idx_email", email, "user_id"))
      .await?
      .map(BytesOf::<UserId>::from)
    {
      if old_user_id != user_id {
        return Err(eyre::eyre!("Email already in use"));
      }
    }

    let before = self.update_idx_email_before(user_id).await?;

    // create the new email association
    self.set(&("user_id", user_id.as_ref(), "email"), email.as_bytes());

    self.update_idx_email_after(before).await?;
    Ok(())
  }

  pub async fn get_user_id(&self, email: &str) -> eyre::Result<Option<BytesOf<UserId>>> {
    Ok(
      self
        .get(&("idx_email", email, "user_id"))
        .await?
        .map(Into::into),
    )
  }

  pub async fn get_user_email(&self, user_id: &BytesOf<UserId>) -> eyre::Result<String> {
    self
      .get_with_conv_res(&("user_id", user_id.as_ref(), "email"), String::from_utf8)
      .await?
      .ok_or_eyre("user_id not found")
  }

  pub async fn get_user_opaque_registration(
    &self,
    user_id: &BytesOf<UserId>,
  ) -> eyre::Result<Option<Vec<u8>>> {
    self
      .get(&("user_id", user_id.as_ref(), "opaque_registration"))
      .await
  }

  pub fn set_user_opaque_registration(
    &self,
    user_id: &BytesOf<UserId>,
    opaque_registration: &[u8],
  ) {
    self.set(
      &("user_id", user_id.as_ref(), "opaque_registration"),
      opaque_registration,
    );
  }

  pub async fn get_user_masterkey(
    &self,
    user_id: &BytesOf<UserId>,
  ) -> eyre::Result<Option<BytesOf<UserMasterkeySealed>>> {
    self
      .get_with_conv(&("user_id", user_id.as_ref(), "masterkey"), Vec::<u8>::into)
      .await
  }

  pub fn set_user_masterkey(
    &self,
    user_id: &BytesOf<UserId>,
    masterkey: &BytesOf<UserMasterkeySealed>,
  ) {
    self.set(&("user_id", user_id.as_ref(), "masterkey"), masterkey);
  }

  pub async fn get_user_secret_data(
    &self,
    user_id: &BytesOf<UserId>,
  ) -> eyre::Result<Option<BytesOf<UserSecretDataSealed>>> {
    self
      .get_with_conv(
        &("user_id", user_id.as_ref(), "secret_data"),
        Vec::<u8>::into,
      )
      .await
  }

  pub fn set_user_secret_data(
    &self,
    user_id: &BytesOf<UserId>,
    secret_data: &BytesOf<UserSecretDataSealed>,
  ) {
    self.set(&("user_id", user_id.as_ref(), "secret_data"), secret_data);
  }

  pub async fn set_user_matching_profile(
    &self,
    user_id: &BytesOf<UserId>,
    profile: &MatchingProfile,
  ) -> eyre::Result<()> {
    let MatchingProfile {
      birth_year,
      sex_gender,
      geolocalisation,
    } = profile;

    let before = self.update_idx_matching_before(user_id).await?;

    self.set(
      &("user_id", user_id.as_ref(), "matching_profile_birth_year"),
      &birth_year.to_be_bytes(),
    );
    self.set(
      &("user_id", user_id.as_ref(), "matching_profile_sex_gender"),
      &borsh::to_vec(sex_gender)?,
    );

    if let Some(geolocalisation) = geolocalisation {
      self.set(
        &("user_id", user_id.as_ref(), "geoloc_lat"),
        &geolocalisation.0.to_be_bytes(),
      );
      self.set(
        &("user_id", user_id.as_ref(), "geoloc_lng"),
        &geolocalisation.1.to_be_bytes(),
      );
    } else {
      self.delete(&("user_id", user_id.as_ref(), "geoloc_lat"));
      self.delete(&("user_id", user_id.as_ref(), "geoloc_lng"));
    }

    self.update_idx_matching_after(before).await?;

    Ok(())
  }

  pub async fn get_user_matching_profile(
    &self,
    user_id: &BytesOf<UserId>,
  ) -> eyre::Result<Option<MatchingProfile>> {
    let birth_year = self
      .get_with_conv(
        &("user_id", user_id.as_ref(), "matching_profile_birth_year"),
        u16::from_be_bytes,
      )
      .await?;

    let sex_gender = self
      .get_with_conv_res(
        &("user_id", user_id.as_ref(), "matching_profile_sex_gender"),
        |v: Vec<_>| ProfileSexGender::try_from_slice(&v),
      )
      .await?;

    let lat = self
      .get_with_conv(
        &("user_id", user_id.as_ref(), "geoloc_lat"),
        f64::from_be_bytes,
      )
      .await?;
    let lng = self
      .get_with_conv(
        &("user_id", user_id.as_ref(), "geoloc_lng"),
        f64::from_be_bytes,
      )
      .await?;

    let geolocalisation = lat.zip(lng);

    Ok(birth_year.and_then(|birth_year| {
      sex_gender.map(|sex_gender| MatchingProfile {
        birth_year,
        sex_gender,
        geolocalisation,
      })
    }))
  }

  pub async fn set_user_matching_query(
    &self,
    user_id: &BytesOf<UserId>,
    query: &MatchingQuery,
  ) -> eyre::Result<()> {
    let MatchingQuery {
      search_distance,
      birth_year_min,
      birth_year_max,
      sex_gender,
    } = query;

    let before = self.update_idx_matching_before(user_id).await?;

    self.set(
      &("user_id", user_id.as_ref(), "matching_query_distance"),
      &search_distance.to_be_bytes(),
    );
    self.set(
      &("user_id", user_id.as_ref(), "matching_query_birth_year_min"),
      &birth_year_min.to_be_bytes(),
    );
    self.set(
      &("user_id", user_id.as_ref(), "matching_query_birth_year_max"),
      &birth_year_max.to_be_bytes(),
    );
    self.set(
      &("user_id", user_id.as_ref(), "matching_query_sex_gender"),
      &borsh::to_vec(&sex_gender)?,
    );

    self.update_idx_matching_after(before).await?;

    Ok(())
  }

  pub async fn get_user_matching_query(
    &self,
    user_id: &BytesOf<UserId>,
  ) -> eyre::Result<Option<MatchingQuery>> {
    let distance = self
      .get_with_conv(
        &("user_id", user_id.as_ref(), "matching_query_distance"),
        f64::from_be_bytes,
      )
      .await?;

    let birth_year_min = self
      .get_with_conv(
        &("user_id", user_id.as_ref(), "matching_query_birth_year_min"),
        u16::from_be_bytes,
      )
      .await?;

    let birth_year_max = self
      .get_with_conv(
        &("user_id", user_id.as_ref(), "matching_query_birth_year_max"),
        u16::from_be_bytes,
      )
      .await?;

    let sex_gender = self
      .get_with_conv_res(
        &("user_id", user_id.as_ref(), "matching_query_sex_gender"),
        |v: Vec<u8>| QuerySexGender::try_from_slice(&v),
      )
      .await?;

    Ok(distance.and_then(|search_distance| {
      birth_year_min.and_then(|birth_year_min| {
        birth_year_max.and_then(|birth_year_max| {
          sex_gender.map(|sex_gender| MatchingQuery {
            search_distance,
            birth_year_min,
            birth_year_max,
            sex_gender,
          })
        })
      })
    }))
  }
}
