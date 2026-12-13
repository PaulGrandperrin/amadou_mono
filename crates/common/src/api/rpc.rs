use borsh::{BorshDeserialize, BorshSerialize};
use nestify::nest;
use std::fmt::Debug;

use crate::newtypes::bytes_of::BytesOf;

use super::markers::{
  OpqMsgLogFinish, OpqMsgLogStart, OpqMsgLogStartRet, OpqMsgRegFinish, OpqMsgRegStart,
  OpqMsgRegStartRet, ServerLoginStateSealed, ServerRegistrationStateSealed, SessionTokenSealed,
  UserId, UserMasterkeySealed, UserSecretDataSealed,
};
use super::matching_page::MatchingPage;
use super::matching_profile::MatchingProfile;
use super::matching_query::MatchingQuery;

pub trait RpcTrait: Debug + BorshDeserialize {
  // const DISPLAY_NAME: &'static str;
  type Ret: BorshSerialize + BorshDeserialize + Debug;
  fn into_enum(self) -> RpcEnum;
}

// -- Request types ---
// TODO: add golden Borsh byte-vector tests locking Request, RpcEnum (variant order/discriminants),
// and Response serialization once the wire protocol stabilizes so accidental layout changes fail tests.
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
          Create((BytesOf<UserSecretDataSealed>, MatchingProfile)),
          Update(BytesOf<SessionTokenSealed>),
        },
      }),
      SetCredentials(pub struct SetCredentials { // commits credentials after NewCredentials call
        pub secret_server_state: BytesOf<ServerRegistrationStateSealed>,
        pub opq_msg: BytesOf<OpqMsgRegFinish>,
        pub client_masterkey: BytesOf<UserMasterkeySealed>,
      }),
      LoginStart(pub struct LoginStart {
        pub email: String,
        pub opq_msg: BytesOf<OpqMsgLogStart>,
      }),
      LoginFinish(pub struct LoginFinish {
        pub secret_server_state: BytesOf<ServerLoginStateSealed>,
        pub opq_msg: BytesOf<OpqMsgLogFinish>,
      }),
      GetUserEmail(pub struct GetUserEmail {
        pub session_token: BytesOf<SessionTokenSealed>,
      }),
      GetUserSecretData(pub struct GetUserSecretData {
        pub session_token: BytesOf<SessionTokenSealed>,
      }),
      SetUserSecretData(pub struct SetUserSecretData {
        pub session_token: BytesOf<SessionTokenSealed>,
        pub user_secret_data: BytesOf<UserSecretDataSealed>
      }),
      GetUserMatchingProfile(pub struct GetUserMatchingProfile {
        pub session_token: BytesOf<SessionTokenSealed>,
      }),
      SetUserMatchingProfile(pub struct SetUserMatchingProfile {
        pub session_token: BytesOf<SessionTokenSealed>,
        pub matching_profile: MatchingProfile,
      }),
      GetUserMatchingQuery(pub struct GetUserMatchingQuery {
        pub session_token: BytesOf<SessionTokenSealed>,
      }),
      SetUserMatchingQuery(pub struct SetUserMatchingQuery {
        pub session_token: BytesOf<SessionTokenSealed>,
        pub matching_query: MatchingQuery,
      }),
      GetUserMatchingPage(pub struct GetUserMatchingPage {
        pub session_token: BytesOf<SessionTokenSealed>,
        pub page: MatchingPage,
      }),
    },
    pub client_version: String, // TODO split into platform, api support and build
    /// used for RpcError.message localization
    pub lang: String,
  }
}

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
  pub client_masterkey: BytesOf<UserMasterkeySealed>,
  pub user_secret_data: BytesOf<UserSecretDataSealed>,
}
impl RpcTrait for LoginFinish {
  type Ret = LoginFinishRet;
  fn into_enum(self) -> RpcEnum {
    RpcEnum::LoginFinish(self)
  }
}

impl RpcTrait for GetUserEmail {
  type Ret = String;
  fn into_enum(self) -> RpcEnum {
    RpcEnum::GetUserEmail(self)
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

// here we directly return an existing type
impl RpcTrait for GetUserMatchingProfile {
  type Ret = MatchingProfile;
  fn into_enum(self) -> RpcEnum {
    RpcEnum::GetUserMatchingProfile(self)
  }
}

impl RpcTrait for SetUserMatchingProfile {
  type Ret = ();
  fn into_enum(self) -> RpcEnum {
    RpcEnum::SetUserMatchingProfile(self)
  }
}

impl RpcTrait for GetUserMatchingQuery {
  type Ret = MatchingQuery;
  fn into_enum(self) -> RpcEnum {
    RpcEnum::GetUserMatchingQuery(self)
  }
}

impl RpcTrait for SetUserMatchingQuery {
  type Ret = ();
  fn into_enum(self) -> RpcEnum {
    RpcEnum::SetUserMatchingQuery(self)
  }
}

#[derive(BorshSerialize, BorshDeserialize, Debug, PartialEq)]
pub enum MatchingPageResult {
  Ok { user_ids: Vec<BytesOf<UserId>> },
  EndOfPages,
}
impl RpcTrait for GetUserMatchingPage {
  type Ret = MatchingPageResult;
  fn into_enum(self) -> RpcEnum {
    RpcEnum::GetUserMatchingPage(self)
  }
}
