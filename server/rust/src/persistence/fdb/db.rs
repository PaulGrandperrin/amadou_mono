use std::sync::atomic::AtomicBool;

use color_eyre::eyre::{self};

use crate::persistence::traits::DbTrait;

static FDB_INITIALIZED: AtomicBool = AtomicBool::new(false);
pub struct FdbDb {
  inner: foundationdb::Database,
  _guard: foundationdb::api::NetworkAutoStop,
}

impl DbTrait for FdbDb {
  type Txn = foundationdb::Transaction;
  const OPTIMISTIC_TXN: bool = true;

  async fn new() -> eyre::Result<Self> {
    tracing::info!("Initializing FoundationDB");
    if FDB_INITIALIZED.swap(true, std::sync::atomic::Ordering::SeqCst) {
      Err(eyre::eyre!("FoundationDB can only be initialized once"))
    } else {
      let fdb_guard = unsafe { foundationdb::boot() }; // safe because can only be called once and guard is dropped before the program exits
      let db = foundationdb::Database::default()?;

      Ok(Self {
        inner: db,
        _guard: fdb_guard,
      })
    }
  }

  async fn create_txn(&self) -> eyre::Result<Self::Txn> {
    Ok(self.inner.create_trx()?)
  }
}
