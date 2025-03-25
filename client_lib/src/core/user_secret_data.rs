use std::collections::BTreeMap;

use amadou_api::{
  crypto::sealed::Sealable, newtypes::bytes_of::Packable, rpc::UserSecretDataSealed,
};
use borsh::{BorshDeserialize, BorshSerialize};

#[derive(Debug, Clone, BorshSerialize, BorshDeserialize)]
pub struct UserSecretData {
  // TODO wrap in enum for versioning
  kv: BTreeMap<String, String>,
}

impl Default for UserSecretData {
  fn default() -> Self {
    Self {
      kv: BTreeMap::new(),
    }
  }
}

pub enum UserSecretDataPacked {}
impl Packable for UserSecretData {
  type PackedNewtype = UserSecretDataPacked;
}

impl Sealable for UserSecretDataPacked {
  type SealedNewtype = UserSecretDataSealed;
}
