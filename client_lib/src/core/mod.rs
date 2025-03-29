use amadou_common_lib::{crypto::sealed::Sealable, rpc::ClientMasterkeySealed};

pub mod client;
pub mod user_secret_data;

pub enum ClientExportkey {}
pub enum ClientMasterkey {}
impl Sealable for ClientMasterkey {
  type SealedNewtype = ClientMasterkeySealed;
  type KeyNewtype = ClientExportkey;
}
