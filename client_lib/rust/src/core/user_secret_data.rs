use std::collections::BTreeMap;

use amadou_common_lib::{
  api::markers::UserSecretDataSealed, crypto::sealed::Sealable, newtypes::bytes_of::Packable,
};
use borsh::{BorshDeserialize, BorshSerialize};

use super::ClientMasterkey;

#[derive(Debug, Clone, BorshSerialize, BorshDeserialize)]
pub struct UserSecretData {
  // TODO wrap in enum for versioning
  pub kv: BTreeMap<String, String>,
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
  type KeyNewtype = ClientMasterkey;
}
