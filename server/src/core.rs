
use amadou_common_api::{ErrorAction, Request, Response, RpcEnum::Greet, RpcError, RpcTrait};
use color_eyre::eyre::{self, Context};
use futures::{FutureExt, TryFutureExt};
use tracing::{field, Instrument};

use crate::error::{EyreError, ServerError, ServerResult};

// stable version of abort_unwind, see https://github.com/rust-lang/rust/issues/130338
//TODO remove when abort_unwind is stable
extern "C" fn stable_abort_unwind<F: FnOnce() -> R, R>(f: F) -> R { // the 'extern "C"' aborts all unwinding
  f()
}

pub trait RpcImpl: RpcTrait {
  async fn call(&self, core: &Core) -> ServerResult<Self::Ret>;
}

#[derive(Debug)]
pub struct Core;

impl Core {
  /// Dispatches a binary request and returns the binary response
  /// Garantees no errors nor panics will be propagated to the client to avoid leaking info
  pub async fn api_dispatcher(&self, body: &[u8]) -> Vec<u8> {
    let span = tracing::error_span!("dispatcher", request = field::Empty);
    async move {
      // here, we catch any panic and non-rpc errors (serialization/deserialization)
      // that might occur in the inner function which does the actual dispatching
      // let caught_result = AssertUnwindSafe(self.api_dispatcher_inner(body))
      let caught_result = self.api_dispatcher_inner(body)
        .catch_unwind() // catch any panic in an async future
        .await;

      if let Ok(Ok(bytes)) = caught_result { // success branch: no panic, no post-dispatch error
        bytes
      } else {
        if let Ok(Err(e)) = caught_result { // non-rpc error
          tracing::warn!("Non-rpc error: {}", e); // no need for the backtrace here
        } else if let Err(_ /* unresolveable type */) = caught_result { // panic caught as error
          // we don't need to log the panic here, it's already logged by the panic handler
        }

        // build a normal error response to leak as little info as possible to client
        let rpc_error = RpcError {
          message: None,
          action: ErrorAction::None,
        };
        let resp = Response::<() /* a type arg is needed but we don't have it and it'll not be used */> { rpc_result: Err(rpc_error) };
        borsh::to_vec(&resp).unwrap()
      }
    }.instrument(span).await
  }

  /// Actually dispatches the binary request and returns the binary response, but can return non-rpc errors or
  /// throw panics
  async fn api_dispatcher_inner(&self, body: &[u8]) -> eyre::Result<Vec<u8>> {
    // deserialize request
    let req: Request = borsh::from_slice(body)?;

    // Add the request to tracing context
    let add_request_to_span = || {
      // This span comes from outside the closure given to catch_unwind() so this code is not UnwindSafe 
      // If a panic happens here, span could be in an invalid state and continue to be used after the panic
      // is caught, which is undefined behavior
      let span = tracing::Span::current();
      span.record("request", &format!("{:?}", req));
    };

    // Catch any panic and abort instead of unsafely unwinding while the span could be in an invalid state
    // This makes this method UnwindSafe
    stable_abort_unwind(add_request_to_span); // TODO replace with abort_unwind() when it's stable

    // dispatch and serialize response
    let r = match req.rpc {
      Greet(meth) => self.call_meth_and_serialize(meth).await?,
    };

    Ok(r)
  }

  /// Calls a method, serialize the result, and logs potential rpc unexpected errors
  async fn call_meth_and_serialize<T: RpcImpl>(&self, meth: T) -> eyre::Result<Vec<u8>> {
    let server_result = meth.call(&self).await;

    let rpc_result = server_result.map_err(|ServerError{rpc_error, unexpected_error}| {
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
