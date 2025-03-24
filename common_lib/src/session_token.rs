use aead::Aead;
use borsh::{BorshDeserialize, BorshSerialize};
use color_eyre::eyre;

use crate::{crypto::aead_box::AeadBox, newtypes::Bytes};

pub enum SealedSessionToken {}

#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub struct SessionTokenPublic {}

#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub struct SessionTokenSecret {
  pub user_id: Vec<u8>,
  pub timestamp: u64,
}

pub struct SessionToken {
  pub public: SessionTokenPublic,
  pub secret: SessionTokenSecret,
}

impl SessionToken {
  pub fn new(user_id: Vec<u8>) -> Self {
    Self {
      public: SessionTokenPublic {},
      secret: SessionTokenSecret {
        user_id,
        timestamp: chrono::Utc::now().timestamp() as u64,
      },
    }
  }

  pub fn seal(
    &self,
    key: &[u8; 32],
    nonce: Option<u128>,
  ) -> eyre::Result<Bytes<SealedSessionToken>> {
    let sealed = AeadBox::seal(key, &self.public, &self.secret, nonce)?;
    Ok(sealed.into())
  }
}

impl Bytes<SealedSessionToken> {
  pub fn unseal_and_check(&self, key: &[u8; 32]) -> eyre::Result<SessionToken> {
    let (public, secret) =
      AeadBox::<SessionTokenPublic, SessionTokenSecret>::unseal(key, self.as_ref())?;

    // Check the timestamp
    let now = chrono::Utc::now().timestamp() as u64;
    if secret.timestamp < now - 10 {
      //60 * 60 * 24 * 14 { // 14 days, TODO make this configurable
      return Err(eyre::eyre!("Session token expired")); // TODO return correct ApiError type
    }

    Ok(SessionToken { public, secret })
  }
}
