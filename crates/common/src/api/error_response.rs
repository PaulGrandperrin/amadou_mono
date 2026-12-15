use std::error::Error as StdError;
use std::fmt::Display;

use borsh::{BorshDeserialize, BorshSerialize};

#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub struct Response<RpcRet> {
  pub rpc_result: Result<RpcRet, RpcError>,
}

#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub struct RpcError {
  pub message: Option<String>,
  pub action: ErrorAction,
}

#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub enum ErrorAction {
  None,
  UpgradeClient,
  GoHomePage,
  Logout,
  DeleteCache,
  DeleteCacheAndData,
  RestartApp,
  ResetAll, // Logout + DeleteCacheAndData + RestartApp
}

impl Display for RpcError {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    write!(f, "RpcError with action {:?}", self.action)?;
    if let Some(ref message) = self.message {
      write!(f, " and message {}", message)?;
    }
    Ok(())
  }
}

impl StdError for RpcError {}
