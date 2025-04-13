use std::collections::BTreeMap;

use color_eyre::eyre;

use crate::persistence::{
  business::TxnBusiness,
  traits::{DbTrait, TxnTrait},
};

pub struct MemTxn {
  inner: BTreeMap<Vec<u8>, Vec<u8>>,
}

impl MemTxn {
  pub fn new() -> Self {
    Self {
      inner: BTreeMap::new(),
    }
  }
}

pub struct MemBtreeDb {
  inner: BTreeMap<Vec<u8>, Vec<u8>>,
}

impl DbTrait for MemBtreeDb {
  type Txn = MemTxn;

  async fn new(dir_path: &[String]) -> eyre::Result<Self> {
    Ok(Self {
      inner: BTreeMap::new(),
    })
  }

  async fn create_txn(&self) -> eyre::Result<TxnBusiness<Self::Txn>> {
    Ok(TxnBusiness::from(MemTxn::new()))
  }
}

impl TxnTrait for MemTxn {
  async fn commit(self) -> eyre::Result<()> {
    todo!()
  }

  fn cancel(self) {
    todo!()
  }

  fn set(&self, key: &(impl foundationdb::tuple::TuplePack + std::fmt::Debug), value: &[u8]) {
    todo!()
  }

  fn atomic_add_u64(
    &self,
    key: &(impl foundationdb::tuple::TuplePack + std::fmt::Debug),
    value: u64,
  ) {
    todo!()
  }

  fn delete(&self, key: &(impl foundationdb::tuple::TuplePack + std::fmt::Debug)) {
    todo!()
  }

  async fn get(
    &self,
    key: &(impl foundationdb::tuple::TuplePack + std::fmt::Debug),
  ) -> eyre::Result<Option<Vec<u8>>> {
    todo!()
  }

  async fn get_with_conv_opt<T: TryFrom<Vec<u8>>, U, F: FnOnce(T) -> Option<U>>(
    &self,
    key: &(impl foundationdb::tuple::TuplePack + std::fmt::Debug),
    f: F,
  ) -> eyre::Result<Option<U>> {
    todo!()
  }

  async fn get_with_conv_res<
    T: TryFrom<Vec<u8>>,
    U,
    F: FnOnce(T) -> Result<U, E>,
    E: Into<eyre::Report>,
  >(
    &self,
    key: &(impl foundationdb::tuple::TuplePack + std::fmt::Debug),
    f: F,
  ) -> eyre::Result<Option<U>> {
    todo!()
  }

  async fn get_with_conv<T: TryFrom<Vec<u8>>, U, F: FnOnce(T) -> U>(
    &self,
    key: &(impl foundationdb::tuple::TuplePack + std::fmt::Debug),
    f: F,
  ) -> eyre::Result<Option<U>> {
    todo!()
  }

  async fn get_range(
    &self,
    start: &(impl foundationdb::tuple::TuplePack + std::fmt::Debug),
    end: &(impl foundationdb::tuple::TuplePack + std::fmt::Debug),
    limit: Option<usize>,
    snapshot: bool,
  ) -> eyre::Result<Vec<(Vec<u8>, Vec<u8>)>> {
    todo!()
  }

  async fn get_starts_with(
    &self,
    prefix: &(impl foundationdb::tuple::TuplePack + std::fmt::Debug),
    limit: Option<usize>,
    snapshot: bool,
  ) -> eyre::Result<Vec<(Vec<u8>, Vec<u8>)>> {
    todo!()
  }

  async fn create(
    &self,
    key: &(impl foundationdb::tuple::TuplePack + std::fmt::Debug),
    value: &[u8],
  ) -> eyre::Result<bool> {
    todo!()
  }

  fn drop_database(&self) {
    todo!()
  }
}
