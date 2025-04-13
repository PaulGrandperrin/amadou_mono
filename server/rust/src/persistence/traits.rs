use color_eyre::eyre;
use foundationdb::{directory::DirectorySubspace, tuple::TuplePack};
use std::{
  fmt::Debug,
  sync::atomic::{AtomicBool, Ordering},
};

use super::business::TxnBusiness;

pub trait DbTrait: Sized {
  type Txn: TxnTrait;
  async fn create_txn(&self) -> eyre::Result<TxnBusiness<Self::Txn>>;
}

pub trait TxnTrait {
  async fn get(&self, key: &[u8], snapshot: bool) -> eyre::Result<Option<Vec<u8>>>;
  async fn commit(self) -> eyre::Result<()>; // TODO try moving self
  fn cancel(self); // TODO try moving self
  fn set(&self, key: &[u8], value: &[u8]);
  fn atomic_add(&self, key: &[u8], value: &[u8]);
  fn clear(&self, key: &[u8]);
  fn clear_range(&self, start: &[u8], end: &[u8]);
  async fn get_range(
    &self,
    start: &[u8],
    end: &[u8],
    limit: Option<usize>,
    snapshot: bool,
  ) -> eyre::Result<Vec<(Vec<u8>, Vec<u8>)>>;
}
