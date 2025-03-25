use amadou_api::{crypto::sealed::Sealable, rpc::ClientMasterkeySealed};

pub mod client;
pub mod user_secret_data;

pub enum ClientMasterkey {}
impl Sealable for ClientMasterkey {
  type SealedNewtype = ClientMasterkeySealed;
}
