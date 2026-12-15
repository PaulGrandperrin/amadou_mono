use aead::array::typenum::Unsigned;
use aead::{AeadCore, AeadInOut, Tag};
use borsh::{BorshDeserialize, BorshSerialize};
use color_eyre::eyre::{self};
use deoxys::aead::KeyInit;
use deoxys::{DeoxysII256, Nonce};
use rand::{rngs::SysRng, TryRng};

use crate::newtypes::bytes_of::BytesOf;

/*
 * Here we have a triple protection against nonce reuse:
 * - Deoxys-II is nonce misuse resistant by design and will only leak the potential equality of 2 messages
 * - We use a 120-bit random nonce
 * - We XOR an optional user-provided nonce with the random nonce
 */

type AeadAlgo = DeoxysII256;
pub const KEY_SIZE: usize = <<AeadAlgo as aead::KeySizeUser>::KeySize as Unsigned>::USIZE;
pub const NONCE_SIZE: usize = <<AeadAlgo as AeadCore>::NonceSize as Unsigned>::USIZE;
pub const TAG_SIZE: usize = <<AeadAlgo as AeadCore>::TagSize as Unsigned>::USIZE;

/// Trait to constrain what types can be used with an AeadBox
/// This trait should be implemented on tuples in the form (C, A)
pub trait AeadTrait {
  type AeadNewtype;
  type KeyNewtype;
}

#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub struct AeadBox {
  cipher_data: Vec<u8>,
  associated_data: Vec<u8>,
  tag: [u8; TAG_SIZE],
  nonce: [u8; NONCE_SIZE],
}

impl AeadBox {
  pub fn seal<C, A, T, K>(
    key: &BytesOf<K>,
    mut plain_data: BytesOf<C>,
    associated_data: BytesOf<A>,
    nonce: Option<u128>,
  ) -> eyre::Result<BytesOf<T>>
  where
    (C, A): AeadTrait<AeadNewtype = T, KeyNewtype = K>,
  {
    let key: &[u8; KEY_SIZE] = key
      .as_slice()
      .try_into()
      .map_err(|e| eyre::eyre!("Invalid AEAD key length: {e}"))?;
    let cipher = AeadAlgo::new(key.into());
    let mut random_nonce = [0u8; NONCE_SIZE];
    SysRng.try_fill_bytes(&mut random_nonce)?;

    // If user provided a nonce, XOR it with our random nonce
    if let Some(user_nonce) = nonce {
      let user_bytes = user_nonce.to_le_bytes();
      for i in 0..std::cmp::min(user_bytes.len(), random_nonce.len()) {
        // TODO make it const when possible
        random_nonce[i] ^= user_bytes[i];
      }
    }

    let nonce = Nonce::from(random_nonce);

    let tag = cipher
      .encrypt_inout_detached(&nonce, &associated_data, plain_data.as_mut_slice().into())
      .map_err(|e| eyre::eyre!("Encryption failed: {}", e))?;

    Ok(
      borsh::to_vec(&Self {
        cipher_data: plain_data.into_vec(),
        associated_data: associated_data.into_vec(),
        tag: tag.into(),
        nonce: nonce.into(),
      })?
      .into(),
    )
  }

  pub fn unseal<C, A, T, K>(
    key: &BytesOf<K>,
    this: &BytesOf<T>,
  ) -> eyre::Result<(BytesOf<C>, BytesOf<A>)>
  where
    (C, A): AeadTrait<AeadNewtype = T, KeyNewtype = K>,
  {
    let key: &[u8; KEY_SIZE] = key
      .as_slice()
      .try_into()
      .map_err(|e| eyre::eyre!("Invalid AEAD key length: {e}"))?;
    let mut me = borsh::from_slice::<Self>(this)?;
    let cipher = AeadAlgo::new(key.into());
    let tag = Tag::<AeadAlgo>::from(me.tag);
    let nonce = Nonce::from(me.nonce);

    cipher
      .decrypt_inout_detached(
        &nonce,
        &me.associated_data,
        me.cipher_data.as_mut_slice().into(),
        &tag,
      )
      .map_err(|e| eyre::eyre!("Decryption failed: {}", e))?;

    let plain_data = me.cipher_data.into();
    let associated_data = me.associated_data.into();
    Ok((plain_data, associated_data))
  }

