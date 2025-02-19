use amadou_common_api::{Greet, GreetRet, RpcError};
use amadou_common_client::api_client::ApiClient;
use flutter_rust_bridge::frb;

pub async fn greet_async_remote(name: String) -> Result<GreetRet, RpcError> {
  ApiClient::new("10.42.0.4", 8080).call(Greet {name})
    .await
    .map_err(|e| e.rpc_error)
}

#[frb(sync)]
pub fn greet_sync(name: String) -> String {
  format!("Hello from sync rust {}", name)
}

#[frb(init)]
pub fn init_app() {
  flutter_rust_bridge::setup_default_user_utils();
}

