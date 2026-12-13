use amadou_common_lib::api::{
  error_response::Response,
  rpc::{Request, RpcTrait},
};
use color_eyre::eyre;
use tracing::error;

//pub use amadou_common_api::HTTP_PATH; // TODO add again when fix

use crate::api_error::{ApiError, ApiResult};

use super::trait_::ApiClientTrait;

const HTTP_PATH: &str = "api/v1"; // TODO remove when fix

#[derive(Debug, Clone)]
pub struct ApiClientHttp {
  reqwest_client: reqwest::Client,
  url: String,
  lang: String,
}

impl ApiClientTrait for ApiClientHttp {
  async fn new(host: &str, port: u16, ssl: bool, lang: String) -> eyre::Result<Self> {
    Ok(Self {
      reqwest_client: reqwest::Client::builder().build()?,
      url: format!(
        "http{}://{host}:{port}/{HTTP_PATH}",
        if ssl { "s" } else { "" }
      ),
      lang,
    })
  }

  async fn call<T: RpcTrait>(&self, c: T) -> ApiResult<T::Ret> {
    let req = Request {
      rpc: c.into_enum(),
      client_version: "0.0.0".to_owned(),
      lang: self.lang.clone(),
    };
    let body = borsh::to_vec(&req)?;

    let mut retry = 1;
    let res = loop {
      match self
        .reqwest_client
        .post(&self.url)
        .body(body.clone())
        .send()
        .await
      {
        Err(e) if e.is_request() && retry != 0 => {
          error!("request failed: {:#}", e);
          retry -= 1;
        }
        e => break e,
      }
    }?;

    // TODO handle 404 and similar
    let body = res.bytes().await?;
    let ret: Response<T::Ret> = borsh::from_slice(&body)?;
    ret.rpc_result.map_err(ApiError::from_rpc_err)
  }
}
