use core::panic;

use amadou_api::{ErrorAction, Greet, GreetRet, RpcError, RpcTrait};

use crate::{core::{Core, RpcImpl}, error::{ServerError, ServerResult, ResultExt}};

impl RpcImpl for Greet {
  async fn call(&self, core: &Core) -> ServerResult<<Greet as RpcTrait>::Ret> {
    let txn = core.db.create_txn()?;
    let counter = txn.get(self.name.as_bytes()).await?;
    let counter = if let Some(counter) = counter {
      let counter = u64::from_le_bytes(counter.try_into().unwrap());
      counter + 1
    } else {
      0
    };
    txn.insert(self.name.as_bytes(), &counter.to_le_bytes()).await?;
    txn.commit().await?;
    // panic!("Greet panic");
    // return Err(ServerError::new().with_msg("Greet not implemented"));
    // tokio::fs::File::open("/nonexistant").await?;
    // tokio::fs::File::open("/nonexistant").await.with_msg("File not found")?;
    Ok(GreetRet {
      message: format!("Hello, {}, for the {} times!", self.name, counter),
    })
  }
}
