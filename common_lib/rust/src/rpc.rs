use borsh::{BorshDeserialize, BorshSerialize};
use color_eyre::eyre::{self, bail};
use nestify::nest;
use std::error::Error as StdError;
use std::fmt::{Debug, Display};
use std::str::FromStr;

use crate::newtypes::bytes_of::BytesOf;

// -- Newtypes markers --

pub enum OpqMsgRegStart {}
pub enum OpqMsgRegFinish {}
pub enum OpqMsgLogStart {}
pub enum OpqMsgLogFinish {}
pub enum OpqMsgRegStartRet {}
pub enum OpqMsgLogStartRet {}

pub enum UserSecretDataSealed {}
pub enum UserMasterkeySealed {}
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
          Create((BytesOf<UserSecretDataSealed>, UserMatchingProfile)),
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
        pub matching_profile: #[derive(PartialEq)] pub struct UserMatchingProfile {
          pub birth_year: u16,
          pub sex_gender: ProfileSexGender,
          pub geolocalisation: Option<(f64, f64)>,
        },
      }),
      GetUserMatchingQuery(pub struct GetUserMatchingQuery {
        pub session_token: BytesOf<SessionTokenSealed>,
      }),
      SetUserMatchingQuery(pub struct SetUserMatchingQuery {
        pub session_token: BytesOf<SessionTokenSealed>,
        pub matching_query: #[derive(PartialEq)] pub struct UserMatchingQuery {
          /// in meters
          pub search_distance: f64,
          /// inclusive
          pub birth_year_min: u16,
          /// inclusive
          pub birth_year_max: u16,

          pub sex_gender: QuerySexGender,
        },
      }),
      GetUserMatchingPage(pub struct GetUserMatchingPage {
        pub session_token: BytesOf<SessionTokenSealed>,
        pub page: #[derive(Copy, PartialEq)] pub enum MatchingPage {
          /// returns the same page as the previous request
          Current,
          /// returns the next page of results
          Next,
        }
      }),
    },
    pub client_version: String, // TODO split into platform, api support and build
    /// used for RpcError.message localization
    pub lang: String,
  }
}

impl FromStr for MatchingPage {
  type Err = eyre::Report;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s.chars().next() {
      Some('c' | 'C') => Ok(Self::Current),
      Some('n' | 'N') => Ok(Self::Next),
      _ => bail!("Invalid MatchingPage value: {}", s),
    }
  }
}

nest! {
  #[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq)]*
  pub struct ProfileSexGender {
    pub birth_sex:
      #[borsh(use_discriminant = true)]
      pub enum ProfileBirthSex {
        Female = 0,
        Male = 1,
        OtherOrUnspecified = 2,
      },
    pub gender:
      #[borsh(use_discriminant = true)]
      pub enum ProfileGender {
        Female = 0,
        Male = 1,
        OtherOrUnspecified = 2,
      },
  }
}

impl TryFrom<&str> for ProfileSexGender {
  type Error = eyre::Report;

  fn try_from(value: &str) -> Result<Self, Self::Error> {
    Ok(match value {
      "FF" => Self {
        birth_sex: ProfileBirthSex::Female,
        gender: ProfileGender::Female,
      },
      "FM" => Self {
        birth_sex: ProfileBirthSex::Female,
        gender: ProfileGender::Male,
      },
      "FO" => Self {
        birth_sex: ProfileBirthSex::Female,
        gender: ProfileGender::OtherOrUnspecified,
      },
      "MF" => Self {
        birth_sex: ProfileBirthSex::Male,
        gender: ProfileGender::Female,
      },
      "MM" => Self {
        birth_sex: ProfileBirthSex::Male,
        gender: ProfileGender::Male,
      },
      "MO" => Self {
        birth_sex: ProfileBirthSex::Male,
        gender: ProfileGender::OtherOrUnspecified,
      },
      "OF" => Self {
        birth_sex: ProfileBirthSex::OtherOrUnspecified,
        gender: ProfileGender::Female,
      },
      "OM" => Self {
        birth_sex: ProfileBirthSex::OtherOrUnspecified,
        gender: ProfileGender::Male,
      },
      "OO" => Self {
        birth_sex: ProfileBirthSex::OtherOrUnspecified,
        gender: ProfileGender::OtherOrUnspecified,
      },
      _ => bail!("invalid ProfileSexGender format"),
    })
  }
}

