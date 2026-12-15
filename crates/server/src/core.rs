use amadou_common_lib::{
  api::{
    error_response::{ErrorAction, Response, RpcError},
    rpc::{Request, RpcEnum, RpcTrait},
  },
  constants::APP_ID,
  newtypes::bytes_of::BytesOf,
  opaque::OpaqueConf,
};
use color_eyre::eyre::{self, eyre, Context};
use opaque_ke::ServerSetup;
use tracing::{field, Instrument};

use crate::{
  error::{ServerError, ServerResult},
  persistence::traits::DbTrait,
  rpc::{ServerLoginStateKey, ServerRegistrationStateKey},
  session_token::SessionTokenKey,
};

pub trait RpcImpl: RpcTrait {
  fn call<Db: DbTrait>(
    self,
    core: &Core<Db>,
  ) -> impl std::future::Future<Output = ServerResult<Self::Ret>>;
}

pub struct Core<Db: DbTrait> {
  pub db: Db,
  pub opaque_setup: ServerSetup<OpaqueConf>,
  pub secret_key_opaque_fake_user_id_generation: [u8; 32],
  pub secret_key_session_token: BytesOf<SessionTokenKey>,
  pub secret_key_registration_state: BytesOf<ServerRegistrationStateKey>,
  pub secret_key_login_state: BytesOf<ServerLoginStateKey>,
}

impl<Db: DbTrait> Core<Db> {
  pub async fn new(db: Db) -> eyre::Result<Self> {
    let txn = db.create_app_txn().await?;
    let opaque_setup = txn
      .get_opaque_setup()
      .await?
      .ok_or_else(|| eyre!("Opaque setup not found"))?; // TODO store in fdb but sealed with a secret key read from the env
    let opaque_setup =
      ServerSetup::deserialize(&opaque_setup).wrap_err("Opaque setup deserialization error")?;

    // derive all the crypto keys from the server secret key
    let secret_key = txn
      .get_server_secret_key()
      .await?
      .ok_or_else(|| eyre!("Server secret key not found"))?; // TODO store in fdb but sealed with a secret key read from the env
    let secret_key_opaque_fake_user_id_generation = blake3::derive_key(
      &format!("{APP_ID} opaque_fake_user_id_generation"),
      &secret_key,
    );
    let secret_key_session_token =
      blake3::derive_key(&format!("{APP_ID} session_token"), &secret_key).into();
    let secret_key_registration_state =
      blake3::derive_key(&format!("{APP_ID} registration_state"), &secret_key).into();
    let secret_key_login_state =
      blake3::derive_key(&format!("{APP_ID} login_state"), &secret_key).into();

    Ok(Self {
      db,
      opaque_setup,
      secret_key_opaque_fake_user_id_generation,
      secret_key_session_token,
      secret_key_registration_state,
      secret_key_login_state,
    })
  }

  /// Dispatches a binary request and returns the binary response
  /// Guarantees no errors will be propagated to the client to avoid leaking info
  pub async fn api_dispatcher(&self, body: &[u8]) -> Vec<u8> {
    let span = tracing::error_span!("dispatcher", request = field::Empty); // we want the span at this level but we'll fill the request field later
    async move {
      // here, we catch non-rpc errors (serialization/deserialization)
      // that might occur in the inner function which does the actual dispatching
      match self.api_dispatcher_inner(body).await {
        Ok(bytes) => bytes,
        Err(e) => {
          tracing::warn!("Non-rpc error: {}", e); // no need for the backtrace here

          // build a normal error response to leak as little info as possible to client
          let rpc_error = RpcError {
            message: None,
            action: ErrorAction::None,
          };
          let resp = Response::<
            (), /* a type arg is needed but we don't have it and it'll not be used */
          > {
            rpc_result: Err(rpc_error),
          };
          #[expect(
            clippy::unwrap_used,
            reason = "TODO: handle borsh serialization failure without panicking (infallible for Response<()> into Vec<u8>)"
          )]
          borsh::to_vec(&resp).unwrap()
        }
      }
    }
    .instrument(span)
    .await
  }

  /// Actually dispatches the binary request and returns the binary response, but can return non-rpc errors
  async fn api_dispatcher_inner(&self, body: &[u8]) -> eyre::Result<Vec<u8>> {
    // deserialize request
    let req: Request = borsh::from_slice(body)?;

    // fill the request field in the span
    tracing::Span::current().record("request", format!("{:?}", req));

    // dispatch and serialize response
    let r = match req.rpc {
      RpcEnum::Greet(args) => self.call_meth_and_serialize(args).await?,
      RpcEnum::NewCredentials(args) => self.call_meth_and_serialize(args).await?,
      RpcEnum::SetCredentials(args) => self.call_meth_and_serialize(args).await?,
      RpcEnum::LoginStart(args) => self.call_meth_and_serialize(args).await?,
      RpcEnum::LoginFinish(args) => self.call_meth_and_serialize(args).await?,
      RpcEnum::GetUserEmail(args) => self.call_meth_and_serialize(args).await?,
      RpcEnum::GetUserSecretData(args) => self.call_meth_and_serialize(args).await?,
      RpcEnum::SetUserSecretData(args) => self.call_meth_and_serialize(args).await?,
      RpcEnum::GetUserMatchingProfile(args) => self.call_meth_and_serialize(args).await?,
      RpcEnum::SetUserMatchingProfile(args) => self.call_meth_and_serialize(args).await?,
      RpcEnum::GetUserMatchingQuery(args) => self.call_meth_and_serialize(args).await?,
      RpcEnum::SetUserMatchingQuery(args) => self.call_meth_and_serialize(args).await?,
      RpcEnum::GetUserMatchingPage(args) => self.call_meth_and_serialize(args).await?,
    };

    Ok(r)
  }

  /// Calls a method, serialize the result, and logs potential rpc unexpected errors
  async fn call_meth_and_serialize<T: RpcImpl>(&self, meth: T) -> eyre::Result<Vec<u8>> {
    let server_result = meth.call(self).await;

    let rpc_result = server_result
      // .map(|r| {
      //     tracing::info!("Response: {:?}", r);
      //     r
      // })
      .map_err(
        |ServerError {
           rpc_error,
           unexpected_error,
         }| {
          if let Some(e) = unexpected_error {
            tracing::error!("Unexpected rpc error: {}", e);
            tracing::trace!("Error's details: {:?}", e);
          }
          rpc_error
        },
      );

    let resp = Response { rpc_result };
    tracing::info!("{:?}", resp);
    Ok(borsh::to_vec(&resp)?)
  }
}
