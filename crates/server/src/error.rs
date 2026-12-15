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

#[doc(hidden)]
pub use color_eyre::eyre as __eyre;

#[macro_export]
macro_rules! server_err {
  ($($arg:tt)*) => {
    $crate::error::ServerError::from($crate::error::__eyre::eyre!($($arg)*))
  };
}

#[macro_export]
macro_rules! server_bail {
  ($($arg:tt)*) => {
    return ::std::result::Result::Err($crate::server_err!($($arg)*));
  };
}

#[cfg(test)]
mod tests {
  use std::io;

  use super::*;

  #[test]
  fn server_err_builds_unexpected_error_from_literal_format_and_error() {
    let from_lit = server_err!("boom");
    assert!(from_lit.rpc_error.message.is_none());
    assert!(matches!(from_lit.rpc_error.action, ErrorAction::None));
    assert_eq!(
      from_lit.unexpected_error.map(|e| e.to_string()).as_deref(),
      Some("boom")
    );

    let code = 42;
    let from_fmt = server_err!("failed with code {code}");
    assert_eq!(
      from_fmt.unexpected_error.map(|e| e.to_string()).as_deref(),
      Some("failed with code 42")
    );

    let from_io = server_err!(io::Error::other("disk full"));
    assert_eq!(
      from_io.unexpected_error.map(|e| e.to_string()).as_deref(),
      Some("disk full")
    );
  }

  #[test]
  fn server_bail_returns_server_error() {
    fn bail_lit() -> ServerResult<()> {
      server_bail!("email already registered");
    }

    fn bail_fmt(n: usize) -> ServerResult<()> {
      server_bail!("count={n}");
    }

    let err = bail_lit().err();
    assert_eq!(
      err
        .and_then(|e| e.unexpected_error)
        .map(|e| e.to_string())
        .as_deref(),
      Some("email already registered")
    );

    let err = bail_fmt(7).err();
    assert_eq!(
      err
        .and_then(|e| e.unexpected_error)
        .map(|e| e.to_string())
        .as_deref(),
      Some("count=7")
    );
  }
}
