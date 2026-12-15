use std::{
  ops::{Deref, DerefMut},
  sync::Arc,
};

use color_eyre::eyre::{self, eyre};
use im::OrdMap;

use crate::persistence::traits::TxnTrait;

use super::db::{OptiMemDb, OptiMemStore};

pub struct OptiMemTxn {
  // NOTE: we currently use the blocking (sync) RwLock instead of
  // the async one from Tokio in order to provide a sync version of
  // `set()` similarly to foundationdb method. The sync blocking on
  // the lock shouldn't be an issue.
  cloned_db: std::sync::RwLock<OrdMap<Vec<u8>, Vec<u8>>>,
  main_db_ref: OptiMemStore,
  version: u64,
}

impl OptiMemTxn {
  pub async fn from(db: &OptiMemDb) -> Self {
    let (cloned_db, version) = db.inner.read().await.clone();
    Self {
      cloned_db: std::sync::RwLock::new(cloned_db),
      main_db_ref: Arc::clone(&db.inner),
      version,
    }
  }

  fn get(guard: &impl Deref<Target = OrdMap<Vec<u8>, Vec<u8>>>, key: &[u8]) -> Option<Vec<u8>> {
    guard.get(key).map(ToOwned::to_owned)
  }

  fn set(guard: &mut impl DerefMut<Target = OrdMap<Vec<u8>, Vec<u8>>>, key: &[u8], value: &[u8]) {
    guard.insert(key.to_owned(), value.to_owned());
  }

  fn clear(guard: &mut impl DerefMut<Target = OrdMap<Vec<u8>, Vec<u8>>>, key: &[u8]) {
    guard.remove(key);
  }

  fn get_i64(guard: &impl Deref<Target = OrdMap<Vec<u8>, Vec<u8>>>, key: &[u8]) -> Option<i64> {
    Self::get(guard, key).map(|mut v| {
      v.resize((i64::BITS / 8) as usize, 0u8);
      #[expect(
        clippy::unwrap_used,
        reason = "v was resized to exact size_of::<i64>() on the line above"
      )]
      let bytes: [u8; 8] = v.as_slice().try_into().unwrap();
      i64::from_le_bytes(bytes)
    })
  }
}

#[expect(
  clippy::unwrap_used,
  reason = "TODO: handle RwLock poisoning in OptiMemTxn without panicking (in-memory test fake)"
)]
impl TxnTrait for OptiMemTxn {
  async fn get(&self, key: &[u8], _snapshot: bool) -> eyre::Result<Option<Vec<u8>>> {
    let guard = self.cloned_db.read().unwrap();
    Ok(Self::get(&guard, key))
  }

  async fn commit(self) -> eyre::Result<()> {
    let mut guard = self.main_db_ref.write().await;
    if guard.1 == self.version {
      guard.1 = self.version + 1;
      guard.0 = self.cloned_db.into_inner().unwrap();
      Ok(())
    } else {
      Err(eyre!("A conflict happened during the transaction"))
    }
  }

  fn cancel(self) {
    // Nothing to do; we're just discarding the transaction
    // The writes in cloned db are never committed to the main db
  }

  fn set(&self, key: &[u8], value: &[u8]) {
    let mut guard = self.cloned_db.write().unwrap();
    Self::set(&mut guard, key, value)
  }

  fn atomic_add_i64(&self, key: &[u8], value: i64) {
    let mut guard = self.cloned_db.write().unwrap();
    let i = Self::get_i64(&guard, key).unwrap_or(0);
    Self::set(&mut guard, key, (i + value).to_le_bytes().as_slice());
  }

  fn atomic_compare_and_clear_i64(&self, key: &[u8], value: i64) {
    let mut guard = self.cloned_db.write().unwrap();
    if Some(value) == Self::get_i64(&guard, key) {
      guard.remove(key);
    }
  }

  fn clear(&self, key: &[u8]) {
    let mut guard = self.cloned_db.write().unwrap();
    Self::clear(&mut guard, key);
  }

  fn clear_range(&self, start: &[u8], end: &[u8]) {
    let mut guard = self.cloned_db.write().unwrap();
    let to_delete: Vec<_> = guard
      .range(start.to_owned()..end.to_owned())
      .map(|(k, _)| k.to_owned())
      .collect();
    for k in &to_delete {
      Self::clear(&mut guard, k);
    }
  }

  async fn get_range(
    &self,
    start: &[u8],
    end: &[u8],
    limit: Option<usize>,
    _snapshot: bool,
  ) -> eyre::Result<Vec<(Vec<u8>, Vec<u8>)>> {
    let guard = self.cloned_db.read().unwrap();
    let iter = guard
      .range(start.to_owned()..end.to_owned())
      .map(|(k, v)| (k.to_owned(), v.to_owned()));

    Ok(iter.take(limit.unwrap_or(usize::MAX)).collect())
  }
}