nest! {
  #[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq)]*
  pub struct QuerySexGender {
    pub birth_sex: pub struct QueryBirthSex {
      pub female: bool,
      pub male: bool,
      pub other_or_unspecified: bool,
    },
    pub gender: pub struct QueryGender {
      pub female: bool,
      pub male: bool,
      pub other_or_unspecified: bool,
    }
  }
}

impl QuerySexGender {
  pub fn matches(&self, profile: &ProfileSexGender) -> bool {
    (match profile.birth_sex {
      ProfileBirthSex::Female => self.birth_sex.female,
      ProfileBirthSex::Male => self.birth_sex.male,
      ProfileBirthSex::OtherOrUnspecified => self.birth_sex.other_or_unspecified,
    }) && (match profile.gender {
      ProfileGender::Female => self.gender.female,
      ProfileGender::Male => self.gender.male,
      ProfileGender::OtherOrUnspecified => self.gender.other_or_unspecified,
    })
  }
}

impl UserMatchingQuery {
  fn matches_ignoring_distance(&self, profile: &UserMatchingProfile) -> bool {
    self.sex_gender.matches(&profile.sex_gender)
      && profile.birth_year >= self.birth_year_min
      && profile.birth_year <= self.birth_year_max
  }

  pub fn reciprocal_match(
    this_query: &Self,
    this_profile: &UserMatchingProfile,
    other_query: &Self,
    other_profile: &UserMatchingProfile,
  ) -> eyre::Result<bool> {
    Ok(
      this_query.matches_ignoring_distance(other_profile)
        && other_query.matches_ignoring_distance(this_profile)
        && if let (Some(this_geo), Some(other_geo)) =
          (this_profile.geolocalisation, other_profile.geolocalisation)
        {
          let distance = h3o::LatLng::new(this_geo.0, this_geo.1)?
            .distance_m(h3o::LatLng::new(other_geo.0, other_geo.1)?);
          distance <= this_query.search_distance && distance <= other_query.search_distance
        } else {
          tracing::error!("recripocal matching without both geolocalisations");
          false
        },
    )
  }
}

impl TryFrom<&str> for QuerySexGender {
  type Error = eyre::Report;

  fn try_from(value: &str) -> Result<Self, Self::Error> {
    let mut parts = value.split(',');

    // Parse birth_sex preferences
    let birth_sex = parts.next().map(|str| QueryBirthSex {
      female: str.contains('F'),
      male: str.contains('M'),
      other_or_unspecified: str.contains('O'),
    });

    // Parse gender preferences
    let gender = parts.next().map(|str| QueryGender {
      female: str.contains('F'),
      male: str.contains('M'),
      other_or_unspecified: str.contains('O'),
    });

    // Make sure there are no extra parts
    if let (Some(birth_sex), Some(gender), None) = (birth_sex, gender, parts.next()) {
      Ok(Self { birth_sex, gender })
    } else {
      bail!("invalid QuerySexGender format");
    }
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
  type Ret = UserMatchingProfile;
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
  type Ret = UserMatchingQuery;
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

#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub enum MatchingPageResult {
  Ok { user_ids: Vec<Vec<u8>> },
  EndOfPages,
}
impl RpcTrait for GetUserMatchingPage {
  type Ret = MatchingPageResult;
  fn into_enum(self) -> RpcEnum {
    RpcEnum::GetUserMatchingPage(self)
  }
}
