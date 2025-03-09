use flutter_rust_bridge::frb;

// mirrored typed must be imported publicly (aka reexported) 
pub use amadou_api::rpc::{RpcError, ErrorAction};

#[frb(mirror(RpcError))]
pub struct _RpcError {
  pub message: Option<String>,
  pub action: ErrorAction,
}

#[frb(mirror(ErrorAction))]
pub enum _ErrorAction {
  None,
  UpgradeClient,
  GoHomePage,
  Logout,
  DeleteCache,
  DeleteCacheAndData,
  RestartApp,
  ResetAll, // Logout + DeleteCacheAndData + RestartApp
}
