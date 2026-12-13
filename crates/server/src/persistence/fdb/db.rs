use color_eyre::eyre::{self};

use crate::persistence::traits::DbTrait;

pub struct FdbDb {
  inner: foundationdb::Database,
}

impl FdbDb {
  /// Explicitly stops and joins the FoundationDB client network thread.
  ///
  /// Call this during server teardown after all [`FdbDb`] handles and in-flight
  /// transactions have been dropped (and never from the FDB network thread itself).
  pub fn stop_network() -> eyre::Result<()> {
    foundationdb::api::stop_network()?;
    Ok(())
  }
}

impl DbTrait for FdbDb {
  type Txn = foundationdb::Transaction;
  const OPTIMISTIC_TXN: bool = true;

  async fn new() -> eyre::Result<Self> {
    tracing::info!("Initializing FoundationDB");
    // In foundationdb >= 0.12, `Database::default()` safely and idempotently initializes
    // the FDB client network. Long-lived binaries call `FdbDb::stop_network()` on shutdown;
    // short-lived CLI binaries rely on foundationdb's process-exit cleanup.
    let db = foundationdb::Database::default()?;

    Ok(Self { inner: db })
  }

  async fn create_txn(&self) -> eyre::Result<Self::Txn> {
    Ok(self.inner.create_trx()?)
  }
}
