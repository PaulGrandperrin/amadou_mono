use std::sync::atomic::AtomicBool;

use color_eyre::eyre::{self, eyre};
use foundationdb::{
  directory::{Directory, DirectoryOutput, DirectorySubspace},
  tuple::Subspace,
};
use opaque_ke::rand::{self, Rng};

use crate::{
  constants::FDB_DIRECTORY,
  persistence::{app_txn::AppTxn, high_level_txn::HighLevelTxn, traits::DbTrait},
};

static FDB_INITIALIZED: AtomicBool = AtomicBool::new(false);
pub struct FdbDb {
  inner: foundationdb::Database,
  _guard: foundationdb::api::NetworkAutoStop,
  dss: DirectorySubspace,
  dir_path: Vec<String>,
  instance_id: [u8; 16], // 128bits random ID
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
      let dir_path = vec![String::from(FDB_DIRECTORY)];

      let trans = db.create_trx()?;
      let (dss, instance_id) = Self::create_or_open_dir(&trans, &dir_path).await?;

      // check if the instance_id is already set
      let instance_id = if let Some(instance_id) = instance_id {
        instance_id
      } else {
        // if not, generate a new one and set it
        tracing::info!("Generating new instance ID");
        let instance_id = rand::thread_rng().gen::<[u8; 16]>(); // 128bits
        trans.set(&dss.pack(&("instance_id")), &instance_id);
        instance_id
      };

      trans.commit().await.map_err(|e| eyre!("{:?}", e))?;

      Ok(Self {
        inner: db,
        _guard: fdb_guard,
        dss,
        dir_path,
        instance_id,
      })
    }
  }

  async fn create_app_txn(&self) -> eyre::Result<AppTxn<Self::Txn>> {
    let trans = self.inner.create_trx()?;
    #[cfg(debug_assertions)]
    // when in dev mode, reopen the directory all the time and check the instance_id in case the database recreated from scratch while the server is running
    let txn = {
      let (dss, instance_id) = Self::create_or_open_dir(&trans, &self.dir_path).await?;
      assert_eq!(instance_id, Some(self.instance_id), "Instance ID mismatch");
      HighLevelTxn::new(trans, Subspace::from_bytes(dss.bytes()))
    };
    #[cfg(not(debug_assertions))]
    let txn = HighLevelTxn::new(trans, Subspace::from_bytes(self.dss.bytes()));
    Ok(AppTxn::from(txn))
  }

  async fn create_txn(&self) -> eyre::Result<Self::Txn> {
    Ok(self.inner.create_trx()?)
  }
}

impl FdbDb {
  async fn create_or_open_dir(
    trans: &foundationdb::Transaction,
    dir_path: &[String],
  ) -> eyre::Result<(DirectorySubspace, Option<[u8; 16]>)> {
    let root_dir = foundationdb::directory::DirectoryLayer::default();
    let dir_out = root_dir
      .create_or_open(trans, dir_path, None, None)
      .await
      .map_err(|e| eyre!("{:?}", e))?;
    let dss = if let DirectoryOutput::DirectorySubspace(ss) = dir_out {
      ss
    } else {
      unreachable!()
    };
    let instance_id = trans
      .get(&dss.pack(&("instance_id")), false)
      .await?
      .map(|v| {
        v.to_vec()
          .try_into()
          .map_err(|e| eyre!("Failed to convert Vec<u8> to [u8; 16]: {:?}", e))
      })
      .transpose()?;
    Ok((dss, instance_id))
  }
}
