use std::{
  collections::BTreeMap,
  ops::{Deref, DerefMut},
};

use color_eyre::eyre;
use itertools::Itertools;
use tokio::sync::OwnedMutexGuard;

use crate::persistence::traits::TxnTrait;

use super::db::PessMemDb;

enum WriteCacheValue {
  Set(Vec<u8>),
  Clear,
}

pub struct PessMemTxn {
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

impl PessMemTxn {
  pub async fn from(db: &PessMemDb) -> Self {
    Self {
      write_cache: Default::default(),
      db_guard: std::sync::Arc::clone(&db.inner).lock_owned().await,
    }
  }

  fn get(
    &self,
    guard: &impl Deref<Target = BTreeMap<Vec<u8>, WriteCacheValue>>,
    key: &[u8],
  ) -> Option<Vec<u8>> {
    match guard.get(key) {
      Some(WriteCacheValue::Set(value)) => Some(value.clone()),
      Some(WriteCacheValue::Clear) => None,
      None => self.db_guard.get(key).cloned(),
    }
  }

  fn set(
    guard: &mut impl DerefMut<Target = BTreeMap<Vec<u8>, WriteCacheValue>>,
    key: &[u8],
    value: &[u8],
  ) {
    guard.insert(key.to_owned(), WriteCacheValue::Set(value.to_owned()));
  }

  fn clear(
    &self,
    guard: &mut impl DerefMut<Target = BTreeMap<Vec<u8>, WriteCacheValue>>,
    key: &[u8],
  ) {
    if self.db_guard.contains_key(key) {
      guard.insert(key.to_owned(), WriteCacheValue::Clear);
    } else {
      guard.remove(key);
    }
  }

  fn get_i64(
    &self,
    guard: &impl Deref<Target = BTreeMap<Vec<u8>, WriteCacheValue>>,
    key: &[u8],
  ) -> Option<i64> {
    self.get(guard, key).map(|mut v| {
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
  reason = "TODO: handle RwLock poisoning in PessMemTxn without panicking (in-memory test fake)"
)]
impl TxnTrait for PessMemTxn {
  async fn get(&self, key: &[u8], _snapshot: bool) -> eyre::Result<Option<Vec<u8>>> {
    let guard = self.write_cache.read().unwrap();
    Ok(self.get(&guard, key))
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
    // The writes in write_cache are never committed to the main db
  }

  fn set(&self, key: &[u8], value: &[u8]) {
    let mut guard = self.write_cache.write().unwrap();
    Self::set(&mut guard, key, value);
  }

  fn atomic_add_i64(&self, key: &[u8], value: i64) {
    let mut guard = self.write_cache.write().unwrap();
    let i = self.get_i64(&guard, key).unwrap_or(0);
    Self::set(&mut guard, key, (i + value).to_le_bytes().as_slice());
  }

  fn atomic_compare_and_clear_i64(&self, key: &[u8], value: i64) {
    let mut guard = self.write_cache.write().unwrap();
    if Some(value) == self.get_i64(&guard, key) {
      self.clear(&mut guard, key);
    }
  }

  fn clear(&self, key: &[u8]) {
    let mut guard = self.write_cache.write().unwrap();
    self.clear(&mut guard, key);
  }

  fn clear_range(&self, start: &[u8], end: &[u8]) {
    let range = start.to_owned()..end.to_owned();
    let mut guard = self.write_cache.write().unwrap();
    let write_cache_iter = guard.range_mut(range.clone());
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
          Right((k, WriteCacheValue::Set(_))) => to_delete_from_cache.push(k.to_owned()),
          Both(_, (_, WriteCacheValue::Clear)) => {} // nothing to do
          Both(_, (_, v @ WriteCacheValue::Set(_))) => *v = WriteCacheValue::Clear,
        };
      });

    for k in to_mark_clear {
      guard.insert(k.to_owned(), WriteCacheValue::Clear);
    }
    for k in &to_delete_from_cache {
      guard.remove(k);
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
    let guard = self.write_cache.read().unwrap();
    let write_cache_iter = guard.range(range.clone());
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
