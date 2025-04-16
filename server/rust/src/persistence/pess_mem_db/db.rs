use std::{collections::BTreeMap, sync::Arc};

use color_eyre::eyre;
use foundationdb::tuple::Subspace;
use tokio::sync::Mutex;

use crate::persistence::{business::TxnBusiness, traits::DbTrait};

use super::txn::PessMemTxn;

// TODO use im/im-rc to create an optimistic version

/// Pessimistic locking memory database
pub struct PessMemDb {
  pub inner: Arc<Mutex<BTreeMap<Vec<u8>, Vec<u8>>>>,
}

impl PessMemDb {
  pub fn new() -> Self {
    Self {
      inner: Default::default(),
    }
  }
}

impl DbTrait for PessMemDb {
  type Txn = PessMemTxn;

  async fn create_txn(&self) -> eyre::Result<TxnBusiness<Self::Txn>> {
    let mem_txn = PessMemTxn::from(self).await;
    let ss = Subspace::from_bytes(b"");
    Ok(TxnBusiness::new(mem_txn, ss))
  }
}
