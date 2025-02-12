use amadou_common_api::{Api, ApiTrait};
use color_eyre::eyre;

pub trait ApiMeth: ApiTrait {
  async fn call(&self, core: &Core) -> Self::Ret;
}

pub struct Core;

impl Core {
  pub async fn api_dispatcher(&self, body: &[u8]) -> eyre::Result<Vec<u8>> {
    let api: Api = borsh::from_slice(body)?;

    match api {
      Api::Greet(meth) => self.api_call_meth_serialize(meth).await,
    }
  }

  // ---

  async fn api_call_meth_serialize<T: ApiMeth>(&self, meth: T) -> eyre::Result<Vec<u8>> {
    let ret = meth.call(&self).await;
    borsh::to_vec(&ret).map_err(|e| eyre::Report::new(e))
  }
}
