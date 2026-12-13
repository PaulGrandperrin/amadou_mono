use amadou_common_lib::api::error_response::{ErrorAction, RpcError};
use color_eyre::eyre;
use std::{fmt::Display, result};

pub type EyreError = eyre::Report;
pub type StdResult<T, E> = result::Result<T, E>;

#[derive(Debug)]
pub struct ApiError {
  pub rpc_error: RpcError,
  pub eyre_error: Option<EyreError>,
}

impl ApiError {
  pub fn new() -> Self {
    ApiError {
      rpc_error: RpcError {
        message: None,
        action: ErrorAction::None,
      },
      eyre_error: None,
    }
  }

  pub fn from_rpc_err(e: RpcError) -> Self {
    ApiError {
      rpc_error: e,
      eyre_error: None,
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

  pub fn with_eyre_err(mut self, eyre_error: EyreError) -> Self {
    self.eyre_error = Some(eyre_error);
    self
  }
}

impl Default for ApiError {
  fn default() -> Self {
    Self::new()
  }
}

impl Display for ApiError {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    if let Some(ref e) = self.eyre_error {
      write!(f, "Error: {:?}, Source: {:?}", self.rpc_error, e)
    } else {
      write!(f, "Error: {:?}", self.rpc_error)
    }
  }
}

pub trait ResultExt<T> {
  fn with_msg(self, message: impl Into<String>) -> ApiResult<T>;
  fn with_action(self, action: ErrorAction) -> ApiResult<T>;
}

impl<T, E: Into<EyreError>> ResultExt<T> for StdResult<T, E> {
  fn with_msg(self, message: impl Into<String>) -> ApiResult<T> {
    self.map_err(|e| ApiError::from(e).with_msg(message))
  }

  fn with_action(self, action: ErrorAction) -> ApiResult<T> {
    self.map_err(|e| ApiError::from(e).with_action(action))
  }
}

impl<E: Into<EyreError>> From<E> for ApiError {
  fn from(e: E) -> Self {
    ApiError::new().with_eyre_err(e.into())
  }
}

pub type ApiResult<T> = StdResult<T, ApiError>;
