use amadou_common_lib::opaque::OpaqueConf;
use color_eyre::eyre;
use opaque_ke::ServerSetup;
use rand::{rand_core::UnwrapErr, rngs::SysRng, TryRng};

use crate::persistence::traits::TxnTrait;

use super::AppTxn;

impl<T: TxnTrait> AppTxn<T> {
  pub async fn init(&self) -> eyre::Result<()> {
    let mut rng = UnwrapErr(SysRng);
    let opaque_setup = ServerSetup::<OpaqueConf>::new(&mut rng);
    let opaque_setup_vec = opaque_setup.serialize().to_vec();
    self.create_opaque_setup(&opaque_setup_vec).await?;
    let mut secret_key = [0u8; 32]; // 256bits
    SysRng.try_fill_bytes(&mut secret_key)?;
    self.create_server_secret_key(&secret_key).await?;
    Ok(())
  }
}
