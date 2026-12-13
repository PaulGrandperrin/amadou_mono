use std::time::{SystemTime, UNIX_EPOCH};

use amadou_common_lib::{
  api::markers::{SessionTokenSealed, UserId},
  crypto::sealed::Sealable,
  newtypes::bytes_of::{BytesOf, Packable},
};
use borsh::{BorshDeserialize, BorshSerialize};
use color_eyre::eyre;

const SESSION_TOKEN_LIFETIME_SECS: u64 = 60 * 60 * 24 * 14; // 14 days, TODO make this configurable

fn unix_timestamp_secs(now: SystemTime) -> eyre::Result<u64> {
  Ok(
    now
      .duration_since(UNIX_EPOCH)
      .map_err(|e| eyre::eyre!("System clock is before UNIX_EPOCH: {e}"))?
      .as_secs(),
  )
}

#[derive(Debug, BorshSerialize, BorshDeserialize)]
pub struct SessionToken {
  pub user_id: BytesOf<UserId>,
  pub timestamp: u64,
}

pub enum SessionTokenPacked {}
impl Packable for SessionToken {
  type PackedNewtype = SessionTokenPacked;
}

enum SessionTokenPackedPriv {} // This marker is private on purpose to prevent mistakenly constructing a SessionToken without checking its validity
pub enum SessionTokenKey {}
impl Sealable for SessionTokenPackedPriv {
  type SealedNewtype = SessionTokenSealed;
  type KeyNewtype = SessionTokenKey;
}

impl SessionToken {
  pub fn new(user_id: BytesOf<UserId>) -> eyre::Result<Self> {
    Self::new_at(user_id, SystemTime::now())
  }

  fn new_at(user_id: BytesOf<UserId>, now: SystemTime) -> eyre::Result<Self> {
    Ok(Self {
      user_id,
      timestamp: unix_timestamp_secs(now)?,
    })
  }

  /// Only way to construct a SessionToken in order to force checking its validity
  pub fn from_sealed(
    bytes: BytesOf<SessionTokenSealed>,
    key: &BytesOf<SessionTokenKey>,
  ) -> eyre::Result<Self> {
    Self::from_sealed_at(bytes, key, SystemTime::now())
  }

  fn from_sealed_at(
    bytes: BytesOf<SessionTokenSealed>,
    key: &BytesOf<SessionTokenKey>,
    now: SystemTime,
  ) -> eyre::Result<Self> {
    let st: BytesOf<SessionTokenPackedPriv> = bytes.unseal(key)?;
    let st: BytesOf<SessionTokenPacked> = st.into_vec().into();
    let st: SessionToken = st.unpack()?;

    // Check the timestamp
    let now = unix_timestamp_secs(now)?;
    if st.timestamp < now.saturating_sub(SESSION_TOKEN_LIFETIME_SECS) {
      Err(eyre::eyre!("Session token expired")) // TODO return correct ApiError type
    } else {
      Ok(st)
    }
  }

  pub fn to_sealed(
    self,
    key: &BytesOf<SessionTokenKey>,
  ) -> eyre::Result<BytesOf<SessionTokenSealed>> {
    let st: BytesOf<SessionTokenPacked> = self.pack()?;
    let st: BytesOf<SessionTokenPackedPriv> = st.into_vec().into();
    st.seal(key, None)
  }
}

#[cfg(test)]
mod tests {
  use std::time::Duration;

  use super::*;
  use amadou_common_lib::crypto::aead_box;

  fn test_key() -> BytesOf<SessionTokenKey> {
    vec![0x5au8; aead_box::KEY_SIZE].into()
  }

  #[test]
  fn session_token_valid_within_lifetime_and_rejected_after_expiry() {
    let key = test_key();
    let user_id: BytesOf<UserId> = b"user-123".to_vec().into();
    let issued_at = UNIX_EPOCH + Duration::from_secs(1_700_000_000);

    let sealed = SessionToken::new_at(user_id.clone(), issued_at)
      .unwrap()
      .to_sealed(&key)
      .unwrap();

    // Still valid at the exact boundary of the 14-day lifetime.
    let at_boundary = issued_at + Duration::from_secs(SESSION_TOKEN_LIFETIME_SECS);
    let parsed = SessionToken::from_sealed_at(sealed.clone(), &key, at_boundary).unwrap();
    assert_eq!(parsed.user_id, user_id);
    assert_eq!(parsed.timestamp, 1_700_000_000);

    // Expired 1 second past the 14-day lifetime.
    let expired_at = issued_at + Duration::from_secs(SESSION_TOKEN_LIFETIME_SECS + 1);
    assert!(SessionToken::from_sealed_at(sealed, &key, expired_at).is_err());
  }
}
