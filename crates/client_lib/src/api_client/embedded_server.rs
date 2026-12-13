use std::sync::Arc;

use amadou_common_lib::api::{
  error_response::Response,
  rpc::{Request, RpcTrait},
};
use amadou_server::{
  core::Core,
  persistence::{opti_mem_db::db::OptiMemDb, traits::DbTrait},
};
use color_eyre::eyre;

use crate::api_error::{ApiError, ApiResult};

use super::trait_::ApiClientTrait;

#[derive(Clone)]
pub struct ApiClientEmbeddedServer {
  server_core: Arc<Core<OptiMemDb>>,
  lang: String,
}

impl ApiClientTrait for ApiClientEmbeddedServer {
  async fn new(_host: &str, _port: u16, _ssl: bool, lang: String) -> eyre::Result<Self> {
    let db = OptiMemDb::new().await?;
    let txn = db.create_app_txn().await?;
    txn.init().await?;
    txn.commit().await?;
    Ok(Self {
      server_core: Arc::new(Core::new(db).await?),
      lang,
    })
  }

  async fn call<T: RpcTrait>(&self, c: T) -> ApiResult<T::Ret> {
    let req = Request {
      rpc: c.into_enum(),
      client_version: "0.0.0".to_owned(),
      lang: self.lang.clone(),
    };
    let body = borsh::to_vec(&req)?;

    let res = self.server_core.api_dispatcher(&body).await;

    let ret: Response<T::Ret> = borsh::from_slice(&res)?;
    ret.rpc_result.map_err(ApiError::from_rpc_err)
  }
}
