pub mod txn;

use std::sync::atomic::AtomicBool;

use color_eyre::eyre;
use txn::Txn;


static FDB_INITIALIZED: AtomicBool = AtomicBool::new(false);

pub struct Db {
  inner: foundationdb::Database,
  _guard: foundationdb::api::NetworkAutoStop,
}

impl Db {
  pub fn new() -> eyre::Result<Self> {
    tracing::info!("Initializing FoundationDB");
    if FDB_INITIALIZED.swap(true, std::sync::atomic::Ordering::SeqCst) {
      Err(eyre::eyre!("FoundationDB can only be initialized once"))
    } else {
      let fdb_guard = unsafe { foundationdb::boot() }; // safe because can only be called once and guard is dropped before the program exits
      let db = foundationdb::Database::default()?;
      Ok(Self { inner: db, _guard: fdb_guard })
    }
  }

  pub fn create_txn(&self) -> eyre::Result<Txn> {
    let trx = self.inner.create_trx()?;
    let txn = Txn::from(trx);
    Ok(txn)
  }
}