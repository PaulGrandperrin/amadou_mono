use crate::{
  api_client::ApiClient,
  api_error::{ApiResult, ResultExt},
  core::user_secret_data::UserSecretData,
  opaque::OpaqueConf,
};
use amadou_common_lib::{
  constants::APP_ID,
  newtypes::bytes_of::{BytesOf, Packable},
  rpc::{
    GetUserEmail, GetUserMatchingBatch, GetUserMatchingProfile, GetUserMatchingQuery,
    GetUserSecretData, Greet, LoginFinish, LoginFinishRet, LoginStart, LoginStartRet,
    NewCredentials, NewCredentialsAction, NewCredentialsRet, SessionTokenSealed, SetCredentials,
    SetCredentialsRet, SetUserGeolocalisation, SetUserMatchingProfile, SetUserMatchingQuery,
    SetUserSecretData, UserMatchingProfile, UserMatchingQuery, UserSecretDataSealed,
  },
};
use borsh::{BorshDeserialize, BorshSerialize};
use color_eyre::eyre::eyre;
use opaque_ke::{
  rand::rngs::OsRng, ClientLogin, ClientLoginFinishParameters, ClientLoginFinishResult,
  ClientLoginStartResult, ClientRegistration, ClientRegistrationFinishParameters,
  ClientRegistrationFinishResult, ClientRegistrationStartResult, CredentialResponse, Identifiers,
  RegistrationResponse,
};
use rand::Rng;

use super::ClientMasterkey;

#[derive(Clone, Debug)]
pub struct Client {
  api_client: ApiClient,
}

#[derive(Debug)]
pub struct AuthedClient {
  api_client: ApiClient,
  session_token: BytesOf<SessionTokenSealed>,
  masterkey: BytesOf<ClientMasterkey>,
  pub user_secret_data: UserSecretData,
}

#[derive(BorshSerialize, BorshDeserialize)]
struct AuthedClientState {
  // TODO wrap in a version enum
  session_token: BytesOf<SessionTokenSealed>,
  masterkey: BytesOf<ClientMasterkey>,
  user_secret_data: UserSecretData,
}

pub enum AuthedClientStatePacked {}

impl Packable for AuthedClientState {
  type PackedNewtype = AuthedClientStatePacked;
}

fn argon2_params() -> argon2::Argon2<'static> {
  // https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html#argon2id
  let argon2_params = argon2::Params::new(19456, 2, 1, None).unwrap();
  let argon2_params = argon2::Argon2::new(
    argon2::Algorithm::Argon2id,
    argon2::Version::V0x13,
    argon2_params,
  );
  argon2_params
}

/// used by Client::signup and AuthedClient::update_credentials
async fn set_credentials(
  api_client: &ApiClient,
  action: NewCredentialsAction,
  email: &str,
  password: &str,
  masterkey: BytesOf<ClientMasterkey>,
) -> ApiResult<BytesOf<SessionTokenSealed>> {
  let mut rng = OsRng;

  // construct registration request
  let ClientRegistrationStartResult { state, message } =
    ClientRegistration::<OpaqueConf>::start(&mut rng, password.as_bytes())?; // TODO can fail with negligible probability because of the blinding step (5.2.1) => ask for another password

  // send registration request
  let NewCredentialsRet {
    secret_server_state,
    opq_msg,
  } = api_client
    .call(NewCredentials {
      opq_msg: message.serialize().to_vec().into(),
      action,
      email: email.to_owned(),
    })
    .await?;

  // construct registration
  let opq_msg = RegistrationResponse::deserialize(&opq_msg)?;
  let ClientRegistrationFinishResult {
    message: opq_msg,
    export_key,
    server_s_pk: _,
  } = state
    .finish(
      &mut rng,
      password.as_bytes(),
      opq_msg,
      ClientRegistrationFinishParameters::new(
        Identifiers {
          client: Some(email.as_bytes()),
          server: Some(APP_ID.as_bytes()),
        },
        Some(&argon2_params()),
      ),
    )
    .map_err(|e| eyre!(e))
    .with_msg("TODO #1")?;

  let export_key = &export_key[0..32].try_into()?;
  let opq_msg = opq_msg.serialize().to_vec().into();

  let client_masterkey = masterkey.seal(export_key, None)?;

  // send registration
  let SetCredentialsRet { session_token } = api_client
    .call(SetCredentials {
      secret_server_state,
      opq_msg,
      client_masterkey,
    })
    .await?;

  // NOTE dont use export_key before here

  Ok(session_token)
}

impl Client {
  pub fn new(host: &str, port: u16, ssl: bool, lang: String) -> Self {
    Self {
      api_client: ApiClient::new(host, port, ssl, lang),
    }
  }

  pub async fn signup(
    &self,
    email: &str,
    password: &str,
    matching_profile: UserMatchingProfile,
  ) -> ApiResult<AuthedClient> {
    // gen master key
    let masterkey = rand::thread_rng().gen::<[u8; 32]>().to_vec().into();
    let user_secret_data = UserSecretData::default();
    let user_secret_data_sealed: BytesOf<UserSecretDataSealed> =
      user_secret_data.pack()?.seal(&masterkey, None)?;

    let action = NewCredentialsAction::Create((user_secret_data_sealed, matching_profile));

    let session_token =
      set_credentials(&self.api_client, action, email, password, masterkey.clone()).await?;
    tracing::info!("Signup successful");

    Ok(AuthedClient {
      api_client: self.api_client.clone(),
      session_token,
      masterkey,
      user_secret_data,
    })
  }

