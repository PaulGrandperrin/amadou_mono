use amadou_common_api::{Greet, GreetRet};

use crate::core::{ApiMeth, Core};


impl ApiMeth for Greet {
  async fn call(&self, core: &Core) -> GreetRet {
    let _ = core;
    GreetRet {
      message: format!("Hello, {}!", self.name),
    }
  }
}