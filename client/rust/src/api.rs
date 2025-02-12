// dart async, rust async
pub async fn greet_async_remote(name: String) -> String {
  amadou_common_client::Client::new("localhost", 8080).greet(&name)
    .await.unwrap_or_else(|e| format!("client failed: {:?}", e))
}

// dart sync, rust sync
#[flutter_rust_bridge::frb(sync)]
pub fn greet_sync(name: String) -> String {
  format!("Hello from sync rust {}", name)
}

#[flutter_rust_bridge::frb(init)]
pub fn init_app() {
  // Default utilities - feel free to customize
  flutter_rust_bridge::setup_default_user_utils();
}