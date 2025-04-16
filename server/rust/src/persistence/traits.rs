use amadou_common_lib::opaque::OpaqueConf;
use color_eyre::eyre;
use foundationdb::tuple::Subspace;
use opaque_ke::{
  rand::{rngs::OsRng, thread_rng, Rng},
  ServerSetup,
};
use std::future::Future;

use super::{app_txn::AppTxn, high_level_txn::HighLevelTxn};

pub trait DbTrait: Sized + Sync {
  type Txn: TxnTrait + Send + Sync;

  fn new() -> impl Future<Output = eyre::Result<Self>>;

  /// Create a application transaction
  fn create_app_txn(&self) -> impl Future<Output = eyre::Result<AppTxn<Self::Txn>>> + Send;

  /// Create a high level transaction
  fn create_hl_txn(
    &self,
    ss: Subspace,
  ) -> impl Future<Output = eyre::Result<HighLevelTxn<Self::Txn>>> + Send {
    async move {
      let txn = self.create_txn().await?;
      Ok(HighLevelTxn::new(txn, ss))
    }
  }

  /// Create a (raw / low level) transaction
  fn create_txn(&self) -> impl Future<Output = eyre::Result<Self::Txn>> + Send;

  fn init(&self) -> impl Future<Output = eyre::Result<()>> {
    async {
      let txn = self.create_app_txn().await?;
      let mut rng = OsRng;
      let opaque_setup = ServerSetup::<OpaqueConf>::new(&mut rng);
      let opaque_setup_vec = opaque_setup.serialize().to_vec();
      txn.create_opaque_setup(&opaque_setup_vec).await?;
      let secret_key: [u8; 32] = thread_rng().gen(); // 256bits
      txn.create_server_secret_key(&secret_key).await?;
      txn.commit().await?;
      Ok(())
    }
  }
  fn drop(&self) -> impl Future<Output = eyre::Result<()>> {
    async {
      let txn = self.create_app_txn().await?;
      txn.drop_database();
      txn.commit().await?;
      Ok(())
    }
  }
}

pub trait TxnTrait {
  fn get(
    &self,
    key: &[u8],
    snapshot: bool,
  ) -> impl Future<Output = eyre::Result<Option<Vec<u8>>>> + Send;
  fn commit(self) -> impl Future<Output = eyre::Result<()>> + Send;
  fn cancel(self);
  fn set(&self, key: &[u8], value: &[u8]);
  fn atomic_add_i64(&self, key: &[u8], value: i64);
  fn atomic_compare_and_clear_i64(&self, key: &[u8], value: i64);
  fn clear(&self, key: &[u8]);
  fn clear_range(&self, start: &[u8], end: &[u8]);
  fn get_range(
    &self,
    start: &[u8],
    end: &[u8],
    limit: Option<usize>,
    snapshot: bool,
  ) -> impl Future<Output = eyre::Result<Vec<(Vec<u8>, Vec<u8>)>>> + Send;
}

#[cfg(test)]
mod tests {
  use super::*;

  async fn set_get<Db: DbTrait>() -> eyre::Result<()> {
    let db = Db::new().await?;
    let txn = db.create_txn().await?;
    txn.set(b"a", b"a");
    assert_eq!(txn.get(b"a", false).await?, Some(b"a".to_vec()));
    Ok(())
  }

  macro_rules! duplicate_tests {
    ($($name:ident),*) => {
      mod opti_mem_db {
        use super::*;
        use crate::persistence::opti_mem_db::db::OptiMemDb;

        $(
          #[tokio::test]
          async fn $name() -> eyre::Result<()> {
            super::$name::<OptiMemDb>().await
          }
        )*
      }

      mod pess_mem_db {
        use super::*;
        use crate::persistence::pess_mem_db::db::PessMemDb;

        $(
          #[tokio::test]
          async fn $name() -> eyre::Result<()> {
            super::$name::<PessMemDb>().await
          }
        )*
      }
    };
  }

  duplicate_tests!(set_get);
}
