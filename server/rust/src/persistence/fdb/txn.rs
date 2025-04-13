use std::f64::consts::PI;
use std::fmt::Debug;
use std::sync::atomic::{AtomicBool, Ordering};
use std::{cmp, f64};

use amadou_common_lib::api::markers::{UserId, UserMasterkeySealed, UserSecretDataSealed};
use amadou_common_lib::api::matching_page::MatchingPage;
use amadou_common_lib::api::matching_profile::MatchingProfile;
use amadou_common_lib::api::matching_query::MatchingQuery;
use amadou_common_lib::api::profile_sex_gender::{
  ProfileBirthSex, ProfileGender, ProfileSexGender,
};
use amadou_common_lib::api::query_sex_gender::{QueryBirthSex, QueryGender, QuerySexGender};
use amadou_common_lib::api::rpc::MatchingPageResult;
use amadou_common_lib::newtypes::bytes_of::BytesOf;
use borsh::{BorshDeserialize, BorshSerialize};
use color_eyre::eyre::{self, bail, OptionExt};
use data_encoding::HEXUPPER;
use foundationdb::options::{self, StreamingMode};
use foundationdb::tuple::{Element, TupleUnpack};
use foundationdb::RangeOption;
use foundationdb::{directory::DirectorySubspace, tuple::TuplePack};
use futures::TryStreamExt;
use h3o::{LatLng, Resolution};
use num_derive::{FromPrimitive, ToPrimitive};
use num_traits::FromPrimitive;
use num_traits::ToPrimitive;
use rand::{Rng, SeedableRng};
use rand_xoshiro::Xoshiro256PlusPlus;
use tracing::{error, instrument};

use crate::crypto::perm64bits::KEY_SIZE as PERM64_KEY_SIZE;
use crate::persistence::traits::TxnTrait;

pub struct Txn {
  inner: Option<foundationdb::Transaction>,
  pub dss: DirectorySubspace, // TODO make private or move to business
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

impl TxnTrait for Txn {
  fn from_parts(inner: foundationdb::Transaction, dss: DirectorySubspace) -> Self {
    Self {
      inner: Some(inner),
      dss,
      dirty: AtomicBool::new(false),
    }
  }

  fn get_dss(&self) -> &DirectorySubspace {
    &self.dss
  }

  async fn commit(mut self) -> eyre::Result<()> {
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

  fn cancel(mut self) {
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

  async fn get_range(
    &self,
    start: &(impl TuplePack + Debug),
    end: &(impl TuplePack + Debug),
    limit: Option<usize>,
    snapshot: bool,
  ) -> eyre::Result<Vec<(Vec<u8>, Vec<u8>)>> {
    let start = self.dss.pack(start);
    let end = self.dss.pack(end);

    self._get_range(&start, &end, limit, snapshot).await
  }

  async fn get_starts_with(
    &self,
    prefix: &(impl TuplePack + Debug),
    limit: Option<usize>,
    snapshot: bool,
  ) -> eyre::Result<Vec<(Vec<u8>, Vec<u8>)>> {
    let (start, end) = self._prefix_tuple_to_range(prefix)?;

    self._get_range(&start, &end, limit, snapshot).await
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

  fn drop_database(&self) {
    #[cfg(not(debug_assertions))]
    panic!("Attempted to drop database in release mode !!!");
    self.dirty();
    self
      .ref_inner()
      .clear_range(&self.dss.range().0, &self.dss.range().1);
  }
}

impl Txn {
  fn ref_inner(&self) -> &foundationdb::Transaction {
    self.inner.as_ref().unwrap() // can't logically be empty
  }

  fn take_inner(&mut self) -> foundationdb::Transaction {
    self.inner.take().unwrap() // can't logically be empty
  }

  fn dirty(&self) {
    self.dirty.store(true, Ordering::SeqCst);
  }

  async fn _get_range(
    &self,
    start: &[u8],
    end: &[u8],
    limit: Option<usize>,
    snapshot: bool,
  ) -> eyre::Result<Vec<(Vec<u8>, Vec<u8>)>> {
    let opt = RangeOption {
      limit,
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
}
