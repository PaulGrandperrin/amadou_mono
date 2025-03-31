use std::fmt::Debug;
use std::sync::atomic::{AtomicBool, Ordering};

use amadou_common_lib::newtypes::bytes_of::BytesOf;
use amadou_common_lib::rpc::{UserMasterkeySealed, UserSecretDataSealed};
use color_eyre::eyre;
use foundationdb::{
  directory::DirectorySubspace,
  tuple::{Subspace, TuplePack},
};

pub struct Txn {
  inner: Option<foundationdb::Transaction>,
  dss: DirectorySubspace,
  dirty: AtomicBool,
}

impl Drop for Txn {
  fn drop(&mut self) {
    if self.inner.is_some() && self.dirty.load(Ordering::SeqCst) {
      // tracing::error!("Dirty transaction neither committed nor canceled");
      panic!("Dirty transaction neither committed nor canceled")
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

  // public api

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
    if self.get(&("email", email, "user_id")).await?.is_some() {
      return Ok(CreateUserRet::EMailAlreadyRegistered);
    }

    if self.get(&("user_id", user_id, "email")).await?.is_some() {
      return Ok(CreateUserRet::UserIDAlreaderRegistered);
    }

    self.set(&("email", email, "user_id"), user_id);
    self.set(&("user_id", user_id, "email"), email.as_bytes());
    self.set_user_secret_data(user_id, secret_data);
    self.set_user_birth_year(user_id, birth_year);
    Ok(CreateUserRet::Created)
  }

  pub async fn update_user_email(&self, user_id: &[u8], email: &str) -> eyre::Result<()> {
    // check that the new email is not already in use
    if let Some(old_user_id) = self.get(&("email", email, "user_id")).await? {
      if old_user_id != user_id {
        return Err(eyre::eyre!("Email already in use"));
      }
    }
    // delete the old email association
    let old_email = self.get_user_email(user_id).await?;
    self.delete(&("email", old_email, "user_id"));

    // create the new email association
    self.create(&("email", email, "user_id"), user_id).await?;
    self.set(&("user_id", user_id, "email"), email.as_bytes());
    Ok(())
  }

  pub async fn get_user_id(&self, email: &str) -> eyre::Result<Option<Vec<u8>>> {
    self.get(&("email", email, "user_id")).await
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

  pub fn set_user_geolocalisation(&self, user_id: &[u8], geolocalisation: &Option<(f64, f64)>) {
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
  }

  pub fn set_user_birth_year(&self, user_id: &[u8], birth_year: u16) {
    self.set(
      &("user_id", user_id, "birth_year"),
      &birth_year.to_be_bytes(),
    );
  }

  pub async fn get_user_birth_year(&self, user_id: &[u8]) -> eyre::Result<u16> {
    let value = self
      .get(&("user_id", user_id, "birth_year"))
      .await?
      .ok_or_else(|| eyre::eyre!("Birth year not found"))?;
    let bytes: [u8; 2] = value
      .try_into()
      .map_err(|_| eyre::eyre!("Invalid birth year format"))?;
    Ok(u16::from_be_bytes(bytes))
  }
}
