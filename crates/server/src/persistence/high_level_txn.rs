use std::sync::{
  atomic::{AtomicBool, Ordering},
  LazyLock,
};

use color_eyre::eyre::{self, bail};
use data_encoding::HEXUPPER;
use foundationdb::tuple::{self, Element, Subspace, TuplePack};
use siphasher::sip::SipHasher24;
use std::fmt::Debug;
use tracing::{instrument, trace};

use super::traits::TxnTrait;

/// We use different subspaces for dev and prod to help prevent catastrophic mistakes
#[cfg(debug_assertions)]
static SUBSPACE: LazyLock<Subspace> = LazyLock::new(|| Subspace::all().subspace(&('d' as u16)));
#[cfg(not(debug_assertions))]
static SUBSPACE: LazyLock<Subspace> = LazyLock::new(|| Subspace::all().subspace(&('p' as u16)));

const RING_PARAMS: &[([u8; 16], u32)] = &[
  // version 0
  (
    [
      // Key for the token hasher
      0x7e, 0x46, 0x11, 0xbf, 0x1c, 0xdc, 0xc3, 0xfb, 0x98, 0xd9, 0xbe, 0x99, 0xd2, 0xad, 0x58, 0x47,
    ],
    5, // numbers of bits in token: 5^2=32 tokens
  ),
];

const CUR_RING_VERSION: usize = 0;
/// @paulg: SipHash is used by Rust's Hashtable, I also considered:
/// - HighwayHash: slower with small keys
/// - XXH3: less DoS-hash resistant
/// - aHash: output not deterministic across platforms
static CUR_HASHER: LazyLock<SipHasher24> =
  LazyLock::new(|| SipHasher24::new_with_key(&RING_PARAMS[CUR_RING_VERSION].0));
const CUR_BITMASK: u64 = u64::MAX << (u64::BITS - RING_PARAMS[CUR_RING_VERSION].1);
const CUR_TOKEN_LEN: usize = ((RING_PARAMS[CUR_RING_VERSION].1 - 1) / 8 + 1) as usize;

pub struct HighLevelTxn<T> {
  inner: Option<T>,
  dirty: AtomicBool,
}

impl<T> Drop for HighLevelTxn<T> {
  fn drop(&mut self) {
    if self.inner.is_some() && self.dirty.load(Ordering::SeqCst) {
      tracing::error!("Dirty transaction neither committed nor canceled (probably because of an error interrupting the request)");
      #[cfg(test)]
      panic!("Dirty transaction neither committed nor canceled");
    }
  }
}

impl<T: TxnTrait> HighLevelTxn<T> {
  // private helper methods
  // NOTE: Pre-release storage layout is not frozen yet; intentionally deferring golden
  // byte-vector tests and online migration shims until launch.

  fn compute_token(partition_key: &[u8]) -> Vec<u8> {
    let hash = CUR_HASHER.hash(partition_key) & CUR_BITMASK;
    let token = &hash.to_be_bytes()[..CUR_TOKEN_LEN];
    (token, CUR_RING_VERSION).pack_to_vec()
  }

  fn all_tokens_iter() -> impl Iterator<Item = Vec<u8>> {
    (0u64..(1 << RING_PARAMS[CUR_RING_VERSION].1 as u64)).map(|i| {
      let token = i << (u64::BITS - RING_PARAMS[CUR_RING_VERSION].1);
      let token = &token.to_be_bytes()[..CUR_TOKEN_LEN];
      (token, CUR_RING_VERSION).pack_to_vec()
    })
  }

  fn compute_raw_key(
    &self,
    partition_key: &(impl TuplePack + Debug),
    clustering_key: &(impl TuplePack + Debug),
  ) -> Vec<u8> {
    let partition_key = partition_key.pack_to_vec();
    let clustering_key = clustering_key.pack_to_vec();
    let token = Self::compute_token(&partition_key);

    let mut raw_key = SUBSPACE.bytes().to_vec();

    raw_key.extend_from_slice(&token);
    raw_key.extend_from_slice(&partition_key);
    raw_key.extend_from_slice(&clustering_key);
    raw_key
  }

  pub fn strip_raw_key(&self, key: Vec<u8>) -> eyre::Result<Vec<u8>> {
    if let Element::Tuple(mut v) = SUBSPACE.unpack(&key)? {
      v.remove(0); // removes consistent hash
      v.remove(0); // removes version
      Ok(Element::Tuple(v).pack_to_vec())
    } else {
      bail!("invalid key tuple");
    }
  }

