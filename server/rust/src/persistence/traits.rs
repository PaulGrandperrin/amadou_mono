use color_eyre::eyre;
use foundationdb::{directory::DirectorySubspace, tuple::TuplePack};
use std::{
  fmt::Debug,
  future::Future,
  sync::atomic::{AtomicBool, Ordering},
};

use super::business::TxnBusiness;

pub trait DbTrait: Sized {
  type Txn: TxnTrait;
  fn create_txn(&self) -> impl Future<Output = eyre::Result<TxnBusiness<Self::Txn>>>;
}

pub trait TxnTrait {
  fn get(&self, key: &[u8], snapshot: bool) -> impl Future<Output = eyre::Result<Option<Vec<u8>>>>;
  fn commit(self) -> impl Future<Output = eyre::Result<()>>;
  fn cancel(self);
  fn set(&self, key: &[u8], value: &[u8]);
  fn atomic_add(&self, key: &[u8], value: &[u8]);
  fn clear(&self, key: &[u8]);
  fn clear_range(&self, start: &[u8], end: &[u8]);
  fn get_range(
    &self,
    start: &[u8],
    end: &[u8],
    limit: Option<usize>,
    snapshot: bool,
  ) -> impl Future<Output = eyre::Result<Vec<(Vec<u8>, Vec<u8>)>>>;
}
