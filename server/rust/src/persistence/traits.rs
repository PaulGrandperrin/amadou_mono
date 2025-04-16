use amadou_common_lib::opaque::OpaqueConf;
use color_eyre::eyre;
use opaque_ke::{
  rand::{rngs::OsRng, thread_rng, Rng},
  ServerSetup,
};
use std::future::Future;

use super::business::TxnBusiness;

pub trait DbTrait: Sync {
  type Txn: TxnTrait + Send + Sync;
  fn create_txn(&self) -> impl Future<Output = eyre::Result<TxnBusiness<Self::Txn>>> + Send;
  fn init(&self) -> impl Future<Output = eyre::Result<()>> {
    async {
      let txn = self.create_txn().await?;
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
      let txn = self.create_txn().await?;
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
