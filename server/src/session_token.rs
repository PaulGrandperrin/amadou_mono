use amadou_api::{crypto::sealed::Sealable, newtypes::bytes_of::Packable, rpc::SessionTokenSealed};
use borsh::{BorshDeserialize, BorshSerialize};
use color_eyre::eyre;

#[derive(Debug, BorshSerialize, BorshDeserialize)]
pub struct SessionToken {
  pub user_id: Vec<u8>,
  pub timestamp: u64,
}

pub enum SessionTokenPacked {}
impl Packable for SessionToken {
  type PackedNewtype = SessionTokenPacked;
}

impl Sealable for SessionTokenPacked {
  type SealedNewtype = SessionTokenSealed;
}

impl SessionToken {
  pub fn new(user_id: Vec<u8>) -> Self {
    Self {
      user_id,
      timestamp: chrono::Utc::now().timestamp() as u64,
    }
  }

  #[must_use]
  pub fn check(&self) -> eyre::Result<()> {
    // Check the timestamp
    let now = chrono::Utc::now().timestamp() as u64;
    if self.timestamp < now - 10 {
      //60 * 60 * 24 * 14 { // 14 days, TODO make this configurable
      return Err(eyre::eyre!("Session token expired")); // TODO return correct ApiError type
    }
    Ok(())
  }
}
