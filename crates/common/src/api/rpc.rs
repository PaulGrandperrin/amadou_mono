use borsh::{BorshDeserialize, BorshSerialize};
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
// NOTE: Pre-release wire protocol is not frozen yet; intentionally deferring golden Borsh
// byte-vector tests and migration compatibility shims until launch.
#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub struct Request {
  pub rpc: RpcEnum,
  pub client_version: String, // TODO split into platform, api support and build
  /// used for RpcError.message localization
  pub lang: String,
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub enum RpcEnum {
  Greet(Greet),
  NewCredentials(NewCredentials),
  SetCredentials(SetCredentials),
  LoginStart(LoginStart),
  LoginFinish(LoginFinish),
  GetUserEmail(GetUserEmail),
  GetUserSecretData(GetUserSecretData),
  SetUserSecretData(SetUserSecretData),
  GetUserMatchingProfile(GetUserMatchingProfile),
  SetUserMatchingProfile(SetUserMatchingProfile),
  GetUserMatchingQuery(GetUserMatchingQuery),
  SetUserMatchingQuery(SetUserMatchingQuery),
  GetUserMatchingPage(GetUserMatchingPage),
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub struct Greet {
  pub session_token: BytesOf<SessionTokenSealed>,
  pub name: String,
}

/// Used for registration, password change, and email change; followed by [`SetCredentials`].
#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub struct NewCredentials {
  pub opq_msg: BytesOf<OpqMsgRegStart>,
  pub email: String,
  pub action: NewCredentialsAction,
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub enum NewCredentialsAction {
  Create((BytesOf<UserSecretDataSealed>, MatchingProfile)),
  Update(BytesOf<SessionTokenSealed>),
}

/// Commits credentials after a [`NewCredentials`] call.
#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub struct SetCredentials {
  pub secret_server_state: BytesOf<ServerRegistrationStateSealed>,
  pub opq_msg: BytesOf<OpqMsgRegFinish>,
  pub client_masterkey: BytesOf<UserMasterkeySealed>,
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub struct LoginStart {
  pub email: String,
  pub opq_msg: BytesOf<OpqMsgLogStart>,
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub struct LoginFinish {
  pub secret_server_state: BytesOf<ServerLoginStateSealed>,
  pub opq_msg: BytesOf<OpqMsgLogFinish>,
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub struct GetUserEmail {
  pub session_token: BytesOf<SessionTokenSealed>,
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub struct GetUserSecretData {
  pub session_token: BytesOf<SessionTokenSealed>,
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub struct SetUserSecretData {
  pub session_token: BytesOf<SessionTokenSealed>,
  pub user_secret_data: BytesOf<UserSecretDataSealed>,
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub struct GetUserMatchingProfile {
  pub session_token: BytesOf<SessionTokenSealed>,
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub struct SetUserMatchingProfile {
  pub session_token: BytesOf<SessionTokenSealed>,
  pub matching_profile: MatchingProfile,
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub struct GetUserMatchingQuery {
  pub session_token: BytesOf<SessionTokenSealed>,
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub struct SetUserMatchingQuery {
  pub session_token: BytesOf<SessionTokenSealed>,
  pub matching_query: MatchingQuery,
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub struct GetUserMatchingPage {
  pub session_token: BytesOf<SessionTokenSealed>,
  pub page: MatchingPage,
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
