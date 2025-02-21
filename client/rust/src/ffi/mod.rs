use amadou_common_api::{Greet, RpcError};
use amadou_common_client::api_client::ApiClient;
use flutter_rust_bridge::{frb, DartFnFuture};

#[frb(init)]
pub fn init_app() {
  flutter_rust_bridge::setup_default_user_utils();
}

pub struct FfiApiClient(ApiClient, Box<dyn Fn(String) -> DartFnFuture<u32> + Send + Sync>);

impl FfiApiClient {
  #[frb(sync)]
  pub fn new(host: String, port: u16, cb: impl Fn(String) -> DartFnFuture<u32> + Send + Sync + 'static) -> Self {
    println!("Connecting to {}:{}", host, port);
    FfiApiClient(ApiClient::new(&host, port), Box::new(cb))
  }

  pub async fn greet(&self, name: String) -> Result<String, RpcError> {
    let count = self.1(name.clone()).await;
    self.0.call(Greet { name })
      .await
      .map(|m| format!("{}, {} times", m.message, count))
      .map_err(|e| e.rpc_error)
  }
}
