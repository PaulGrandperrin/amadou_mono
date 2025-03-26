use borsh::{BorshDeserialize, BorshSerialize};
use nestify::nest;
use std::error::Error as StdError;
use std::fmt::{Debug, Display};

use crate::newtypes::bytes_of::BytesOf;

// -- Newtypes markers --

pub enum OpqMsgRegStart {}
pub enum OpqMsgRegFinish {}
pub enum OpqMsgLogStart {}
pub enum OpqMsgLogFinish {}
pub enum OpqMsgRegStartRet {}
pub enum OpqMsgLogStartRet {}

pub enum UserSecretDataSealed {}
pub enum ClientMasterkeySealed {}
pub enum ServerRegistrationStateSealed {}
pub enum ServerLoginStateSealed {}
pub enum SessionTokenSealed {}

// -- traits --

pub trait RpcTrait: Debug + BorshDeserialize {
  // const DISPLAY_NAME: &'static str;
  type Ret: BorshSerialize + BorshDeserialize + Debug;
  fn into_enum(self) -> RpcEnum;
}

// -- Request types ---
nest! {
  #[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]*
  pub struct Request {
    pub rpc: pub enum RpcEnum {
      Greet(pub struct Greet {
        pub session_token: BytesOf<SessionTokenSealed>,
        pub name: String,
      }),
      NewCredentials(pub struct NewCredentials { // used for registration, password change and email change. followed by SetCredentials
        pub opq_msg: BytesOf<OpqMsgRegStart>,
        pub email: String,
        pub action: pub enum NewCredentialsAction {
          Create(BytesOf<UserSecretDataSealed>),
          Update(BytesOf<SessionTokenSealed>),
        },
      }),
      SetCredentials(pub struct SetCredentials { // commits credentials after NewCredentials call
        pub secret_server_state: BytesOf<ServerRegistrationStateSealed>,
        pub opq_msg: BytesOf<OpqMsgRegFinish>,
        pub client_masterkey: BytesOf<ClientMasterkeySealed>,
      }),
      LoginStart(pub struct LoginStart {
        pub email: String,
        pub opq_msg: BytesOf<OpqMsgLogStart>,
      }),
      LoginFinish(pub struct LoginFinish {
        pub secret_server_state: BytesOf<ServerLoginStateSealed>,
        pub opq_msg: BytesOf<OpqMsgLogFinish>,
      }),
      GetEmail(pub struct GetEmail {
        pub session_token: BytesOf<SessionTokenSealed>,
      }),
      GetUserSecretData(pub struct GetUserSecretData {
        pub session_token: BytesOf<SessionTokenSealed>,
      }),
      SetUserSecretData(pub struct SetUserSecretData {
        pub session_token: BytesOf<SessionTokenSealed>,
        pub user_secret_data: BytesOf<UserSecretDataSealed>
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
  pub secret_server_state: BytesOf<ServerRegistrationStateSealed>,
  pub opq_msg: BytesOf<OpqMsgRegStartRet>,
}

impl RpcTrait for NewCredentials {
  type Ret = NewCredentialsRet;
  fn into_enum(self) -> RpcEnum {
    RpcEnum::NewCredentials(self)
  }
}

#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub struct SetCredentialsRet {
  pub session_token: BytesOf<SessionTokenSealed>,
}

impl RpcTrait for SetCredentials {
  type Ret = SetCredentialsRet;
  fn into_enum(self) -> RpcEnum {
    RpcEnum::SetCredentials(self)
  }
}

#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub struct LoginStartRet {
  pub secret_server_state: BytesOf<ServerLoginStateSealed>,
  pub opq_msg: BytesOf<OpqMsgLogStartRet>,
}
impl RpcTrait for LoginStart {
  type Ret = LoginStartRet;
  fn into_enum(self) -> RpcEnum {
    RpcEnum::LoginStart(self)
  }
}

#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub struct LoginFinishRet {
  pub session_token: BytesOf<SessionTokenSealed>,
  pub client_masterkey: BytesOf<ClientMasterkeySealed>,
  pub user_secret_data: BytesOf<UserSecretDataSealed>,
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

// here we directly return an existing type
impl RpcTrait for GetUserSecretData {
  type Ret = BytesOf<UserSecretDataSealed>;
  fn into_enum(self) -> RpcEnum {
    RpcEnum::GetUserSecretData(self)
  }
}

impl RpcTrait for SetUserSecretData {
  type Ret = ();
  fn into_enum(self) -> RpcEnum {
    RpcEnum::SetUserSecretData(self)
  }
}
