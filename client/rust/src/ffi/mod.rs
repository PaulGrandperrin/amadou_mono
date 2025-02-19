use amadou_common_api::{Greet, GreetRet, RpcError};
use amadou_common_client::api_client::ApiClient;
use flutter_rust_bridge::frb;

#[frb(init)]
pub fn init_app() {
  flutter_rust_bridge::setup_default_user_utils();
}

pub struct FfiApiClient(ApiClient);

impl FfiApiClient {
  #[frb(sync)]
  pub fn new(host: String, port: u16) -> Self {
    FfiApiClient(ApiClient::new(&host, port))
  }

  pub async fn greet(&self, name: String) -> Result<GreetRet, RpcError> {
    self.0.call(Greet { name }).await.map_err(|e| e.rpc_error)
  }
}