  pub fn get_ad_unchecked<T, C, A>(this: &BytesOf<T>) -> eyre::Result<BytesOf<A>>
  where
    (C, A): AeadTrait<AeadNewtype = T>,
  {
    let me = borsh::from_slice::<Self>(this)?;
    let associated_data = me.associated_data.into();
    Ok(associated_data)
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use color_eyre::eyre::Result;

  enum Secret {}
  enum Authed {}
  enum Test {}
  enum MyKey {}

  impl AeadTrait for (Secret, Authed) {
    type AeadNewtype = Test;
    type KeyNewtype = MyKey;
  }

  #[test]
  fn test_aead_box() -> Result<()> {
    let key = rand::random::<[u8; KEY_SIZE]>();
    let key: BytesOf<MyKey> = key.to_vec().into();
    let plain_data: BytesOf<Secret> = "Hello, world!".to_owned().into();
    let associated_data: BytesOf<Authed> = "This is some associated data".to_owned().into();
    let nonce = Some(4u128);
    let encrypted: BytesOf<Test> =
      AeadBox::seal(&key, plain_data.clone(), associated_data.clone(), nonce)?;
    let (decrypted_pd, decrypted_ad): (BytesOf<Secret>, BytesOf<Authed>) =
      AeadBox::unseal(&key, &encrypted).unwrap();
    assert_eq!(decrypted_pd, plain_data);
    assert_eq!(decrypted_ad, associated_data);
    Ok(())
  }

  #[test]
  fn test_aead_box_rejects_invalid_key_length() {
    let short_key: BytesOf<MyKey> = vec![0u8; KEY_SIZE - 1].into();
    let long_key: BytesOf<MyKey> = vec![0u8; KEY_SIZE + 1].into();
    let plain_data: BytesOf<Secret> = "payload".to_owned().into();
    let associated_data: BytesOf<Authed> = "ad".to_owned().into();

    assert!(AeadBox::seal::<Secret, Authed, Test, MyKey>(
      &short_key,
      plain_data.clone(),
      associated_data.clone(),
      None,
    )
    .is_err());
    assert!(AeadBox::seal::<Secret, Authed, Test, MyKey>(
      &long_key,
      plain_data.clone(),
      associated_data.clone(),
      None,
    )
    .is_err());

    let valid_key: BytesOf<MyKey> = vec![7u8; KEY_SIZE].into();
    let sealed: BytesOf<Test> =
      AeadBox::seal(&valid_key, plain_data, associated_data, None).unwrap();
    assert!(AeadBox::unseal::<Secret, Authed, Test, MyKey>(&short_key, &sealed).is_err());
    assert!(AeadBox::unseal::<Secret, Authed, Test, MyKey>(&long_key, &sealed).is_err());
  }

  #[test]
  fn test_aead_box_known_answer_vector() {
    // Pinned pre-upgrade Deoxys-II-256 AeadBox bytes (produced with aead 0.5 / deoxys 0.1)
    // to verify wire compatibility across aead/deoxys crate upgrades.
    let key: BytesOf<MyKey> = (0u8..KEY_SIZE as u8).collect::<Vec<_>>().into();
    let pinned: BytesOf<Test> = vec![
      22, 0, 0, 0, 89, 215, 69, 89, 48, 163, 104, 166, 173, 214, 214, 159, 23, 222, 227, 106, 210,
      140, 129, 226, 138, 130, 15, 0, 0, 0, 107, 110, 111, 119, 110, 45, 97, 110, 115, 119, 101,
      114, 45, 97, 100, 178, 225, 31, 231, 201, 47, 72, 240, 71, 124, 90, 128, 131, 135, 68, 66,
      66, 66, 66, 66, 66, 66, 66, 66, 66, 66, 66, 66, 66, 66, 66,
    ]
    .into();
    let (plain, ad): (BytesOf<Secret>, BytesOf<Authed>) = AeadBox::unseal(&key, &pinned).unwrap();
    assert_eq!(plain.as_slice(), b"known-answer-plaintext");
    assert_eq!(ad.as_slice(), b"known-answer-ad");
  }
}
