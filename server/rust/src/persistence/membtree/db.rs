use std::{collections::BTreeMap, sync::Arc};

use color_eyre::eyre;
use foundationdb::tuple::Subspace;
use itertools::Itertools;
use tokio::sync::{Mutex, OwnedMutexGuard};

use crate::persistence::{
  business::TxnBusiness,
  traits::{DbTrait, TxnTrait},
};

// TODO use im/im-rc to create an optimistic version

pub struct MemDb {
  inner: Arc<Mutex<BTreeMap<Vec<u8>, Vec<u8>>>>,
}

enum WriteCacheValue {
  Set(Vec<u8>),
  Clear,
}

pub struct MemTxn {
  /// used to store writes in case the transaction isn't commited
  // NOTE1 invariant: if a key is not present in the db, there
  // shouldn't be a `Clear` marker in the `write_cache` as it
  // would be redondant.
  // NOTE2: we currently use the blocking (sync) RwLock instead of
  // the async one from Tokio in order to provide a sync version of
  // `set()` similarly to foundationdb method. The sync blocking on
  // the lock shouldn't be an issue.
  write_cache: std::sync::RwLock<BTreeMap<Vec<u8>, WriteCacheValue>>,
  db_guard: OwnedMutexGuard<BTreeMap<Vec<u8>, Vec<u8>>>,
}

impl MemDb {
  pub fn new() -> Self {
    Self {
      inner: Default::default(),
    }
  }
}

impl DbTrait for MemDb {
  type Txn = MemTxn;

  async fn create_txn(&self) -> eyre::Result<TxnBusiness<Self::Txn>> {
    let mem_txn = MemTxn::from(self).await;
    let ss = Subspace::from_bytes(b"");
    Ok(TxnBusiness::new(mem_txn, ss))
  }
}

impl MemTxn {
  async fn from(mem_db: &MemDb) -> Self {
    Self {
      write_cache: Default::default(),
      db_guard: mem_db.inner.clone().lock_owned().await,
    }
  }

  fn get(&self, key: &[u8]) -> Option<Vec<u8>> {
    match self.write_cache.read().unwrap().get(key) {
      Some(WriteCacheValue::Set(value)) => Some(value.clone()),
      Some(WriteCacheValue::Clear) => None,
      None => self.db_guard.get(key).cloned(),
    }
  }

  fn get_i64(&self, key: &[u8]) -> Option<i64> {
    self.get(key).map(|mut v| {
      v.resize((i64::BITS / 8) as usize, 0u8);
      i64::from_le_bytes(v.as_slice().try_into().unwrap())
    })
  }
}

impl TxnTrait for MemTxn {
  async fn get(&self, key: &[u8], _snapshot: bool) -> eyre::Result<Option<Vec<u8>>> {
    Ok(self.get(key))
  }

  async fn commit(mut self) -> eyre::Result<()> {
    for (key, value) in self.write_cache.into_inner().unwrap().into_iter() {
      match value {
        WriteCacheValue::Set(v) => {
          self.db_guard.insert(key, v);
        }
        WriteCacheValue::Clear => {
          self.db_guard.remove(&key);
        }
      }
    }
    Ok(())
  }

  fn cancel(self) {
    // Nothing to do; we're just discarding the transaction
    // The writes in write_cache are never committed to the underlying storage
  }

  fn set(&self, key: &[u8], value: &[u8]) {
    self
      .write_cache
      .write()
      .unwrap()
      .insert(key.to_owned(), WriteCacheValue::Set(value.to_owned()));
  }

  fn atomic_add_i64(&self, key: &[u8], value: i64) {
    let i = self.get_i64(key).unwrap_or(0);
    self.set(key, (i + value).to_le_bytes().as_slice());
  }

  fn atomic_compare_and_clear_i64(&self, key: &[u8], value: i64) {
    if Some(value) == self.get_i64(key) {
      self.clear(key);
    }
  }

  fn clear(&self, key: &[u8]) {
    let mut write_cache_guard = self.write_cache.write().unwrap();
    if self.db_guard.contains_key(key) {
      write_cache_guard.insert(key.to_owned(), WriteCacheValue::Clear);
    } else {
      write_cache_guard.remove(key);
    }
  }

  fn clear_range(&self, start: &[u8], end: &[u8]) {
    let range = start.to_owned()..end.to_owned();
    let mut write_cache_guard = self.write_cache.write().unwrap();
    let write_cache_iter = write_cache_guard.range_mut(range.clone());
    let db_iter = self.db_guard.range(range);

    let mut to_mark_clear = Vec::new();
    let mut to_delete_from_cache = Vec::new();
    db_iter
      .merge_join_by(write_cache_iter, |(db_k, _), (wc_k, _)| db_k.cmp(wc_k))
      .for_each(|either| {
        use itertools::EitherOrBoth::*;
        match either {
          Left((k, _)) => to_mark_clear.push(k),
          Right((_, WriteCacheValue::Clear)) => unreachable!(),
          Right((k, WriteCacheValue::Set(_))) => to_delete_from_cache.push(k),
          Both(_, (_, WriteCacheValue::Clear)) => {} // nothing to do
          Both(_, (_, v @ WriteCacheValue::Set(_))) => *v = WriteCacheValue::Clear,
        };
      });

    let mut write_cache_guard = self.write_cache.write().unwrap();
    for k in to_mark_clear {
      write_cache_guard.insert(k.to_owned(), WriteCacheValue::Clear);
    }
    for k in to_delete_from_cache {
      write_cache_guard.remove(k);
    }
  }

  async fn get_range(
    &self,
    start: &[u8],
    end: &[u8],
    limit: Option<usize>,
    _snapshot: bool,
  ) -> eyre::Result<Vec<(Vec<u8>, Vec<u8>)>> {
    let range = start.to_owned()..end.to_owned();
    let write_cache_guard = self.write_cache.write().unwrap();
    let write_cache_iter = write_cache_guard.range(range.clone());
    let db_iter = self.db_guard.range(range);

    let result = db_iter
      .merge_join_by(write_cache_iter, |(db_k, _), (wc_k, _)| db_k.cmp(wc_k))
      .filter_map(|either| {
        use itertools::EitherOrBoth::*;
        match either {
          Left((k, v)) => Some((k.to_owned(), v.to_owned())),
          Right((_, WriteCacheValue::Clear)) => None,
          Right((k, WriteCacheValue::Set(v))) => Some((k.to_owned(), v.to_owned())),
          Both(_, (_, WriteCacheValue::Clear)) => None,
          Both(_, (k, WriteCacheValue::Set(v))) => Some((k.to_owned(), v.to_owned())),
        }
      });

    Ok(result.take(limit.unwrap_or(usize::MAX)).collect())
  }
}
