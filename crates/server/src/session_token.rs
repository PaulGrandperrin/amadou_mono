use amadou_common_lib::{
  api::markers::{SessionTokenSealed, UserId},
  crypto::sealed::Sealable,
  newtypes::bytes_of::{BytesOf, Packable},
};
use borsh::{BorshDeserialize, BorshSerialize};
use color_eyre::eyre;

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
  pub fn new(user_id: BytesOf<UserId>) -> Self {
    Self {
      user_id,
      timestamp: chrono::Utc::now().timestamp() as u64,
    }
  }

  /// Only way to construct a SessionToken in order to force checking its validity
  pub fn from_sealed(
    bytes: BytesOf<SessionTokenSealed>,
    key: &BytesOf<SessionTokenKey>,
  ) -> eyre::Result<Self> {
    let st: BytesOf<SessionTokenPackedPriv> = bytes.unseal(key)?;
    let st: BytesOf<SessionTokenPacked> = st.into_vec().into();
    let st: SessionToken = st.unpack()?;

    // Check the timestamp
    let now = chrono::Utc::now().timestamp() as u64;
    if st.timestamp < now - 60 * 60 * 24 * 14 {
      // 14 days, TODO make this configurable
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
