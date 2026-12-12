use amadou_common_lib::api::error_response::{ErrorAction, RpcError};
use color_eyre::eyre;
use std::result;

pub type EyreError = eyre::Report;
pub type StdResult<T, E> = result::Result<T, E>;

#[derive(Debug)]
pub struct ServerError {
  pub rpc_error: RpcError,
  pub unexpected_error: Option<EyreError>,
}

impl ServerError {
  pub fn new() -> Self {
    ServerError {
      rpc_error: RpcError {
        message: None,
        action: ErrorAction::None,
      },
      unexpected_error: None,
    }
  }

  pub fn with_msg(mut self, message: impl Into<String>) -> Self {
    self.rpc_error.message = Some(message.into());
    self
  }

  pub fn with_action(mut self, action: ErrorAction) -> Self {
    self.rpc_error.action = action;
    self
  }

  pub fn with_unexp_err(mut self, unexpected_error: EyreError) -> Self {
    self.unexpected_error = Some(unexpected_error);
    self
  }
}

impl Default for ServerError {
  fn default() -> Self {
    Self::new()
  }
}

pub trait ResultExt<T> {
  fn with_msg(self, message: impl Into<String>) -> ServerResult<T>;
  fn with_action(self, action: ErrorAction) -> ServerResult<T>;
}

impl<T, E: Into<EyreError>> ResultExt<T> for StdResult<T, E> {
  fn with_msg(self, message: impl Into<String>) -> ServerResult<T> {
    self.map_err(|e| ServerError::from(e).with_msg(message))
  }

  fn with_action(self, action: ErrorAction) -> ServerResult<T> {
    self.map_err(|e| ServerError::from(e).with_action(action))
  }
}

// impl Display for Error {
//   fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
//     if let Some(ref e) = self.unexpected_source {
//       write!(f, "Error: {:?}, Source: {:?}", self.rpc_error, e)
//     } else {
//       write!(f, "Error: {:?}", self.rpc_error)
//     }
//   }
// }

// NOTE Error can't implement the StdError trait because the From blanket impl for Error is conflicting with the one for StdError
// However, if needed, it's possible to implement Deref and AsRef<dyn Error> for Error like anyhow and eyre do

impl<E: Into<EyreError>> From<E> for ServerError {
  fn from(e: E) -> Self {
    ServerError::new().with_unexp_err(e.into())
  }
}

pub type ServerResult<T> = StdResult<T, ServerError>;

#[macro_export]
macro_rules! server_err {
    ($msg:literal $(,)?) => ({
        let error = color_eyre::eyre::private::format_err(color_eyre::eyre::private::format_args!($msg));
        error
    });
    ($err:expr $(,)?) => ({
        use color_eyre::eyre::private::kind::*;
        let error = match $err {
            error => (&error).eyre_kind().new(error),
        };
        error
    });
    ($fmt:expr, $($arg:tt)*) => {
        color_eyre::eyre::private::new_adhoc(color_eyre::eyre::private::format!($fmt, $($arg)*))
    };
}

#[macro_export]
macro_rules! server_bail {
  ($msg:literal $(,)?) => {
    return color_eyre::eyre::private::Err(color_eyre::eyre::eyre!($msg).into());
  };
  ($err:expr $(,)?) => {
    return color_eyre::eyre::private::Err(color_eyre::eyre::eyre!($err).into());
  };
  ($fmt:expr, $($arg:tt)*) => {
    return color_eyre::eyre::private::Err(color_eyre::eyre::eyre!($fmt, $($arg)*).into());
  };
}
