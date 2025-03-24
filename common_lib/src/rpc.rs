use borsh::{BorshDeserialize, BorshSerialize};
use nestify::nest;
use std::error::Error as StdError;
use std::fmt::{Debug, Display};

use crate::{
  crypto::secret_box::ErasedSecretBox, newtypes::Bytes, session_token::SealedSessionToken,
};

// -- Newtypes --

pub enum _OpqMsgRegStart {}
pub type OpqMsgRegStart = Bytes<_OpqMsgRegStart>;

pub enum _OpqMsgRegFinish {}
pub type OpqMsgRegFinish = Bytes<_OpqMsgRegFinish>;

pub enum _OpqMsgLogStart {}
pub type OpqMsgLogStart = Bytes<_OpqMsgLogStart>;

pub enum _OpqMsgLogFinish {}
pub type OpqMsgLogFinish = Bytes<_OpqMsgLogFinish>;

pub enum _OpqMsgRegStartRet {}
pub type OpqMsgRegStartRet = Bytes<_OpqMsgRegStartRet>;

pub enum _OpqMsgLogStartRet {}
pub type OpqMsgLogStartRet = Bytes<_OpqMsgLogStartRet>;

// -- traits --

pub trait RpcTrait: Debug + BorshDeserialize {
  // const DISPLAY_NAME: &'static str;
  type Ret: BorshSerialize + BorshDeserialize + Debug;
  fn into_enum(self) -> RpcEnum;
}

// --- Request types ---
nest! {
  #[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]*
  pub struct Request {
    pub rpc: pub enum RpcEnum {
      Greet(pub struct Greet {
        pub session_token: Bytes<SealedSessionToken>,
        pub name: String,
      }),
      NewCredentials(pub struct NewCredentials { // used for registration, password change and email change. followed by SetCredentials
        pub opq_msg: OpqMsgRegStart,
        pub email: String,
        pub action: pub enum NewCredentialsAction {
          Create,
          Update(Bytes<SealedSessionToken>),
        },
      }),
      SetCredentials(pub struct SetCredentials { // commits credentials after NewCredentials call
        pub secret_server_state: Bytes<ErasedSecretBox>,
        pub opq_msg: OpqMsgRegFinish,
      }),
      LoginStart(pub struct LoginStart {
        pub email: String,
        pub opq_msg: OpqMsgLogStart,
      }),
      LoginFinish(pub struct LoginFinish {
        pub secret_server_state: Bytes<ErasedSecretBox>,
        pub opq_msg: OpqMsgLogFinish,
      }),
      GetEmail(pub struct GetEmail {
        pub session_token: Bytes<SealedSessionToken>,
      }),
    },
    pub client_version: String, // TODO split into platform, api support and build
    pub lang: String, // used for RpcError.message localization
  }
}

// --- Response types ---
nest! {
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
  fn into_enum(self) -> RpcEnum {
    RpcEnum::Greet(self)
  }
}

#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub struct NewCredentialsRet {
  pub secret_server_state: Bytes<ErasedSecretBox>,
  pub opq_msg: OpqMsgRegStartRet,
}

impl RpcTrait for NewCredentials {
  type Ret = NewCredentialsRet;
  fn into_enum(self) -> RpcEnum {
    RpcEnum::NewCredentials(self)
  }
}

#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub struct SetCredentialsRet {
  pub session_token: Bytes<SealedSessionToken>,
}

impl RpcTrait for SetCredentials {
  type Ret = SetCredentialsRet;
  fn into_enum(self) -> RpcEnum {
    RpcEnum::SetCredentials(self)
  }
}

#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub struct LoginStartRet {
  pub secret_server_state: Bytes<ErasedSecretBox>,
  pub opq_msg: OpqMsgLogStartRet,
}
impl RpcTrait for LoginStart {
  type Ret = LoginStartRet;
  fn into_enum(self) -> RpcEnum {
    RpcEnum::LoginStart(self)
  }
}

#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub struct LoginFinishRet {
  pub session_token: Bytes<SealedSessionToken>,
  // secret_master_key
}
impl RpcTrait for LoginFinish {
  type Ret = LoginFinishRet;
  fn into_enum(self) -> RpcEnum {
    RpcEnum::LoginFinish(self)
  }
}

#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub struct GetEmailRet {
  pub email: String,
}
impl RpcTrait for GetEmail {
  type Ret = GetEmailRet;
  fn into_enum(self) -> RpcEnum {
    RpcEnum::GetEmail(self)
  }
}
