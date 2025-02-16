use core::panic;

use amadou_common_api::{ErrorAction, Greet, GreetRet, RpcError, RpcTrait};

use crate::{core::{Core, RpcImpl}, error::{ServerError, ServerResult, ResultExt}};

impl RpcImpl for Greet {
  async fn call(&self, core: &Core) -> ServerResult<<Greet as RpcTrait>::Ret> {
    let _ = core;
    // panic!("Greet panic");
    // return Err(ServerError::new().with_msg("Greet not implemented"));
    // tokio::fs::File::open("/nonexistant").await?;
    // tokio::fs::File::open("/nonexistant").await.with_msg("File not found")?;
    Ok(GreetRet {
      message: format!("Hello, {}!", self.name),
    })
  }
}
