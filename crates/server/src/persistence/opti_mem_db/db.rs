use std::{collections::BTreeMap, sync::Arc};

use color_eyre::eyre;
use tokio::sync::RwLock;

use crate::persistence::traits::DbTrait;

use super::txn::OptiMemTxn;

/// Optimistic locking memory database.
///
/// Stores snapshots behind an [`Arc<BTreeMap<_, _>>`] so each transaction takes
/// an O(1) snapshot on creation and clones lazily via copy-on-write (`Arc::make_mut`)
/// only on its first mutation. When committing, if the database version has not
/// changed since transaction start, the committed snapshot replaces the store.
pub type OptiMemStore = Arc<RwLock<(Arc<BTreeMap<Vec<u8>, Vec<u8>>>, u64)>>;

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
