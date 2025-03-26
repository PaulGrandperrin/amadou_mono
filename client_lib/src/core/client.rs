use crate::{
  api_client::ApiClient,
  api_error::{ApiResult, ResultExt},
  core::user_secret_data::UserSecretData,
  opaque::OpaqueConf,
};
use amadou_api::{
  constants::APP_ID,
  newtypes::bytes_of::{BytesOf, Packable},
  rpc::{
    GetEmail, GetEmailRet, GetUserSecretData, Greet, LoginFinish, LoginFinishRet, LoginStart,
    LoginStartRet, NewCredentials, NewCredentialsAction, NewCredentialsRet, SessionTokenSealed,
    SetCredentials, SetCredentialsRet, SetUserSecretData, UserSecretDataSealed,
  },
};
use color_eyre::eyre::eyre;
use opaque_ke::{
  rand::rngs::OsRng, ClientLogin, ClientLoginFinishParameters, ClientLoginFinishResult,
  ClientLoginStartResult, ClientRegistration, ClientRegistrationFinishParameters,
  ClientRegistrationFinishResult, ClientRegistrationStartResult, CredentialResponse, Identifiers,
  RegistrationResponse,
};
use rand::Rng;

use super::ClientMasterkey;

pub struct Client {
  api_client: ApiClient,
}

#[derive(Clone, Debug)]
pub struct ClientLoggedInState {
  pub session_token: BytesOf<SessionTokenSealed>,
  pub masterkey: BytesOf<ClientMasterkey>,
  pub user_secret_data: UserSecretData,
}

impl Client {
  pub fn new(host: &str, port: u16, ssl: bool, lang: String) -> Self {
    Self {
      api_client: ApiClient::new(host, port, ssl, lang),
    }
  }

  pub async fn greet(&self, logged_state: ClientLoggedInState, name: &str) -> ApiResult<String> {
    self
      .api_client
      .call(Greet {
        name: name.to_string(),
        session_token: logged_state.session_token,
      })
      .await
      .map(|r| r.message)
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

  async fn set_credentials(
    &self,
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
    } = self
      .api_client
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
          Some(&Self::argon2_params()),
        ),
      )
      .map_err(|e| eyre!(e))
      .with_msg("TODO #1")?;

    let export_key = &export_key[0..32].try_into()?;
    let opq_msg = opq_msg.serialize().to_vec().into();

    let client_masterkey = masterkey.seal(export_key, None)?;

    // send registration
    let SetCredentialsRet { session_token } = self
      .api_client
      .call(SetCredentials {
        secret_server_state,
        opq_msg,
        client_masterkey,
      })
      .await?;

    // NOTE dont use export_key before here

    Ok(session_token)
  }

  pub async fn signup(&self, email: &str, password: &str) -> ApiResult<ClientLoggedInState> {
    // gen master key
    let masterkey = rand::thread_rng().gen::<[u8; 32]>().to_vec().into();
    let user_secret_data = UserSecretData::default();
    let user_secret_data_sealed: BytesOf<UserSecretDataSealed> =
      user_secret_data.clone().pack()?.seal(&masterkey, None)?;

    let action = NewCredentialsAction::Create(user_secret_data_sealed);

    let session_token = self
      .set_credentials(action, email, password, masterkey.clone())
      .await?;
    tracing::info!("Signup successful");
    Ok(ClientLoggedInState {
      session_token,
      masterkey,
      user_secret_data,
    })
  }

  pub async fn update_credentials(
    &self,
    mut logged_state: ClientLoggedInState,
    email: &str,
    password: &str,
  ) -> ApiResult<ClientLoggedInState> {
    let session_token = self
      .set_credentials(
        NewCredentialsAction::Update(logged_state.session_token.clone()),
        email,
        password,
        logged_state.masterkey.clone(),
      )
      .await?;

    tracing::info!("Credentials updated successfully");

    logged_state.session_token = session_token;

    Ok(logged_state)
  }

  pub async fn login(&self, email: &str, password: &str) -> ApiResult<ClientLoggedInState> {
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
        Some(&Self::argon2_params()),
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
    let data = user_secret_data.unseal(&masterkey)?.unpack()?;

    tracing::info!(?session_token, "Login successful");

    Ok(ClientLoggedInState {
      session_token,
      masterkey,
      user_secret_data: data,
    })
  }

  pub async fn get_email(&self, logged_state: ClientLoggedInState) -> ApiResult<String> {
    let GetEmailRet { email } = self
      .api_client
      .call(GetEmail {
        session_token: logged_state.session_token,
      })
      .await?;
    Ok(email)
  }

  pub async fn get_secret_data(
    &self,
    logged_state: ClientLoggedInState,
  ) -> ApiResult<UserSecretData> {
    let secret_data = self
      .api_client
      .call(GetUserSecretData {
        session_token: logged_state.session_token,
      })
      .await?;

    let secret_data = secret_data.unseal(&logged_state.masterkey)?.unpack()?;
    Ok(secret_data)
  }

  pub async fn set_secret_data(&self, logged_state: ClientLoggedInState) -> ApiResult<()> {
    self
      .api_client
      .call(SetUserSecretData {
        session_token: logged_state.session_token,
        user_secret_data: logged_state
          .user_secret_data
          .pack()?
          .seal(&logged_state.masterkey, None)?,
      })
      .await?;

    Ok(())
  }
}
