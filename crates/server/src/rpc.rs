use amadou_common_lib::{
  api::{
    markers::{
      ServerLoginStateSealed, ServerRegistrationStateSealed, UserId, UserSecretDataSealed,
    },
    matching_profile::MatchingProfile,
    rpc::{
      GetUserEmail, GetUserMatchingPage, GetUserMatchingProfile, GetUserMatchingQuery,
      GetUserSecretData, Greet, GreetRet, LoginFinish, LoginStart, NewCredentials,
      NewCredentialsAction, RpcTrait, SetCredentials, SetUserMatchingProfile, SetUserMatchingQuery,
      SetUserSecretData,
    },
  },
  constants::APP_ID,
  crypto::sealed::Sealable,
  newtypes::bytes_of::{BytesOf, Packable},
  opaque::OpaqueConf,
};
use borsh::{BorshDeserialize, BorshSerialize};
use color_eyre::eyre::OptionExt;
use opaque_ke::{
  CredentialFinalization, CredentialRequest, Identifiers, RegistrationRequest, RegistrationUpload,
  ServerLogin, ServerLoginFinishResult, ServerLoginParameters, ServerLoginStartResult,
  ServerRegistration,
};
use rand::{rand_core::UnwrapErr, rngs::SysRng, TryRng};

use crate::{
  core::{Core, RpcImpl},
  error::ServerResult,
  persistence::{app_txn::CreateUserRet, traits::DbTrait},
  server_bail,
  session_token::SessionToken,
};

// TODO if OsRand performance becomes an issue, we can use a seeded RNG per thread, like ThreadRng. Unfortunately, ThreadRng is based on Chacha12 which might not be secure enough. Maybe build a custom one.

#[derive(BorshSerialize, BorshDeserialize, Debug)]
struct ServerRegistrationState {
  // TODO wrap in version enum
  // TODO add a timestamp to limit the lifetime
  user_id: BytesOf<UserId>,
  email: String,
  create_user: Option<(BytesOf<UserSecretDataSealed>, MatchingProfile)>,
}

pub enum ServerRegistrationStatePacked {}
impl Packable for ServerRegistrationState {
  type PackedNewtype = ServerRegistrationStatePacked;
}

pub enum ServerRegistrationStateKey {}
impl Sealable for ServerRegistrationStatePacked {
  type SealedNewtype = ServerRegistrationStateSealed;
  type KeyNewtype = ServerRegistrationStateKey;
}

impl RpcImpl for Greet {
  async fn call<Db: DbTrait>(self, core: &Core<Db>) -> ServerResult<<Self as RpcTrait>::Ret> {
    let Self {
      session_token,
      name,
    } = self;

    let _session_token: SessionToken =
      SessionToken::from_sealed(session_token.to_owned(), &core.secret_key_session_token)?;

    let txn = core.db.create_app_txn().await?;
    let counter = txn.get_counter(&name).await?.unwrap_or_default();
    txn.set_counter(&name, counter + 1);
    txn.commit().await?;
    Ok(GreetRet {
      message: format!("Hello, {}, for the {} times!", name, counter),
    })
  }
}

impl RpcImpl for NewCredentials {
  async fn call<Db: DbTrait>(self, core: &Core<Db>) -> ServerResult<<Self as RpcTrait>::Ret> {
    let Self {
      opq_msg,
      email,
      action,
    } = self;

    let opq_msg = RegistrationRequest::deserialize(&opq_msg)?;

    let (reg_start, user_id, create_user) = loop {
      let (user_id, create_user) = match action {
        NewCredentialsAction::Update(ref session_token) => {
          // if the action is to set a new password, we need to check that the session token is valid
          let session_token: SessionToken =
            SessionToken::from_sealed(session_token.to_owned(), &core.secret_key_session_token)?;

          let user_id = session_token.user_id;
          (user_id, None)
        }
        NewCredentialsAction::Create(ref create_user) => {
          // TODO we should first check that the user has access to the email address
          // in order to prevent leaking if an email is registered or not

          // gen random user_id
          let mut user_id_bytes = [0u8; 16]; // 128bits
          SysRng.try_fill_bytes(&mut user_id_bytes)?;
          let user_id: BytesOf<UserId> = user_id_bytes.into();
          (user_id, Some(create_user.to_owned()))
        }
      };

      match ServerRegistration::<OpaqueConf>::start(
        &core.opaque_setup,
        opq_msg.clone(),
        user_id.as_ref(), // as per spec should be identifier used by server to store the credentials
      ) // can fail with negligible probability (5.2.2) => choose a new credential_identifier and retry
      {
        Ok(reg_start) => break (reg_start, user_id, create_user),
        Err(e) => {
          tracing::error!(?e, "failed to start registration");
        }
      }
    };

    let secret_server_state = ServerRegistrationState {
      user_id,
      email,
      create_user,
    }
    .pack()?
    .seal(&core.secret_key_registration_state, None)?;

    let opq_msg = reg_start.message.serialize().to_vec().into();

    Ok(Self::Ret {
      secret_server_state,
      opq_msg,
    })
  }
}

