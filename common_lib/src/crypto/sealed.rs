use super::aead_box::{AeadBox, AeadTrait};
use crate::newtypes::bytes_of::BytesOf;
use color_eyre::eyre;

enum Never {}

pub trait Sealable {
  type SealedNewtype;
  type KeyNewtype;
}

impl<S: Sealable> AeadTrait for (S, Never) {
  type AeadNewtype = S::SealedNewtype;
  type KeyNewtype = S::KeyNewtype;
}

impl<P, S, K> BytesOf<P>
where
  P: Sealable<SealedNewtype = S, KeyNewtype = K>,
{
  pub fn seal(self, key: &BytesOf<K>, nonce: Option<u128>) -> eyre::Result<BytesOf<S>> {
    AeadBox::seal::<_, Never, _, K>(key, self, vec![].into(), nonce)
  }
}

impl<S> BytesOf<S> {
  pub fn unseal<P, K>(&self, key: &BytesOf<K>) -> eyre::Result<BytesOf<P>>
  where
    P: Sealable<SealedNewtype = S, KeyNewtype = K>,
  {
    Ok(AeadBox::unseal::<_, Never, _, K>(key, self)?.0)
  }
}

#[cfg(test)]
mod tests {
  use crate::{
    crypto::aead_box::{self},
    newtypes::bytes_of::Packable,
  };

  use super::*;
  use borsh::{BorshDeserialize, BorshSerialize};
  use color_eyre::eyre::Result;

  #[derive(Debug, Clone, PartialEq, BorshSerialize, BorshDeserialize)]
  struct Msg {
    content: String,
  }

  enum MsgPacked {}
  impl Packable for Msg {
    type PackedNewtype = MsgPacked;
  }

  enum MsgSealed {}
  enum MyKey {}
  impl Sealable for MsgPacked {
    type SealedNewtype = MsgSealed;
    type KeyNewtype = MyKey;
  }

  #[test]
  fn test_secret_box() -> Result<()> {
    let key = rand::random::<[u8; aead_box::KEY_SIZE]>();
    let key = key.to_vec().into();
    let plain_data = Msg {
      content: "Hello, world!".to_owned(),
    };
    let nonce = Some(4u128);
    let encrypted = plain_data.clone().pack()?.seal(&key, nonce)?;
    let decrypted: Msg = encrypted.unseal(&key)?.unpack()?;
    assert_eq!(decrypted, plain_data);
    Ok(())
  }
}
