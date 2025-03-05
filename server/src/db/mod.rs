pub mod txn;

use std::sync::atomic::AtomicBool;

use color_eyre::eyre::{self, eyre};
use foundationdb::directory::{Directory, DirectoryOutput, DirectorySubspace};
use txn::Txn;

static FDB_INITIALIZED: AtomicBool = AtomicBool::new(false);
pub struct Db {
  inner: foundationdb::Database,
  _guard: foundationdb::api::NetworkAutoStop,
  dss: DirectorySubspace,
}

impl Db {
  pub async fn new(dir_path: &[String]) -> eyre::Result<Self> {
    tracing::info!("Initializing FoundationDB");
    if FDB_INITIALIZED.swap(true, std::sync::atomic::Ordering::SeqCst) {
      Err(eyre::eyre!("FoundationDB can only be initialized once"))
    } else {
      let fdb_guard = unsafe { foundationdb::boot() }; // safe because can only be called once and guard is dropped before the program exits
      let db = foundationdb::Database::default()?;

      let txn = db.create_trx()?;
      let root_dir = foundationdb::directory::DirectoryLayer::default();
      let dir_out = root_dir.create_or_open(&txn, &dir_path, None, None).await.map_err(|e| eyre!("{:?}", e))?;
      let dss = if let DirectoryOutput::DirectorySubspace(ss) = dir_out { ss } else { unreachable!() };
      txn.commit().await.map_err(|e| eyre!("{:?}", e))?;

      Ok(Self { inner: db, _guard: fdb_guard, dss })
    }
  }

  pub fn create_txn(&self) -> eyre::Result<Txn> {
    let trx = self.inner.create_trx()?;
    let txn = Txn::from_parts(trx, self.dss.clone());
    Ok(txn)
  }
}