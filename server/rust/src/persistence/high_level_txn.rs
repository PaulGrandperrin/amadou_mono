use std::sync::atomic::{AtomicBool, Ordering};

use color_eyre::eyre::{self, bail};
use data_encoding::HEXUPPER;
use foundationdb::tuple::{Element, Subspace, TuplePack};
use std::fmt::Debug;
use tracing::instrument;

use super::traits::TxnTrait;

// TODO I'll probably need to implement consistent hashing here
pub struct HighLevelTxn<T> {
  inner: Option<T>,
  ss: Subspace,
  dirty: AtomicBool,
}

impl<T> Drop for HighLevelTxn<T> {
  fn drop(&mut self) {
    if self.inner.is_some() && self.dirty.load(Ordering::SeqCst) {
      tracing::warn!("Dirty transaction neither committed nor canceled (probably because of an error interrupting the request)");
    }
  }
}

impl<T: TxnTrait> HighLevelTxn<T> {
  pub fn new(inner: T, ss: Subspace) -> Self {
    Self {
      inner: Some(inner),
      ss,
      dirty: AtomicBool::new(false),
    }
  }

  fn dirty(&self) {
    self.dirty.store(true, Ordering::SeqCst);
  }

  fn ref_inner(&self) -> &T {
    self.inner.as_ref().expect("HighLevelTxn is not empty")
  }

  fn take_inner(&mut self) -> T {
    self.inner.take().expect("HighLevelTxn is not empty")
  }

  fn prefix_tuple_to_range(
    &self,
    prefix: &(impl TuplePack + Debug),
  ) -> eyre::Result<(Vec<u8>, Vec<u8>)> {
    let mut prefix = self.ss.pack(prefix);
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

  fn element_to_pretty_string(e: Element) -> String {
    match e {
      Element::String(s) => format!("\"{}\"", s.to_string()),
      Element::Bytes(b) => format!("0x{}", HEXUPPER.encode(&b)),
      Element::Int(i) => i.to_string(),
      Element::Double(d) => d.to_string(),
      Element::Bool(b) => b.to_string(),
      Element::Nil => "null".to_string(),
      Element::Tuple(v) => v
        .into_iter()
        .map(Self::element_to_pretty_string)
        .collect::<Vec<_>>()
        .join(" | "), // ·
      e @ _ => format!("{:?}", e),
    }
  }

  // public
  pub fn get_ss(&self) -> &Subspace {
    &self.ss
  }

  pub fn key_to_pretty_string(&self, key: &[u8]) -> eyre::Result<String> {
    Ok(Self::element_to_pretty_string(self.ss.unpack(key)?))
  }

  pub fn drop_database(&self) {
    #[cfg(not(debug_assertions))]
    panic!("Attempted to drop database in release mode !!!");
    #[cfg(debug_assertions)]
    {
      self.dirty();
      self
        .ref_inner()
        .clear_range(&self.ss.range().0, &self.ss.range().1);
    }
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

  /// returns previous value if the key didn't exist yet and was created with the given value
  /// a shame we can't do this in a single transaction: https://github.com/apple/foundationdb/wiki/Proposal:-compare_and_set-mutation
  pub async fn create(&self, key: &(impl TuplePack + Debug), value: &[u8]) -> eyre::Result<bool> {
    if self.get(key).await?.is_none() {
      self.set(key, value);
      Ok(true)
    } else {
      Ok(false)
    }
  }

  pub fn set(&self, key: &(impl TuplePack + Debug), value: &[u8]) {
    tracing::trace!("Inserting key: {:?}, value: {:?}", key, value);
    self.dirty();
    self.ref_inner().set(&self.ss.pack(key), value);
  }

  pub fn atomic_add_i64_and_clear_if_zero(&self, key: &(impl TuplePack + Debug), value: i64) {
    tracing::trace!("Atomic add to key: {:?}, value: {:?}", key, value);
    self.dirty();
    let key = self.ss.pack(key);
    self.ref_inner().atomic_add_i64(&key, value);
    self.ref_inner().atomic_compare_and_clear_i64(&key, 0);
  }

  pub fn delete(&self, key: &(impl TuplePack + Debug)) {
    tracing::trace!("Deleting key: {:?}", key);
    self.dirty();
    self.ref_inner().clear(&self.ss.pack(key));
  }

  pub async fn get(&self, key: &(impl TuplePack + Debug)) -> eyre::Result<Option<Vec<u8>>> {
    let value = self
      .ref_inner()
      .get(&self.ss.pack(key), false)
      .await
      .map_err(|e| eyre::eyre!("Transaction failed: {}", e))?;
    tracing::trace!("Retrieved key: {:?}, value: {:?}", key, value);
    Ok(value)
  }

  pub async fn get_with_conv_opt<TT: TryFrom<Vec<u8>>, U, F: FnOnce(TT) -> Option<U>>(
    &self,
    key: &(impl TuplePack + Debug),
    f: F,
  ) -> eyre::Result<Option<U>> {
    self.get_with_conv(key, f).await.map(Option::flatten)
  }

  pub async fn get_with_conv_res<
    TT: TryFrom<Vec<u8>>,
    U,
    F: FnOnce(TT) -> Result<U, E>,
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
  pub async fn get_with_conv<TT: TryFrom<Vec<u8>>, U, F: FnOnce(TT) -> U>(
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

  pub async fn get_range(
    &self,
    start: &(impl TuplePack + Debug),
    end: &(impl TuplePack + Debug),
    limit: Option<usize>,
    snapshot: bool,
  ) -> eyre::Result<Vec<(Vec<u8>, Vec<u8>)>> {
    let start = self.ss.pack(start);
    let end = self.ss.pack(end);

    self
      .ref_inner()
      .get_range(&start, &end, limit, snapshot)
      .await
  }

  pub async fn get_starts_with(
    &self,
    prefix: &(impl TuplePack + Debug),
    limit: Option<usize>,
    snapshot: bool,
  ) -> eyre::Result<Vec<(Vec<u8>, Vec<u8>)>> {
    let (start, end) = self.prefix_tuple_to_range(prefix)?;

    self
      .ref_inner()
      .get_range(&start, &end, limit, snapshot)
      .await
  }
}
