use color_eyre::eyre::{self, eyre};
use foundationdb::{
  options::{MutationType, StreamingMode},
  RangeOption, Transaction,
};
use futures::TryStreamExt;

use crate::persistence::traits::TxnTrait;

impl TxnTrait for foundationdb::Transaction {
  async fn get(&self, key: &[u8], snapshot: bool) -> eyre::Result<Option<Vec<u8>>> {
    Transaction::get(self, key, snapshot)
      .await
      .map(|o| o.map(|v| v.to_vec()))
      .map_err(|e| eyre!(e))
  }

  async fn commit(self) -> eyre::Result<()> {
    Transaction::commit(self).await.map_err(|e| eyre!(e))?;
    Ok(())
  }

  fn cancel(self) {
    Transaction::cancel(self);
  }

  fn set(&self, key: &[u8], value: &[u8]) {
    Transaction::set(self, key, value);
  }

  fn atomic_add_i64(&self, key: &[u8], value: i64) {
    Transaction::atomic_op(self, key, &value.to_le_bytes(), MutationType::Add);
  }

  fn atomic_compare_and_clear_i64(&self, key: &[u8], value: i64) {
    Transaction::atomic_op(
      self,
      key,
      &value.to_le_bytes(),
      MutationType::CompareAndClear,
    );
  }

  fn clear(&self, key: &[u8]) {
    Transaction::clear(self, key);
  }

  fn clear_range(&self, start: &[u8], end: &[u8]) {
    Transaction::clear_range(self, start, end);
  }

  async fn get_range(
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
    let stream = self.get_ranges_keyvalues(opt, snapshot); // TODO use get_ranges() which is supposed to be slightly faster
    let iter = stream
      .map_ok(|kv| {
        // tracing::trace!("Retrieved key: {:?}, value: {:?}", kv.key(), kv.value());
        (kv.key().to_vec(), kv.value().to_vec())
      })
      .try_collect::<Vec<_>>()
      .await?;

    Ok(iter)
  }
}
