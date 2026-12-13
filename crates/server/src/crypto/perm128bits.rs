//! Provides 128-bit deterministic pseudo-random permutation using AES-128.

use aes::Aes128;
use cipher::{
  generic_array::GenericArray, typenum::ToInt, BlockDecrypt, BlockEncrypt, KeyInit, KeySizeUser,
};

/// Key size for AES-128 (16 bytes = 128 bits).
pub const KEY_SIZE: usize = <<Aes128 as KeySizeUser>::KeySize as ToInt<usize>>::INT;

/// Permutes a u128 value using AES-128 encryption with a fixed key.
///
/// This function treats AES-128 encryption as a deterministic pseudo-random
/// permutation (PRP) for the space of u128 values, defined by the provided key.
/// Uses Little-Endian byte conversion for cross-architecture reproducibility.
///
/// # Arguments
///
/// * `input` - The u128 value to permute.
/// * `key_bytes` - A 16-byte (128-bit) key defining the specific permutation.
///
/// # Returns
///
/// The permuted u128 value.
///
/// # Panics
///
/// Panics if the provided `key_bytes` length is incorrect (should be caught by array type).
pub fn permute(input: u128, key_bytes: &[u8; KEY_SIZE]) -> u128 {
  // Initialize AES-128 cipher instance with the provided key
  let key = GenericArray::from_slice(key_bytes);
  let cipher = Aes128::new(key);

  // Convert the u128 input into a 16-byte array (Little-Endian)
  let mut block_bytes = input.to_le_bytes();
  // Create a mutable GenericArray block reference (16 bytes for AES-128)
  let block = GenericArray::from_mut_slice(&mut block_bytes);

  // Encrypt the block in place (this is the forward permutation)
  cipher.encrypt_block(block);

  // Convert the resulting byte array back to u128 (Little-Endian)
  u128::from_le_bytes((*block).into())
}

/// Reverses the AES-128 permutation for a u128 value using the same fixed key.
///
/// This function treats AES-128 decryption as the inverse permutation `f_inv(y)`
/// corresponding to the forward permutation `f(x)` implemented by `permute_u128_aes`.
/// Uses Little-Endian byte conversion for cross-architecture reproducibility.
///
/// # Arguments
///
/// * `output` - The permuted u128 value to reverse.
/// * `key_bytes` - The *same* 16-byte (128-bit) key used for the forward permutation.
///
/// # Returns
///
/// The original u128 value.
///
/// # Panics
///
/// Panics if the provided `key_bytes` length is incorrect (should be caught by array type).
pub fn inverse_permute(output: u128, key_bytes: &[u8; KEY_SIZE]) -> u128 {
  // Initialize AES-128 cipher instance with the provided key
  let key = GenericArray::from_slice(key_bytes);
  let cipher = Aes128::new(key);

  // Convert the u128 output into a 16-byte array (Little-Endian)
  let mut block_bytes = output.to_le_bytes();
  // Create a mutable GenericArray block reference (16 bytes for AES-128)
  let block = GenericArray::from_mut_slice(&mut block_bytes);

  // Decrypt the block in place (this is the inverse permutation)
  cipher.decrypt_block(block);

  // Convert the resulting byte array back to u128 (Little-Endian)
  u128::from_le_bytes((*block).into())
}

// --- Tests ---
#[cfg(test)]
mod tests {
  use super::*; // Import functions from the parent module

  // Define a constant test key
  const TEST_KEY: [u8; KEY_SIZE] = [
    0x1f, 0x1e, 0x1d, 0x1c, 0x1b, 0x1a, 0x19, 0x18, 0x17, 0x16, 0x15, 0x14, 0x13, 0x12, 0x11, 0x10,
  ];

  #[test]
  fn test_aes128_round_trip_zero() {
    let original: u128 = 0;
    let permuted = permute(original, &TEST_KEY);
    // Ensure output is different for non-trivial permutation
    if original == 0 {
      // Avoid asserting inequality if key leads to 0 mapping to 0
      assert_ne!(
        permuted, original,
        "Permutation should change the value (unless key maps 0 to 0)"
      );
    }
    let reversed = inverse_permute(permuted, &TEST_KEY);
    assert_eq!(original, reversed, "Failed round trip for 0");
  }

  #[test]
  fn test_aes128_round_trip_max() {
    let original: u128 = u128::MAX;
    let permuted = permute(original, &TEST_KEY);
    assert_ne!(permuted, original, "Permutation should change the value");
    let reversed = inverse_permute(permuted, &TEST_KEY);
    assert_eq!(original, reversed, "Failed round trip for u128::MAX");
  }

  #[test]
  fn test_aes128_round_trip_sample() {
    let original: u128 = 0x1122334455667788_99AABBCCDDEEFF00;
    let permuted = permute(original, &TEST_KEY);
    assert_ne!(permuted, original, "Permutation should change the value");
    let reversed = inverse_permute(permuted, &TEST_KEY);
    assert_eq!(original, reversed, "Failed round trip for sample value");
  }

  #[test]
  fn test_aes128_different_keys_produce_different_results() {
    let key1: [u8; KEY_SIZE] = [0u8; KEY_SIZE];
    let key2: [u8; KEY_SIZE] = [1u8; KEY_SIZE];
    let input: u128 = 9876543210123456789;

    let permuted1 = permute(input, &key1);
    let permuted2 = permute(input, &key2);

    assert_ne!(
      permuted1, permuted2,
      "Different keys should produce different permutations"
    );

    let reversed1 = inverse_permute(permuted1, &key1);
    let reversed2 = inverse_permute(permuted2, &key2);
    assert_eq!(input, reversed1);
    assert_eq!(input, reversed2);
  }

  #[test]
  fn test_aes128_fips197_known_answer_vector() {
    // FIPS-197 Appendix B test vector.
    let key: [u8; KEY_SIZE] = [
      0x2b, 0x7e, 0x15, 0x16, 0x28, 0xae, 0xd2, 0xa6, 0xab, 0xf7, 0x15, 0x88, 0x09, 0xcf, 0x4f,
      0x3c,
    ];
    let plaintext = u128::from_le_bytes([
      0x32, 0x43, 0xf6, 0xa8, 0x88, 0x5a, 0x30, 0x8d, 0x31, 0x31, 0x98, 0xa2, 0xe0, 0x37, 0x07,
      0x34,
    ]);
    let expected = u128::from_le_bytes([
      0x39, 0x25, 0x84, 0x1d, 0x02, 0xdc, 0x09, 0xfb, 0xdc, 0x11, 0x85, 0x97, 0x19, 0x6a, 0x0b,
      0x32,
    ]);
    assert_eq!(permute(plaintext, &key), expected);
    assert_eq!(inverse_permute(expected, &key), plaintext);
  }
}
