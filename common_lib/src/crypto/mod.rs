use std::marker::PhantomData;

use aead::generic_array::typenum::Unsigned;
use aead::{AeadCore, AeadInPlace, Tag};
use borsh::{BorshDeserialize, BorshSerialize};
use color_eyre::eyre::{self};
use deoxys::{DeoxysII256, Key, Nonce};
use deoxys::aead::KeyInit;

use crate::newtypes::Bytes;

#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub struct AeadBox<C, A> {
  cipher_data: Vec<u8>,
  associated_data: Vec<u8>,
  tag: Vec<u8>,
  nonce: Vec<u8>,
  _type: PhantomData<(C, A)>,
}

/*
 * Here we have a triple protection against nonce reuse:
 * - Deoxys-II is nonce misuse resistant by design and will only leak the potential equality of 2 messages
 * - We use a 120-bit random nonce
 * - We XOR an optional user-provided nonce with the random nonce
 */

type AeadAlgo = DeoxysII256;
impl<C, A> AeadBox<C, A>
where 
    C: borsh::BorshSerialize + borsh::BorshDeserialize,
    A: borsh::BorshSerialize + borsh::BorshDeserialize,
{
  pub fn seal(key: &[u8], plain_data: &C, associated_data: &A, nonce: Option<u128>) -> eyre::Result<Vec<u8>> {
    let cipher = AeadAlgo::new(Key::<AeadAlgo>::from_slice(key));
    let mut random_nonce = rand::random::<[u8; <<AeadAlgo as AeadCore>::NonceSize as Unsigned>::USIZE]>();
    
    // If user provided a nonce, XOR it with our random nonce
    if let Some(user_nonce) = nonce {
      let user_bytes = user_nonce.to_le_bytes();
      for i in 0..std::cmp::min(user_bytes.len(), random_nonce.len()) {
        random_nonce[i] ^= user_bytes[i];
      }
    }
    
    let nonce = Nonce::from(random_nonce);

    let mut plain_data = borsh::to_vec(plain_data)?;
    let associated_data = borsh::to_vec(associated_data)?;

    let tag = cipher.encrypt_in_place_detached(&nonce, &associated_data, &mut plain_data)
      .map_err(|e| eyre::eyre!("Encryption failed: {}", e))?;
    
    Ok(borsh::to_vec(&Self {
      cipher_data: plain_data,
      associated_data,
      tag: tag.to_vec(),
      nonce: nonce.to_vec(),
      _type: PhantomData,
    })?)
  }

  pub fn unseal(key: &[u8], this: &[u8]) -> eyre::Result<(C, A)> {
    let mut me = borsh::from_slice::<Self>(this)?;
    let cipher = DeoxysII256::new(Key::<AeadAlgo>::from_slice(key));
    let tag = Tag::<AeadAlgo>::from_slice(&me.tag);
    let nonce = Nonce::from_slice(&me.nonce);

    cipher.decrypt_in_place_detached(nonce, &me.associated_data, &mut me.cipher_data, tag)
      .map_err(|e| eyre::eyre!("Decryption failed: {}", e))?;

    let plain_data = borsh::from_slice::<C>(&me.cipher_data)?;
    let associated_data = borsh::from_slice::<A>(&me.associated_data)?;
    Ok((plain_data, associated_data))
  }

  pub fn get_ad(this: &[u8]) -> eyre::Result<A> {
    let me = borsh::from_slice::<Self>(this)?;
    let associated_data = borsh::from_slice::<A>(&me.associated_data)?;
    Ok(associated_data)
  }
}

pub struct _SecretBox<T>(PhantomData<T>); // used to mark the type as a secret box
pub type SecretBox<T> = Bytes<_SecretBox<T>>;

pub trait Sealable: BorshSerialize + BorshDeserialize {
  fn seal(&self, key: &[u8], nonce: Option<u128>) -> eyre::Result<SecretBox<Self>> {
    Ok(AeadBox::seal(key, self, &(), nonce)?.into())
  }
}

impl<T: BorshSerialize + BorshDeserialize> Sealable for T {}

impl<T: BorshSerialize + BorshDeserialize> SecretBox<T> {
  pub fn unseal(&self, key: &[u8]) -> eyre::Result<T> {
    Ok(
      AeadBox::<T, ()>::unseal(key, self.as_ref())?.0
    )
  }
}

pub struct _AuthTagBox<T>(PhantomData<T>); // used to mark the type as an auth box
pub type AuthTagBox<T> = Bytes<_AuthTagBox<T>>;

pub trait AuthTagable: BorshSerialize + BorshDeserialize {
  fn auth_tag(&self, key: &[u8], nonce: Option<u128>) -> eyre::Result<AuthTagBox<Self>> {
    Ok(AeadBox::seal(key, &(), self, nonce)?.into())
  }
}

impl<T: BorshSerialize + BorshDeserialize> AuthTagable for T {}

impl<T: BorshSerialize + BorshDeserialize> AuthTagBox<T> {
  pub fn get_verified(&self, key: &[u8]) -> eyre::Result<T> {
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
  use super::*;
  use aead::KeySizeUser;
  use color_eyre::eyre::Result;

  #[test]
  fn test_aead_box() -> Result<()> {
    let key = rand::random::<[u8; <<AeadAlgo as KeySizeUser>::KeySize as Unsigned>::USIZE]>();
    let plain_data = "Hello, world!".to_owned();
    let associated_data = "This is some associated data".to_owned();
    let nonce = Some(4u128);
    let encrypted = AeadBox::seal(&key, &plain_data, &associated_data, nonce)?;
    let (decrypted_pd, decrypted_ad): (String, String) = AeadBox::unseal(&key, &encrypted)?;
    assert_eq!(decrypted_pd, plain_data);
    assert_eq!(decrypted_ad, associated_data);
    Ok(())
  }

  #[test]
  fn test_secret_box() -> Result<()> {
    let key = rand::random::<[u8; <<AeadAlgo as KeySizeUser>::KeySize as Unsigned>::USIZE]>();
    let plain_data = "Hello, world!".to_owned();
    let nonce = Some(4u128);
    let encrypted = plain_data.seal(&key, nonce)?;
    let decrypted = encrypted.unseal(&key)?;
    assert_eq!(decrypted, plain_data);
    Ok(())
  }

  #[test]
  fn test_auth_tag_box() -> Result<()> {
    let key = rand::random::<[u8; <<AeadAlgo as KeySizeUser>::KeySize as Unsigned>::USIZE]>();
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