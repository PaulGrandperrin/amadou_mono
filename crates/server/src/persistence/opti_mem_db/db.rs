use std::sync::Arc;

use color_eyre::eyre;
use im::OrdMap;
use tokio::sync::RwLock;

use crate::persistence::traits::DbTrait;

use super::txn::OptiMemTxn;

/// Optimistic locking memory database
/// We use an immutable datastructure to cheaply create clones of the whole db
/// for each transaction.
/// When commiting, if the database version didn't change since the begining of the transaction,
/// we replace the original db with the cloned that we modified in the transaction.
/// in the transaction
pub type OptiMemStore = Arc<RwLock<(OrdMap<Vec<u8>, Vec<u8>>, u64)>>;

pub struct OptiMemDb {
  pub inner: OptiMemStore,
}

impl DbTrait for OptiMemDb {
  type Txn = OptiMemTxn;
  const OPTIMISTIC_TXN: bool = true;

  async fn new() -> eyre::Result<Self> {
    Ok(Self {
      inner: Default::default(),
    })
  }

  async fn create_txn(&self) -> eyre::Result<Self::Txn> {
    Ok(OptiMemTxn::from(self).await)
  }
}
