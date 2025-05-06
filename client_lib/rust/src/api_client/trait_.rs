use std::future::Future;

use amadou_common_lib::api::rpc::RpcTrait;
use color_eyre::eyre;

use crate::api_error::ApiResult;

pub trait ApiClientTrait: Sized + Clone {
  fn new(
    host: &str,
    port: u16,
    ssl: bool,
    lang: String,
  ) -> impl Future<Output = eyre::Result<Self>>;
  fn call<T: RpcTrait>(&self, c: T) -> impl Future<Output = ApiResult<T::Ret>>; // + Send
}
