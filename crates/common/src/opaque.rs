use std::num::NonZeroU32;

use opaque_ke::CipherSuite;
use rand::{rngs::SysRng, TryRng};

#[cfg(debug_assertions)]
type ConcreteKsf = opaque_ke::ksf::Identity;
#[cfg(not(debug_assertions))]
type ConcreteKsf = argon2::Argon2<'static>;

pub struct OpaqueConf;
impl CipherSuite for OpaqueConf {
  type OprfCs = opaque_ke::Ristretto255;
  type KeGroup = opaque_ke::Ristretto255;
  type KeyExchange = opaque_ke::key_exchange::tripledh::TripleDh;
  type Ksf = ConcreteKsf;
}

/// Bridges `rand` 0.10's [`SysRng`] (backed by `getrandom` 0.4) to
/// `opaque-ke` 3.x's `rand_core` 0.6 [`opaque_ke::rand::RngCore`] and [`opaque_ke::rand::CryptoRng`].
// TODO: remove once `opaque-ke` is upgraded to a release supporting `rand_core` 0.10.
#[derive(Debug, Default, Clone, Copy)]
pub struct OpaqueOsRng;

impl opaque_ke::rand::RngCore for OpaqueOsRng {
  fn next_u32(&mut self) -> u32 {
    let mut buf = [0u8; 4];
    self.fill_bytes(&mut buf);
    u32::from_le_bytes(buf)
  }

  fn next_u64(&mut self) -> u64 {
    let mut buf = [0u8; 8];
    self.fill_bytes(&mut buf);
    u64::from_le_bytes(buf)
  }

  fn fill_bytes(&mut self, dest: &mut [u8]) {
    #[expect(
      clippy::expect_used,
      reason = "RngCore::fill_bytes is infallible by trait signature; OS CSPRNG failure is unrecoverable"
    )]
    SysRng.try_fill_bytes(dest).expect("OS CSPRNG failed");
  }

  fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), opaque_ke::rand::Error> {
    const SYS_RNG_ERR: NonZeroU32 =
      NonZeroU32::new(opaque_ke::rand::Error::CUSTOM_START).expect("CUSTOM_START is non-zero");
    SysRng.try_fill_bytes(dest).map_err(|err| {
      let code = err
        .raw_os_error()
        .and_then(|raw| u32::try_from(raw).ok())
        .filter(|&raw| raw < opaque_ke::rand::Error::INTERNAL_START)
        .and_then(NonZeroU32::new)
        .unwrap_or(SYS_RNG_ERR);
      opaque_ke::rand::Error::from(code)
    })
  }
}

impl opaque_ke::rand::CryptoRng for OpaqueOsRng {}

#[cfg(test)]
mod tests {
  use opaque_ke::rand::RngCore;

  use super::OpaqueOsRng;

  #[test]
  fn opaque_os_rng_generates_bytes_and_integers() {
    let mut rng = OpaqueOsRng;

    let mut empty = [];
    rng.fill_bytes(&mut empty);
    rng.try_fill_bytes(&mut empty).unwrap();

    let mut buf_a = [0u8; 32];
    let mut buf_b = [0u8; 32];
    rng.fill_bytes(&mut buf_a);
    rng.try_fill_bytes(&mut buf_b).unwrap();
    assert_ne!(buf_a, [0u8; 32]);
    assert_ne!(buf_b, [0u8; 32]);
    assert_ne!(buf_a, buf_b);

    let a32 = rng.next_u32();
    let b32 = rng.next_u32();
    let a64 = rng.next_u64();
    let b64 = rng.next_u64();
    assert!(a32 != b32 || a64 != b64);
  }
}