impl RpcImpl for SetCredentials {
  async fn call<Db: DbTrait>(self, core: &Core<Db>) -> ServerResult<<Self as RpcTrait>::Ret> {
    let Self {
      secret_server_state,
      opq_msg,
      client_masterkey,
    } = self;

    let opq_msg = RegistrationUpload::deserialize(&opq_msg)?;

    let ServerRegistrationState {
      user_id,
      email,
      create_user,
    } = secret_server_state
      .unseal(&core.secret_key_registration_state)?
      .unpack()?;

    let reg_finish = ServerRegistration::<OpaqueConf>::finish(opq_msg);
    let opaque_registration = reg_finish.serialize().to_vec();

    let txn = core.db.create_app_txn().await?;
    if let Some((user_secret_data, matching_profile)) = create_user {
      match txn
        .create_user(&user_id, &email, &user_secret_data, &matching_profile)
        .await?
      {
        CreateUserRet::Created => {
          tracing::info!(?user_id, ?email, "user created");
        }
        CreateUserRet::EMailAlreadyRegistered => {
          server_bail!("email already registered");
        }
        CreateUserRet::UserIDAlreaderRegistered => {
          server_bail!("WTF user_id already registered"); // TODO make this error stand out as it would be a logic error
        }
      }
    } else {
      txn.update_user_email(&user_id, &email).await?;
    }
    txn.set_user_opaque_registration(&user_id, &opaque_registration);
    txn.set_user_masterkey(&user_id, &client_masterkey);
    txn.commit().await?;

    tracing::info!(?user_id, ?email);

    let session_token = SessionToken::new(user_id)?.to_sealed(&core.secret_key_session_token)?;

    Ok(Self::Ret { session_token })
  }
}

enum OpaqueLoginState {}

#[derive(BorshSerialize, BorshDeserialize, Debug)]
struct ServerLoginState {
  // TODO wrap in version enum
  opq_state: BytesOf<OpaqueLoginState>,
  user_id: BytesOf<UserId>,
  email: String,
  // secret_masterkey: SecretBox<Masterkey>,
  // version_masterkey: u32,
  // TODO add timestamp to limit the lifetime
}

pub enum ServerLoginStatePacked {}
impl Packable for ServerLoginState {
  type PackedNewtype = ServerLoginStatePacked;
}

pub enum ServerLoginStateKey {}
impl Sealable for ServerLoginStatePacked {
  type SealedNewtype = ServerLoginStateSealed;
  type KeyNewtype = ServerLoginStateKey;
}

