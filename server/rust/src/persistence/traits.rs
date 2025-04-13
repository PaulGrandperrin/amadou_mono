use color_eyre::eyre;
use foundationdb::{directory::DirectorySubspace, tuple::TuplePack};
use std::fmt::Debug;

use super::business::TxnBusiness;

pub trait DbTrait: Sized {
  type Txn: TxnTrait;

  async fn new(dir_path: &[String]) -> eyre::Result<Self>;

  async fn create_txn(&self) -> eyre::Result<TxnBusiness<Self::Txn>>;
}

pub trait TxnTrait {
  fn from_parts(inner: foundationdb::Transaction, dss: DirectorySubspace) -> Self;
  fn get_dss(&self) -> &DirectorySubspace;

  async fn commit(self) -> eyre::Result<()>;

  fn cancel(self);

  fn set(&self, key: &(impl TuplePack + Debug), value: &[u8]);

  fn atomic_add_u64(&self, key: &(impl TuplePack + Debug), value: u64);

  fn delete(&self, key: &(impl TuplePack + Debug));

  async fn get(&self, key: &(impl TuplePack + Debug)) -> eyre::Result<Option<Vec<u8>>>;

  async fn get_with_conv_opt<T: TryFrom<Vec<u8>>, U, F: FnOnce(T) -> Option<U>>(
    &self,
    key: &(impl TuplePack + Debug),
    f: F,
  ) -> eyre::Result<Option<U>>;

  async fn get_with_conv_res<
    T: TryFrom<Vec<u8>>,
    U,
    F: FnOnce(T) -> Result<U, E>,
    E: Into<eyre::Report>,
  >(
    &self,
    key: &(impl TuplePack + Debug),
    f: F,
  ) -> eyre::Result<Option<U>>;

  // #[instrument(skip(self, f))]
  async fn get_with_conv<T: TryFrom<Vec<u8>>, U, F: FnOnce(T) -> U>(
    &self,
    key: &(impl TuplePack + Debug),
    f: F,
  ) -> eyre::Result<Option<U>>;

  async fn get_range(
    &self,
    start: &(impl TuplePack + Debug),
    end: &(impl TuplePack + Debug),
    limit: Option<usize>,
    snapshot: bool,
  ) -> eyre::Result<Vec<(Vec<u8>, Vec<u8>)>>;

  async fn get_starts_with(
    &self,
    prefix: &(impl TuplePack + Debug),
    limit: Option<usize>,
    snapshot: bool,
  ) -> eyre::Result<Vec<(Vec<u8>, Vec<u8>)>>;

  /// returns previous value if the key didn't exist yet and was created with the given value
  /// a shame we can't do this in a single transaction: https://github.com/apple/foundationdb/wiki/Proposal:-compare_and_set-mutation
  async fn create(&self, key: &(impl TuplePack + Debug), value: &[u8]) -> eyre::Result<bool>;

  fn drop_database(&self);
}
