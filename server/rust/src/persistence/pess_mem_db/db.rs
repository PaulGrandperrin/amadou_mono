use std::{collections::BTreeMap, sync::Arc};

use color_eyre::eyre;
use foundationdb::tuple::Subspace;
use tokio::sync::Mutex;

use crate::persistence::{app_txn::AppTxn, traits::DbTrait};

use super::txn::PessMemTxn;

/// Pessimistic locking memory database
pub struct PessMemDb {
  pub inner: Arc<Mutex<BTreeMap<Vec<u8>, Vec<u8>>>>,
}

impl DbTrait for PessMemDb {
  type Txn = PessMemTxn;
  const OPTIMISTIC_TXN: bool = false;

  async fn new() -> eyre::Result<Self> {
    Ok(Self {
      inner: Default::default(),
    })
  }

  async fn create_app_txn(&self) -> eyre::Result<AppTxn<Self::Txn>> {
    let mem_txn = PessMemTxn::from(self).await;
    let ss = Subspace::from_bytes(b"");
    Ok(AppTxn::new(mem_txn, ss))
  }

  async fn create_txn(&self) -> eyre::Result<Self::Txn> {
    Ok(PessMemTxn::from(self).await)
  }
}
