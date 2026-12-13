use amadou_common_lib::opaque::OpaqueConf;
use color_eyre::eyre;
use opaque_ke::{
  rand::{rngs::OsRng, thread_rng, Rng},
  ServerSetup,
};

use crate::persistence::traits::TxnTrait;

use super::AppTxn;

impl<T: TxnTrait> AppTxn<T> {
  pub async fn init(&self) -> eyre::Result<()> {
    let mut rng = OsRng;
    let opaque_setup = ServerSetup::<OpaqueConf>::new(&mut rng);
    let opaque_setup_vec = opaque_setup.serialize().to_vec();
    self.create_opaque_setup(&opaque_setup_vec).await?;
    let secret_key: [u8; 32] = thread_rng().gen(); // 256bits
    self.create_server_secret_key(&secret_key).await?;
    Ok(())
  }
}
