use opaque_ke::*;

#[cfg(debug_assertions)]
type ConcreteKsf = ksf::Identity;
#[cfg(not(debug_assertions))]
type ConcreteKsf = argon2::Argon2<'static>;

pub struct OpaqueConf;
impl CipherSuite for OpaqueConf {
  type OprfCs = opaque_ke::Ristretto255;
  type KeGroup = opaque_ke::Ristretto255;
  type KeyExchange = opaque_ke::key_exchange::tripledh::TripleDh;
  type Ksf = ConcreteKsf;
}
