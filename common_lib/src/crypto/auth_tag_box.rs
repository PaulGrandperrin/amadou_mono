use std::marker::PhantomData;

use borsh::{BorshDeserialize, BorshSerialize};
use color_eyre::eyre;

use crate::newtypes::Bytes;

use super::aead_box::{self, AeadBox};


pub struct AuthTagBox<T>(PhantomData<T>); // used to mark the type

pub trait AuthTagable: BorshSerialize + BorshDeserialize {
  fn auth_tag(&self, key: &[u8; aead_box::KEY_SIZE], nonce: Option<u128>) -> eyre::Result<Bytes<AuthTagBox<Self>>> {
    Ok(AeadBox::seal(key, &(), self, nonce)?.into())
  }
}

impl<T: BorshSerialize + BorshDeserialize> AuthTagable for T {}

impl<T: BorshSerialize + BorshDeserialize> Bytes<AuthTagBox<T>> {
  pub fn get_verified(&self, key: &[u8; aead_box::KEY_SIZE]) -> eyre::Result<T> {
    Ok(
      AeadBox::<(), T>::unseal(key, self.as_ref())?.1
    )
  }

  pub fn get_unverified(&self) -> eyre::Result<T> {
    Ok(
      AeadBox::<(), T>::get_ad(self.as_ref())?
    )
  }
}

#[cfg(test)]
mod tests {
  use crate::crypto::aead_box;

use super::*;
  use color_eyre::eyre::Result;

  #[test]
  fn test_auth_tag_box() -> Result<()> {
    let key = rand::random::<[u8; aead_box::KEY_SIZE]>();
    let data = "Hello, world!".to_owned();
    let nonce = Some(4u128);
    let tagged = data.auth_tag(&key, nonce)?;
    let checked = tagged.get_verified(&key)?;
    assert_eq!(checked, data);

    let unverified = tagged.get_unverified()?;
    assert_eq!(unverified, data);

    Ok(())
  }
}