  pub async fn login(&self, email: &str, password: &str) -> ApiResult<AuthedClient> {
    let mut rng = OsRng;

    let ClientLoginStartResult {
      message: opq_msg,
      state: opq_state,
    } = ClientLogin::<OpaqueConf>::start(&mut rng, password.as_bytes())?; // NOTE can fail with negligible probability but then must have failed at registration too (6.3.2.1)

    let opq_msg = opq_msg.serialize().to_vec().into();

    let LoginStartRet {
      secret_server_state,
      opq_msg,
    } = self
      .api_client
      .call(LoginStart {
        email: email.to_owned(),
        opq_msg,
      })
      .await?;

    let opq_msg = CredentialResponse::deserialize(&opq_msg)?;

    let ClientLoginFinishResult {
      message: opq_msg,
      session_key: _,
      export_key,
      server_s_pk: _,
    } = opq_state.finish(
      password.as_bytes(),
      opq_msg,
      ClientLoginFinishParameters::new(
        None,
        Identifiers {
          client: Some(email.as_bytes()),
          server: Some(APP_ID.as_bytes()),
        },
        Some(&argon2_params()),
      ),
    )?;

    let opq_msg = opq_msg.serialize().to_vec().into();

    let LoginFinishRet {
      session_token,
      client_masterkey,
      user_secret_data,
    } = self
      .api_client
      .call(LoginFinish {
        secret_server_state,
        opq_msg,
      })
      .await?;

    // NOTE dont use export_key before this point

    let exportkey = export_key[0..32].to_vec().into();
    let masterkey = client_masterkey.unseal(&exportkey)?;
    let user_secret_data = user_secret_data.unseal(&masterkey)?.unpack()?;

    tracing::info!(?session_token, "Login successful");

    Ok(AuthedClient {
      api_client: self.api_client.clone(),
      session_token,
      masterkey,
      user_secret_data,
    })
  }
}

impl AuthedClient {
  pub fn from_packed_state(
    client: Client,
    packed_state: BytesOf<AuthedClientStatePacked>,
  ) -> ApiResult<Self> {
    let AuthedClientState {
      session_token,
      masterkey,
      user_secret_data,
    } = packed_state.unpack().unwrap(); // TODO handle
    Ok(Self {
      api_client: client.api_client,
      session_token,
      masterkey,
      user_secret_data,
    })
  }

  pub fn logout(&self) -> Client {
    Client {
      api_client: self.api_client.clone(),
    }
  }

  pub fn get_packed_state(&self) -> ApiResult<BytesOf<AuthedClientStatePacked>> {
    Ok(
      AuthedClientState {
        session_token: self.session_token.clone(),
        masterkey: self.masterkey.clone(),
        user_secret_data: self.user_secret_data.clone(),
      }
      .pack()
      .unwrap(), // TODO handle
    )
  }

  pub async fn greet(&self, name: &str) -> ApiResult<String> {
    self
      .api_client
      .call(Greet {
        name: name.to_string(),
        session_token: self.session_token.clone(),
      })
      .await
      .map(|r| r.message)
  }
  pub async fn update_credentials(&mut self, email: &str, password: &str) -> ApiResult<()> {
    self.session_token = set_credentials(
      &self.api_client,
      NewCredentialsAction::Update(self.session_token.clone()),
      email,
      password,
      self.masterkey.clone(),
    )
    .await?;

    tracing::info!("Credentials updated successfully");

    Ok(())
  }

  pub async fn get_email(&self) -> ApiResult<String> {
    let email = self
      .api_client
      .call(GetUserEmail {
        session_token: self.session_token.clone(),
      })
      .await?;
    Ok(email)
  }

  pub async fn get_secret_data(&mut self) -> ApiResult<()> {
    let secret_data = self
      .api_client
      .call(GetUserSecretData {
        session_token: self.session_token.clone(),
      })
      .await?;

    self.user_secret_data = secret_data.unseal(&self.masterkey)?.unpack()?;
    Ok(())
  }

  pub async fn set_secret_data(&self) -> ApiResult<()> {
    self
      .api_client
      .call(SetUserSecretData {
        session_token: self.session_token.clone(),
        user_secret_data: self.user_secret_data.pack()?.seal(&self.masterkey, None)?,
      })
      .await?;

    Ok(())
  }

  pub async fn get_matching_profile(&mut self) -> ApiResult<UserMatchingProfile> {
    self
      .api_client
      .call(GetUserMatchingProfile {
        session_token: self.session_token.clone(),
      })
      .await
  }

  pub async fn set_matching_profile(&self, matching_profile: UserMatchingProfile) -> ApiResult<()> {
    self
      .api_client
      .call(SetUserMatchingProfile {
        session_token: self.session_token.clone(),
        matching_profile,
      })
      .await?;

    Ok(())
  }

  pub async fn get_matching_query(&mut self) -> ApiResult<UserMatchingQuery> {
    self
      .api_client
      .call(GetUserMatchingQuery {
        session_token: self.session_token.clone(),
      })
      .await
  }

  pub async fn set_user_matching_query(&self, matching_query: UserMatchingQuery) -> ApiResult<()> {
    self
      .api_client
      .call(SetUserMatchingQuery {
        session_token: self.session_token.clone(),
        matching_query,
      })
      .await?;

    Ok(())
  }

  pub async fn set_geolocalisation(&self, geolocalisation: Option<(f64, f64)>) -> ApiResult<()> {
    self
      .api_client
      .call(SetUserGeolocalisation {
        session_token: self.session_token.clone(),
        geolocalisation,
      })
      .await?;

    Ok(())
  }

  pub async fn get_matching_match(&self, new_batch: bool) -> ApiResult<Vec<Vec<u8>>> {
    Ok(
      self
        .api_client
        .call(GetUserMatchingBatch {
          session_token: self.session_token.clone(),
          new_batch,
        })
        .await?
        .user_ids,
    )
  }
}