impl RpcImpl for LoginStart {
  async fn call<Db: DbTrait>(self, core: &Core<Db>) -> ServerResult<<Self as RpcTrait>::Ret> {
    let Self { opq_msg, email } = self;

    let opq_msg = CredentialRequest::deserialize(&opq_msg)?;

    let txn = core.db.create_app_txn().await?;
    let user_id = txn.get_user_id(&email).await?.unwrap_or({
      // not using `unwrap_or_else` to mitigate timing attack
      // create a fake, but deterministic, user_id if the user is not registered

      #[expect(
        clippy::unwrap_used,
        reason = "TODO: store secret_key_opaque_fake_user_id_generation as [u8; 32] instead of Vec<u8>"
      )]
      let key = core
        .secret_key_opaque_fake_user_id_generation
        .as_slice()
        .try_into()
        .unwrap();
      blake3::keyed_hash(key, email.as_bytes()).as_bytes()[..16]
        .to_vec()
        .into() // generate a cryptographic hash of the email keyed with the server secret key

      // let mut h = blake3::Hasher::new_keyed(key);
      // h.update(email.as_bytes());
      // let mut r = h.finalize_xof();
      // let mut b = [0u8; 16];
      // r.fill(&mut b);
      // b.to_vec()
    });

    // with a fake or real user_id, we look for its registration in the db to mitigate timing attacks
    // see section 6.3.2.2
    let optional_opaque_registration = txn
      .get_user_opaque_registration(&user_id)
      .await?
      .map(|v| ServerRegistration::<OpaqueConf>::deserialize(&v))
      .transpose()?;

    let mut rng = UnwrapErr(SysRng);
    let ServerLoginStartResult { message, state } = ServerLogin::<OpaqueConf>::start(
      &mut rng,
      &core.opaque_setup,
      optional_opaque_registration, // NOTE it is important to pass None if the user is not registered to avoid leaking registration status
      opq_msg,
      user_id.as_ref(),
      ServerLoginParameters {
        context: None,
        identifiers: Identifiers {
          client: Some(email.as_bytes()),
          server: Some(APP_ID.as_bytes()),
        },
      },
    )?;

    let opq_msg = message.serialize().to_vec().into();
    let opq_state = state.serialize().to_vec().into();

    let secret_server_state = ServerLoginState {
      opq_state,
      user_id,
      email,
    }
    .pack()?
    .seal(&core.secret_key_login_state, None)?;

    Ok(Self::Ret {
      secret_server_state,
      opq_msg,
    })
  }
}

impl RpcImpl for LoginFinish {
  async fn call<Db: DbTrait>(self, core: &Core<Db>) -> ServerResult<<Self as RpcTrait>::Ret> {
    let Self {
      secret_server_state,
      opq_msg,
    } = self;

    let opq_msg = CredentialFinalization::deserialize(&opq_msg)?;
    let ServerLoginState {
      opq_state,
      user_id,
      email,
    } = secret_server_state
      .unseal(&core.secret_key_login_state)?
      .unpack()?;

    let opq_state = ServerLogin::<OpaqueConf>::deserialize(&opq_state)?;

    let ServerLoginFinishResult {
      session_key: _session_key,
    } = opq_state.finish(
      opq_msg,
      ServerLoginParameters {
        context: None,
        identifiers: Identifiers {
          client: Some(email.as_bytes()),
          server: Some(APP_ID.as_bytes()),
        },
      },
    )?;

    let session_token =
      SessionToken::new(user_id.clone())?.to_sealed(&core.secret_key_session_token)?;

    let txn = core.db.create_app_txn().await?;
    let client_masterkey = txn
      .get_user_masterkey(&user_id)
      .await?
      .ok_or_eyre("user masterkey not found")?;

    let user_secret_data = txn
      .get_user_secret_data(&user_id)
      .await?
      .ok_or_eyre("user secret data not found")?;

    Ok(Self::Ret {
      session_token,
      client_masterkey,
      user_secret_data,
    })
  }
}

impl RpcImpl for GetUserEmail {
  async fn call<Db: DbTrait>(self, core: &Core<Db>) -> ServerResult<<Self as RpcTrait>::Ret> {
    let Self { session_token } = self;

    let session_token: SessionToken =
      SessionToken::from_sealed(session_token.to_owned(), &core.secret_key_session_token)?;

    let txn = core.db.create_app_txn().await?;
    let email = txn.get_user_email(&session_token.user_id).await?;

    Ok(email)
  }
}

impl RpcImpl for GetUserSecretData {
  async fn call<Db: DbTrait>(self, core: &Core<Db>) -> ServerResult<<Self as RpcTrait>::Ret> {
    let Self { session_token } = self;

    let session_token: SessionToken =
      SessionToken::from_sealed(session_token.to_owned(), &core.secret_key_session_token)?;

    let txn = core.db.create_app_txn().await?;
    let user_secret_data = txn
      .get_user_secret_data(&session_token.user_id)
      .await?
      .ok_or_eyre("user secret data not found")?;

    Ok(user_secret_data)
  }
}

