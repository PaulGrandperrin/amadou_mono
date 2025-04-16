use color_eyre::eyre;
use std::future::Future;

use super::business::TxnBusiness;

pub trait DbTrait: Sync {
  type Txn: TxnTrait + Send + Sync;
  fn create_txn(&self) -> impl Future<Output = eyre::Result<TxnBusiness<Self::Txn>>> + Send;
}

pub trait TxnTrait {
  fn get(
    &self,
    key: &[u8],
    snapshot: bool,
  ) -> impl Future<Output = eyre::Result<Option<Vec<u8>>>> + Send;
  fn commit(self) -> impl Future<Output = eyre::Result<()>> + Send;
  fn cancel(self);
  fn set(&self, key: &[u8], value: &[u8]);
  fn atomic_add_i64(&self, key: &[u8], value: i64);
  fn atomic_compare_and_clear_i64(&self, key: &[u8], value: i64);
  fn clear(&self, key: &[u8]);
  fn clear_range(&self, start: &[u8], end: &[u8]);
  fn get_range(
    &self,
    start: &[u8],
    end: &[u8],
    limit: Option<usize>,
    snapshot: bool,
  ) -> impl Future<Output = eyre::Result<Vec<(Vec<u8>, Vec<u8>)>>> + Send;
}
