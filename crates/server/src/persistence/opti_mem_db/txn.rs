use std::{
  collections::BTreeMap,
  ops::Bound::{Excluded, Included},
  sync::Arc,
};

use color_eyre::eyre::{self, eyre};

use crate::persistence::traits::TxnTrait;

use super::db::{OptiMemDb, OptiMemStore};

pub struct OptiMemTxn {
  // NOTE: we currently use the blocking (sync) RwLock instead of
  // the async one from Tokio in order to provide a sync version of
  // `set()` similarly to foundationdb method. The sync blocking on
  // the lock shouldn't be an issue.
  cloned_db: std::sync::RwLock<Arc<BTreeMap<Vec<u8>, Vec<u8>>>>,
  main_db_ref: OptiMemStore,
  version: u64,
}

impl OptiMemTxn {
  pub async fn from(db: &OptiMemDb) -> Self {
    let guard = db.inner.read().await;
    let cloned_db = Arc::clone(&guard.0);
    let version = guard.1;
    drop(guard);
    Self {
      cloned_db: std::sync::RwLock::new(cloned_db),
      main_db_ref: Arc::clone(&db.inner),
      version,
    }
  }

  fn get(map: &BTreeMap<Vec<u8>, Vec<u8>>, key: &[u8]) -> Option<Vec<u8>> {
    map.get(key).cloned()
  }

  fn set(map: &mut BTreeMap<Vec<u8>, Vec<u8>>, key: &[u8], value: &[u8]) {
    map.insert(key.to_owned(), value.to_owned());
  }

  fn clear(map: &mut BTreeMap<Vec<u8>, Vec<u8>>, key: &[u8]) {
    map.remove(key);
  }

  fn get_i64(map: &BTreeMap<Vec<u8>, Vec<u8>>, key: &[u8]) -> Option<i64> {
    Self::get(map, key).map(|mut v| {
      v.resize(size_of::<i64>(), 0u8);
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
    Self::set(Arc::make_mut(&mut guard), key, value);
  }

  fn atomic_add_i64(&self, key: &[u8], value: i64) {
    let mut guard = self.cloned_db.write().unwrap();
    let i = Self::get_i64(&guard, key).unwrap_or(0);
    Self::set(
      Arc::make_mut(&mut guard),
      key,
      (i + value).to_le_bytes().as_slice(),
    );
  }

  fn atomic_compare_and_clear_i64(&self, key: &[u8], value: i64) {
    let mut guard = self.cloned_db.write().unwrap();
    if Some(value) == Self::get_i64(&guard, key) {
      Self::clear(Arc::make_mut(&mut guard), key);
    }
  }

  fn clear(&self, key: &[u8]) {
    let mut guard = self.cloned_db.write().unwrap();
    if guard.contains_key(key) {
      Self::clear(Arc::make_mut(&mut guard), key);
    }
  }

  fn clear_range(&self, start: &[u8], end: &[u8]) {
    if start >= end {
      return;
    }
    let mut guard = self.cloned_db.write().unwrap();
    let to_delete: Vec<Vec<u8>> = guard
      .range::<[u8], _>((Included(start), Excluded(end)))
      .map(|(k, _)| k.clone())
      .collect();
    if to_delete.is_empty() {
      return;
    }
    let map = Arc::make_mut(&mut guard);
    for k in &to_delete {
      Self::clear(map, k);
    }
  }

  async fn get_range(
    &self,
    start: &[u8],
    end: &[u8],
    limit: Option<usize>,
    _snapshot: bool,
  ) -> eyre::Result<Vec<(Vec<u8>, Vec<u8>)>> {
    if start >= end {
      return Ok(Vec::new());
    }
    let guard = self.cloned_db.read().unwrap();
    Ok(
      guard
        .range::<[u8], _>((Included(start), Excluded(end)))
        .take(limit.unwrap_or(usize::MAX))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect(),
    )
  }
}
