use std::marker::PhantomData;

use borsh::{BorshDeserialize, BorshSerialize};
use color_eyre::eyre;

use crate::newtypes::Bytes;

use super::aead_box::{self, AeadBox};

pub struct SecretBox<T>(PhantomData<T>); // used to mark the type
pub enum ErasedSecretBox {}

pub trait Sealable: BorshSerialize + BorshDeserialize {
  fn seal(
    &self,
    key: &[u8; aead_box::KEY_SIZE],
    nonce: Option<u128>,
  ) -> eyre::Result<Bytes<SecretBox<Self>>> {
    Ok(AeadBox::seal(key, self, &(), nonce)?.into())
  }

  fn seal_erased(
    &self,
    key: &[u8; aead_box::KEY_SIZE],
    nonce: Option<u128>,
  ) -> eyre::Result<Bytes<ErasedSecretBox>> {
    Ok(AeadBox::seal(key, self, &(), nonce)?.into())
  }
}

impl<T: BorshSerialize + BorshDeserialize> Sealable for T {}

impl<T: BorshSerialize + BorshDeserialize> Bytes<SecretBox<T>> {
  pub fn unseal(&self, key: &[u8; aead_box::KEY_SIZE]) -> eyre::Result<T> {
    Ok(AeadBox::<T, ()>::unseal(key, self.as_ref())?.0)
  }
}

impl Bytes<ErasedSecretBox> {
  pub fn unseal_as<U: BorshSerialize + BorshDeserialize>(
    &self,
    key: &[u8; aead_box::KEY_SIZE],
  ) -> eyre::Result<U> {
    Ok(AeadBox::<U, ()>::unseal(key, self.as_ref())?.0)
  }
}

#[cfg(test)]
mod tests {
  use crate::crypto::aead_box::{self};

  use super::*;
  use color_eyre::eyre::Result;

  #[test]
  fn test_secret_box() -> Result<()> {
    let key = rand::random::<[u8; aead_box::KEY_SIZE]>();
    let plain_data = "Hello, world!".to_owned();
    let nonce = Some(4u128);
    let encrypted = plain_data.seal(&key, nonce)?;
    let decrypted = encrypted.unseal(&key)?;
    assert_eq!(decrypted, plain_data);
    Ok(())
  }
}
