//! Provides 64-bit deterministic pseudo-random permutation using Speck64/128.

use cipher::{
  generic_array::GenericArray, typenum::ToInt, BlockDecrypt, BlockEncrypt, KeyInit, KeySizeUser,
};
use speck_cipher::Speck64_128;

/// Key size for Speck64/128 (16 bytes = 128 bits).
pub const KEY_SIZE: usize = <<Speck64_128 as KeySizeUser>::KeySize as ToInt<usize>>::INT;

/// Permutes a u64 value using Speck64/128 encryption with a fixed key.
///
/// This function treats Speck64/128 encryption as a deterministic pseudo-random
/// permutation (PRP) for the space of u64 values, defined by the provided key.
/// Uses Little-Endian byte conversion for cross-architecture reproducibility.
///
/// # Arguments
///
/// * `input` - The u64 value to permute.
/// * `key_bytes` - A 16-byte (128-bit) key defining the specific permutation.
///
/// # Returns
///
/// The permuted u64 value.
///
/// # Panics
///
/// Panics if the provided `key_bytes` length is incorrect (should be caught by array type).
pub fn permute(input: u64, key_bytes: &[u8; KEY_SIZE]) -> u64 {
  // Initialize Speck64/128 cipher instance with the provided key
  let key = GenericArray::from_slice(key_bytes);
  let cipher = Speck64_128::new(key);

  // Convert the u64 input into an 8-byte array (Little-Endian)
  let mut block_bytes = input.to_le_bytes();
  // Create a mutable GenericArray block reference (8 bytes for Speck64)
  let block = GenericArray::from_mut_slice(&mut block_bytes);

  // Encrypt the block in place (this is the forward permutation)
  cipher.encrypt_block(block);

  // Convert the resulting byte array back to u64 (Little-Endian)
  u64::from_le_bytes((*block).into())
}

/// Reverses the Speck64/128 permutation for a u64 value using the same fixed key.
///
/// This function treats Speck64/128 decryption as the inverse permutation `f_inv(y)`
/// corresponding to the forward permutation `f(x)` implemented by `permute_u64_speck`.
/// Uses Little-Endian byte conversion for cross-architecture reproducibility.
///
/// # Arguments
///
/// * `output` - The permuted u64 value to reverse.
/// * `key_bytes` - The *same* 16-byte (128-bit) key used for the forward permutation.
///
/// # Returns
///
/// The original u64 value.
///
/// # Panics
///
/// Panics if the provided `key_bytes` length is incorrect (should be caught by array type).
pub fn inverse_permute(output: u64, key_bytes: &[u8; KEY_SIZE]) -> u64 {
  // Initialize Speck64/128 cipher instance with the provided key
  let key = GenericArray::from_slice(key_bytes);
  let cipher = Speck64_128::new(key);

  // Convert the u64 output into an 8-byte array (Little-Endian)
  let mut block_bytes = output.to_le_bytes();
  // Create a mutable GenericArray block reference (8 bytes for Speck64)
  let block = GenericArray::from_mut_slice(&mut block_bytes);

  // Decrypt the block in place (this is the inverse permutation)
  cipher.decrypt_block(block);

  // Convert the resulting byte array back to u64 (Little-Endian)
  u64::from_le_bytes((*block).into())
}

// --- Tests ---
#[cfg(test)]
mod tests {
  use super::*; // Import functions from the parent module

  // Define a constant test key
  const TEST_KEY: [u8; KEY_SIZE] = [
    0x0f, 0x0e, 0x0d, 0x0c, 0x0b, 0x0a, 0x09, 0x08, 0x07, 0x06, 0x05, 0x04, 0x03, 0x02, 0x01, 0x00,
  ];

  #[test]
  fn test_speck64_round_trip_zero() {
    let original: u64 = 0;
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
  fn test_speck64_round_trip_max() {
    let original: u64 = u64::MAX;
    let permuted = permute(original, &TEST_KEY);
    assert_ne!(permuted, original, "Permutation should change the value");
    let reversed = inverse_permute(permuted, &TEST_KEY);
    assert_eq!(original, reversed, "Failed round trip for u64::MAX");
  }

  #[test]
  fn test_speck64_round_trip_sample() {
    let original: u64 = 0x1122334455667788;
    let permuted = permute(original, &TEST_KEY);
    assert_ne!(permuted, original, "Permutation should change the value");
    let reversed = inverse_permute(permuted, &TEST_KEY);
    assert_eq!(original, reversed, "Failed round trip for sample value");
  }

  #[test]
  fn test_speck64_different_keys_produce_different_results() {
    let key1: [u8; KEY_SIZE] = [0u8; KEY_SIZE];
    let key2: [u8; KEY_SIZE] = [1u8; KEY_SIZE];
    let input: u64 = 12345;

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
  fn test_speck64_known_answer_vector() {
    // Pinned pre-upgrade output for TEST_KEY and 0x1122334455667788 to guarantee
    // persisted FDB geospatial permutation keys never drift across cipher upgrades.
    let input: u64 = 0x1122334455667788;
    let expected: u64 = 3_194_376_534_224_932_126;
    assert_eq!(permute(input, &TEST_KEY), expected);
    assert_eq!(inverse_permute(expected, &TEST_KEY), input);
  }
}
