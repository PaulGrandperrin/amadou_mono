
use amadou_api::{ErrorAction, Request, Response, RpcEnum::Greet, RpcError, RpcTrait};
use color_eyre::eyre::{self, Context};
use futures::{FutureExt, TryFutureExt};
use tracing::{field, Instrument};

use crate::{db::Db, error::{EyreError, ServerError, ServerResult}};

pub trait RpcImpl: RpcTrait {
  async fn call(&self, core: &Core) -> ServerResult<Self::Ret>;
}

pub struct Core {
  pub db: Db,
}

impl Core {

  pub fn new() -> eyre::Result<Self> {
    Ok(Self {
      db: Db::new()?,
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
        Ok(bytes) => {
          bytes
        },
        Err(e) => {
          tracing::warn!("Non-rpc error: {}", e); // no need for the backtrace here

          // build a normal error response to leak as little info as possible to client
          let rpc_error = RpcError {
            message: None,
            action: ErrorAction::None,
          };
          let resp = Response::<() /* a type arg is needed but we don't have it and it'll not be used */> { rpc_result: Err(rpc_error) };
          borsh::to_vec(&resp).unwrap()
        }
      }
    }.instrument(span).await
  }

  /// Actually dispatches the binary request and returns the binary response, but can return non-rpc errors
  async fn api_dispatcher_inner(&self, body: &[u8]) -> eyre::Result<Vec<u8>> {
    // deserialize request
    let req: Request = borsh::from_slice(body)?;

    // fill the request field in the span
    tracing::Span::current().record("request", &format!("{:?}", req));

    // dispatch and serialize response
    let r = match req.rpc {
      Greet(meth) => self.call_meth_and_serialize(meth).await?,
    };

    Ok(r)
  }

  /// Calls a method, serialize the result, and logs potential rpc unexpected errors
  async fn call_meth_and_serialize<T: RpcImpl>(&self, meth: T) -> eyre::Result<Vec<u8>> {
    let server_result = meth.call(&self).await;

    let rpc_result = server_result
      .map(|r| {
          tracing::info!("Response: {:?}", r);
          r
      })
      .map_err(|ServerError{rpc_error, unexpected_error}| {
        if let Some(e) = unexpected_error {
          tracing::error!("Unexpected rpc error: {}", e);
          tracing::trace!("Error's details: {:?}", e);
        }
        rpc_error
      });

    let resp = Response { rpc_result };
    Ok(borsh::to_vec(&resp)?)
  }
}
