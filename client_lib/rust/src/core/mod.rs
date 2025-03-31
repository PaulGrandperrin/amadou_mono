use amadou_common_lib::{crypto::sealed::Sealable, rpc::UserMasterkeySealed};

pub mod client;
pub mod user_secret_data;

pub enum ClientExportkey {}
pub enum ClientMasterkey {}
impl Sealable for ClientMasterkey {
  type SealedNewtype = UserMasterkeySealed;
  type KeyNewtype = ClientExportkey;
}
