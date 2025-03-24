use crate::{
  api_client::ApiClient,
  api_error::{ApiResult, ResultExt},
  opaque::OpaqueConf,
};
use amadou_api::{
  newtypes::Bytes,
  opaque::OPAQUE_SERVER_IDENTIFIER,
  rpc::{
    GetEmail, GetEmailRet, Greet, LoginFinish, LoginFinishRet, LoginStart, LoginStartRet,
    NewCredentials, NewCredentialsAction, NewCredentialsRet, SetCredentials, SetCredentialsRet,
  },
  session_token::{self, SealedSessionToken, SessionToken},
};
use color_eyre::eyre::eyre;
use opaque_ke::{
  rand::rngs::OsRng, ClientLogin, ClientLoginFinishParameters, ClientLoginFinishResult,
  ClientLoginStartResult, ClientRegistration, ClientRegistrationFinishParameters,
  ClientRegistrationFinishResult, ClientRegistrationStartResult, CredentialResponse, Identifiers,
  RegistrationResponse,
};

pub struct Client {
  api_client: ApiClient,
}

impl Client {
  pub fn new(host: &str, port: u16, ssl: bool, lang: String) -> Self {
    Self {
      api_client: ApiClient::new(host, port, ssl, lang),
    }
  }

  pub async fn greet(
    &self,
    session_token: Bytes<SealedSessionToken>,
    name: &str,
  ) -> ApiResult<String> {
    self
      .api_client
      .call(Greet {
        name: name.to_string(),
        session_token,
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
  ) -> ApiResult<Bytes<SealedSessionToken>> {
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
            server: Some(OPAQUE_SERVER_IDENTIFIER),
          },
          Some(&Self::argon2_params()),
        ),
      )
      .map_err(|e| eyre!(e))
      .with_msg("TODO #1")?;

    let export_key = export_key[0..32].to_vec();
    let opq_msg = opq_msg.serialize().to_vec().into();

    // send registration
    let SetCredentialsRet { session_token } = self
      .api_client
      .call(SetCredentials {
        secret_server_state,
        opq_msg,
      })
      .await?;

    // NOTE dont use export_key before here

    Ok(session_token)
  }

  pub async fn signup(&self, email: &str, password: &str) -> ApiResult<Bytes<SealedSessionToken>> {
    let res = self
      .set_credentials(NewCredentialsAction::Create, email, password)
      .await?;
    tracing::info!("Signup successful");
    Ok(res)
  }

  pub async fn update_credentials(
    &self,
    session_token: Bytes<SealedSessionToken>,
    email: &str,
    password: &str,
  ) -> ApiResult<Bytes<SealedSessionToken>> {
    let res = self
      .set_credentials(NewCredentialsAction::Update(session_token), email, password)
      .await?;
    tracing::info!("Credentials updated successfully");
    Ok(res)
  }

  pub async fn login(&self, email: &str, password: &str) -> ApiResult<Bytes<SealedSessionToken>> {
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
      session_key,
      export_key,
      server_s_pk: _,
    } = opq_state.finish(
      password.as_bytes(),
      opq_msg,
      ClientLoginFinishParameters::new(
        None,
        Identifiers {
          client: Some(email.as_bytes()),
          server: Some(OPAQUE_SERVER_IDENTIFIER),
        },
        Some(&Self::argon2_params()),
      ),
    )?;

    let opq_msg = opq_msg.serialize().to_vec().into();

    let LoginFinishRet { session_token } = self
      .api_client
      .call(LoginFinish {
        secret_server_state,
        opq_msg,
      })
      .await?;

    // NOTE dont use export_key before here

    tracing::info!(?session_token, "Login successful");

    Ok(session_token)
  }

  pub async fn get_email(&self, session_token: Bytes<SealedSessionToken>) -> ApiResult<String> {
    let GetEmailRet { email } = self.api_client.call(GetEmail { session_token }).await?;
    Ok(email)
  }
}
