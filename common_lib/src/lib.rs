use borsh::{BorshDeserialize, BorshSerialize};
use std::fmt::{Debug, Display};
use nestify::nest;
use std::error::Error as StdError;

// FIX add again when https://github.com/fzyzcjy/flutter_rust_bridge/issues/2553 is fixed

/// flutter_rust_bridge:ignore
// pub const HTTP_PATH: &str = "api/v1";

pub trait RpcTrait: Debug + BorshDeserialize{
  // const DISPLAY_NAME: &'static str;
  type Ret: BorshSerialize + BorshDeserialize;
  fn into_enum(self) -> RpcEnum;
}

// --- Request type ---
nest!{
  #[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]*
  pub struct Request {
    pub rpc: pub enum RpcEnum {
      Greet(pub struct Greet {
        pub name: String,
      }),
    },
    pub client_version: String, // TODO split into platform, api support and build
  }
}

// --- Reponse type ---
nest!{
  #[derive(BorshSerialize, BorshDeserialize, Debug)]*
  pub struct Response<RpcRet> {
    pub rpc_result: Result<
      RpcRet,
      pub struct RpcError {
        pub message: Option<String>,
        pub action: pub enum ErrorAction {
          None,
          UpgradeClient,
          GoHomePage,
          Logout,
          DeleteCache,
          DeleteCacheAndData,
          RestartApp,
          ResetAll, // Logout + DeleteCacheAndData + RestartApp
        },
      },
    >,
  }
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

// --- RPC return types ---

#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub struct GreetRet {
    pub message: String,
}

impl RpcTrait for Greet {
    type Ret = GreetRet;
    fn into_enum(self) -> RpcEnum {RpcEnum::Greet(self)}
}