  fn compute_all_raw_keys<'a>(
    &'a self,
    partition_key: &(impl TuplePack + Debug),
  ) -> impl Iterator<Item = Vec<u8>> + 'a {
    let partition_prefix = partition_key.pack_to_vec();

    Self::all_tokens_iter().map(move |token| {
      let mut raw_key = SUBSPACE.bytes().to_vec();

      raw_key.extend_from_slice(&token);
      raw_key.extend_from_slice(&partition_prefix);
      raw_key
    })
  }

  fn dirty(&self) {
    self.dirty.store(true, Ordering::SeqCst);
  }

  fn ref_inner(&self) -> &T {
    #[expect(
      clippy::expect_used,
      reason = "inner is only taken by consuming commit()/cancel() methods"
    )]
    self.inner.as_ref().expect("HighLevelTxn is not empty")
  }

  fn take_inner(&mut self) -> T {
    #[expect(
      clippy::expect_used,
      reason = "inner is only taken once by consuming commit()/cancel() methods"
    )]
    self.inner.take().expect("HighLevelTxn is not empty")
  }

  fn prefix_to_range(&self, mut prefix: Vec<u8>) -> eyre::Result<(Vec<u8>, Vec<u8>)> {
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
      Element::String(s) => format!("\"{}\"", s),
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
      other @ (Element::BigInt(_)
      | Element::Float(_)
      | Element::Uuid(_)
      | Element::Versionstamp(_)) => format!("{:?}", other),
    }
  }

  async fn _get_range(
    &self,
    start: &[u8],
    end: &[u8],
    limit: Option<usize>,
    snapshot: bool,
  ) -> eyre::Result<Vec<(Vec<u8>, Vec<u8>)>> {
    self
      .ref_inner()
      .get_range(start, end, limit, snapshot)
      .await
      .and_then(|v| {
        v.into_iter()
          .map(|(k, v)| eyre::Ok((self.strip_raw_key(k)?, v)))
          .collect::<eyre::Result<Vec<(Vec<u8>, Vec<u8>)>>>()
      })
      .inspect(|v| {
        v.iter().for_each(|(k, v)| {
          trace!(key = ?self.key_to_pretty_string(k), value = ?v,"Retrieved in range");
        })
      })
  }

  // public methods

  pub fn new(inner: T) -> Self {
    Self {
      inner: Some(inner),
      dirty: AtomicBool::new(false),
    }
  }

  pub fn key_to_pretty_string(&self, key: &[u8]) -> eyre::Result<String> {
    #[expect(
      clippy::unwrap_used,
      reason = "TODO: propagate tuple::unpack error via `?` instead of unwrapping"
    )]
    Ok(Self::element_to_pretty_string(tuple::unpack(key).unwrap()))
  }

  pub fn drop_database(&self) {
    #[cfg(not(debug_assertions))]
    panic!("Attempted to drop database in release mode !!!");
    #[cfg(debug_assertions)]
    {
      self.dirty();
      self
        .ref_inner()
        .clear_range(&SUBSPACE.range().0, &SUBSPACE.range().1);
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

  /// returns true if the key didn't exist yet and was created with the given value
  /// a shame we can't do this in a single operation: <https://github.com/apple/foundationdb/wiki/Proposal:-compare_and_set-mutation>
  pub async fn create(
    &self,
    partition_key: &(impl TuplePack + Debug),
    clustering_key: &(impl TuplePack + Debug),
    value: &[u8],
  ) -> eyre::Result<bool> {
    if self.get(partition_key, clustering_key).await?.is_none() {
      self.set(partition_key, clustering_key, value);
      Ok(true)
    } else {
      Ok(false)
    }
  }

  pub fn set(
    &self,
    partition_key: &(impl TuplePack + Debug),
    clustering_key: &(impl TuplePack + Debug),
    value: &[u8],
  ) {
    tracing::trace!(?partition_key, ?clustering_key, ?value, "Inserting",);
    let key = self.compute_raw_key(partition_key, clustering_key);
    self.ref_inner().set(&key, value);
    self.dirty();
  }

  pub fn atomic_add_i64_and_clear_if_zero(
    &self,
    partition_key: &(impl TuplePack + Debug),
    clustering_key: &(impl TuplePack + Debug),
    value: i64,
  ) {
    tracing::trace!(
      ?partition_key,
      ?clustering_key,
      ?value,
      "Atomic add an clear if zero",
    );

    self.dirty();
    let key = self.compute_raw_key(partition_key, clustering_key);
    self.ref_inner().atomic_add_i64(&key, value);
    self.ref_inner().atomic_compare_and_clear_i64(&key, 0);
  }

  pub fn delete(
    &self,
    partition_key: &(impl TuplePack + Debug),
    clustering_key: &(impl TuplePack + Debug),
  ) {
    tracing::trace!(?partition_key, ?clustering_key, "Deleting",);

    self.dirty();
    self
      .ref_inner()
      .clear(&self.compute_raw_key(partition_key, clustering_key));
  }

  pub async fn get(
    &self,
    partition_key: &(impl TuplePack + Debug),
    clustering_key: &(impl TuplePack + Debug),
  ) -> eyre::Result<Option<Vec<u8>>> {
    let raw_key = self.compute_raw_key(partition_key, clustering_key);
    let value = self
      .ref_inner()
      .get(&raw_key, false)
      .await
      .map_err(|e| eyre::eyre!("Transaction failed: {}", e))?;

    tracing::trace!(
      key = ?self.key_to_pretty_string(&raw_key)?,
      ?value,
      "Retrieved",
    );

    Ok(value)
  }

  pub async fn get_with_conv_opt<TT: TryFrom<Vec<u8>>, U, F: FnOnce(TT) -> Option<U>>(
    &self,
    partition_key: &(impl TuplePack + Debug),
    clustering_key: &(impl TuplePack + Debug),
    f: F,
  ) -> eyre::Result<Option<U>> {
    self
      .get_with_conv(partition_key, clustering_key, f)
      .await
      .map(Option::flatten)
  }

  pub async fn get_with_conv_res<
    TT: TryFrom<Vec<u8>>,
    U,
    F: FnOnce(TT) -> Result<U, E>,
    E: Into<eyre::Report>,
  >(
    &self,
    partition_key: &(impl TuplePack + Debug),
    clustering_key: &(impl TuplePack + Debug),
    f: F,
  ) -> eyre::Result<Option<U>> {
    self
      .get_with_conv(partition_key, clustering_key, |e| f(e).map_err(E::into))
      .await
      .and_then(Option::transpose)
  }

  #[instrument(skip(self, f))]
  pub async fn get_with_conv<TT: TryFrom<Vec<u8>>, U, F: FnOnce(TT) -> U>(
    &self,
    partition_key: &(impl TuplePack + Debug),
    clustering_key: &(impl TuplePack + Debug),
    f: F,
  ) -> eyre::Result<Option<U>> {
    self
      .get(partition_key, clustering_key)
      .await?
      .map(|v| {
        #[expect(
          clippy::map_err_ignore,
          reason = "generic TT::Error has no Display/Debug bound"
        )]
        let converted = v
          .try_into()
          .map_err(|_| eyre::eyre!("TryInto conversion failed"));
        converted.map(f)
      })
      .transpose()
  }

  pub async fn get_clustering_key_range(
    &self,
    partition_key: &(impl TuplePack + Debug),
    clustering_start: &(impl TuplePack + Debug),
    clustering_end: &(impl TuplePack + Debug),
    limit: Option<usize>,
    snapshot: bool,
  ) -> eyre::Result<Vec<(Vec<u8>, Vec<u8>)>> {
    let start = self.compute_raw_key(partition_key, clustering_start);
    let end = self.compute_raw_key(partition_key, clustering_end);

    self._get_range(&start, &end, limit, snapshot).await
  }

  pub async fn get_clustering_key_starts_with(
    &self,
    partition_key: &(impl TuplePack + Debug),
    clustering_prefix: &(impl TuplePack + Debug),
    limit: Option<usize>,
    snapshot: bool,
  ) -> eyre::Result<Vec<(Vec<u8>, Vec<u8>)>> {
    let (start, end) =
      self.prefix_to_range(self.compute_raw_key(partition_key, clustering_prefix))?;

    self._get_range(&start, &end, limit, snapshot).await
  }

  pub async fn get_partition_key_range(
    &self,
    partition_start: &(impl TuplePack + Debug),
    partition_end: &(impl TuplePack + Debug),
    limit: Option<usize>,
    snapshot: bool,
  ) -> eyre::Result<Vec<(Vec<u8>, Vec<u8>)>> {
    let starts = self.compute_all_raw_keys(partition_start);
    let ends = self.compute_all_raw_keys(partition_end);
    let iter = starts.into_iter().zip(ends);

    let mut results = Vec::new();
    for (start, end) in iter {
      results.extend(self._get_range(&start, &end, limit, snapshot).await?);
    }

    Ok(results)
  }

  pub async fn get_partition_key_starts_with(
    &self,
    partition_prefix: &(impl TuplePack + Debug),
    limit: Option<usize>,
    snapshot: bool,
  ) -> eyre::Result<Vec<(Vec<u8>, Vec<u8>)>> {
    let prefixes = self.compute_all_raw_keys(partition_prefix);

    let mut results = Vec::new();
    for prefix in prefixes {
      let (start, end) = self.prefix_to_range(prefix)?;

      results.extend(self._get_range(&start, &end, limit, snapshot).await?);
    }

    Ok(results)
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::persistence::{
    opti_mem_db::{db::OptiMemDb, txn::OptiMemTxn},
    traits::DbTrait,
  };

  async fn setup() -> eyre::Result<(OptiMemDb, HighLevelTxn<OptiMemTxn>)> {
    let db = OptiMemDb::new().await?;
    let txn = db.create_hl_txn().await?;
    Ok((db, txn))
  }

  async fn setup_with_data() -> eyre::Result<(OptiMemDb, HighLevelTxn<OptiMemTxn>)> {
    let (db, txn) = setup().await?;
    txn.set(&"a", &"a", b"");
    txn.set(&"a", &"b", b"");
    txn.set(&"b", &"a", b"");
    txn.set(&"b", &"b", b"");
    txn.commit().await?;
    let txn = db.create_hl_txn().await?;
    Ok((db, txn))
  }

  type UnpackedKv = ((String, String), Vec<u8>);

  fn unpack_keys(v: Vec<(Vec<u8>, Vec<u8>)>) -> eyre::Result<Vec<UnpackedKv>> {
    v.into_iter()
      .map(|(k, v)| Ok((tuple::unpack(&k)?, v)))
      .collect()
  }

  #[tokio::test]
  async fn check_commit() -> eyre::Result<()> {
    let (_db, txn) = setup().await?;
    txn.set(&"a", &"a", b"");
    txn.commit().await?;
    Ok(())
  }

  #[tokio::test]
  async fn check_cancel() -> eyre::Result<()> {
    let (_db, txn) = setup().await?;
    txn.set(&"a", &"a", b"");
    txn.cancel();
    Ok(())
  }

  #[tokio::test]
  async fn check_read_only() -> eyre::Result<()> {
    let (_db, txn) = setup().await?;
    txn.get(&(), &()).await?;
    Ok(())
  }

  #[tokio::test]
  #[should_panic]
  async fn check_unfinished() {
    let (_db, txn) = setup().await.unwrap();
    txn.set(&"a", &"a", b"");
  }

  #[tokio::test]
  async fn get_range() -> eyre::Result<()> {
    let (_, txn) = setup_with_data().await?;

    assert_eq!(
      unpack_keys(
        txn
          .get_clustering_key_range(&"", &"", &"z", None, false)
          .await?
      )?,
      vec![]
    );

    assert_eq!(
      unpack_keys(
        txn
          .get_clustering_key_range(&"c", &"", &"z", None, false)
          .await?
      )?,
      vec![]
    );

    assert_eq!(
      unpack_keys(
        txn
          .get_clustering_key_range(&"a", &"a", &"c", None, false)
          .await?
      )?,
      vec![
        (("a".to_string(), "a".to_string()), vec![]),
        (("a".to_string(), "b".to_string()), vec![]),
      ]
    );

    assert_eq!(
      unpack_keys(
        txn
          .get_clustering_key_range(&"a", &"a", &"a", None, false)
          .await?
      )?,
      vec![]
    );

    assert_eq!(
      unpack_keys(
        txn
          .get_clustering_key_range(&"a", &"a", &"b", None, false)
          .await?
      )?,
      vec![(("a".to_string(), "a".to_string()), vec![]),]
    );

    assert_eq!(
      unpack_keys(
        txn
          .get_clustering_key_range(&"a", &"a", &"c", None, false)
          .await?
      )?,
      vec![
        (("a".to_string(), "a".to_string()), vec![]),
        (("a".to_string(), "b".to_string()), vec![]),
      ]
    );

    assert_eq!(
      unpack_keys(
        txn
          .get_clustering_key_range(&"a", &"b", &"c", None, false)
          .await?
      )?,
      vec![(("a".to_string(), "b".to_string()), vec![]),]
    );

    assert_eq!(
      unpack_keys(
        txn
          .get_clustering_key_range(&"a", &"c", &"z", None, false)
          .await?
      )?,
      vec![]
    );

    Ok(())
  }
}