impl RpcImpl for SetUserSecretData {
  async fn call<Db: DbTrait>(self, core: &Core<Db>) -> ServerResult<<Self as RpcTrait>::Ret> {
    let Self {
      session_token,
      user_secret_data,
    } = self;

    let session_token: SessionToken =
      SessionToken::from_sealed(session_token.to_owned(), &core.secret_key_session_token)?;

    let txn = core.db.create_app_txn().await?;
    txn.set_user_secret_data(&session_token.user_id, &user_secret_data);
    txn.commit().await?;

    Ok(())
  }
}

impl RpcImpl for SetUserMatchingProfile {
  async fn call<Db: DbTrait>(self, core: &Core<Db>) -> ServerResult<<Self as RpcTrait>::Ret> {
    let Self {
      session_token,
      matching_profile,
    } = self;

    let session_token: SessionToken =
      SessionToken::from_sealed(session_token.to_owned(), &core.secret_key_session_token)?;

    let txn = core.db.create_app_txn().await?;
    txn
      .set_user_matching_profile(&session_token.user_id, &matching_profile)
      .await?;
    txn.commit().await?;

    Ok(())
  }
}

impl RpcImpl for GetUserMatchingProfile {
  async fn call<Db: DbTrait>(self, core: &Core<Db>) -> ServerResult<<Self as RpcTrait>::Ret> {
    let Self { session_token } = self;

    let session_token: SessionToken =
      SessionToken::from_sealed(session_token.to_owned(), &core.secret_key_session_token)?;

    let txn = core.db.create_app_txn().await?;
    let profile = txn
      .get_user_matching_profile(&session_token.user_id)
      .await?
      .ok_or_eyre("user matching profile not found")?;

    Ok(profile)
  }
}

impl RpcImpl for SetUserMatchingQuery {
  async fn call<Db: DbTrait>(self, core: &Core<Db>) -> ServerResult<<Self as RpcTrait>::Ret> {
    let Self {
      session_token,
      matching_query,
    } = self;

    let session_token: SessionToken =
      SessionToken::from_sealed(session_token.to_owned(), &core.secret_key_session_token)?;

    let txn = core.db.create_app_txn().await?;
    txn
      .set_user_matching_query(&session_token.user_id, &matching_query)
      .await?;
    txn.commit().await?;

    Ok(())
  }
}

impl RpcImpl for GetUserMatchingQuery {
  async fn call<Db: DbTrait>(self, core: &Core<Db>) -> ServerResult<<Self as RpcTrait>::Ret> {
    let Self { session_token } = self;

    let session_token: SessionToken =
      SessionToken::from_sealed(session_token.to_owned(), &core.secret_key_session_token)?;

    let txn = core.db.create_app_txn().await?;
    let matching_query = txn
      .get_user_matching_query(&session_token.user_id)
      .await?
      .ok_or_eyre("user matching query not found")?;

    Ok(matching_query)
  }
}

impl RpcImpl for GetUserMatchingPage {
  async fn call<Db: DbTrait>(self, core: &Core<Db>) -> ServerResult<<Self as RpcTrait>::Ret> {
    let Self {
      session_token,
      page,
    } = self;

    let session_token: SessionToken =
      SessionToken::from_sealed(session_token.to_owned(), &core.secret_key_session_token)?;

    let txn = core.db.create_app_txn().await?;

    let matching_profile = txn
      .get_user_matching_profile(&session_token.user_id)
      .await?
      .ok_or_eyre("user matching profile not found")?;

    let matching_query = txn
      .get_user_matching_query(&session_token.user_id)
      .await?
      .ok_or_eyre("user matching query not found")?;

    let page_res = txn
      .get_idx_matching_page(
        &session_token.user_id,
        matching_profile,
        matching_query,
        page,
      )
      .await?;

    txn.commit().await?;

    Ok(page_res)
  }
}
