use opaque_ke::CipherSuite;

#[cfg(debug_assertions)]
type ConcreteKsf = opaque_ke::ksf::Identity;
#[cfg(not(debug_assertions))]
type ConcreteKsf = argon2::Argon2<'static>;

pub struct OpaqueConf;
impl CipherSuite for OpaqueConf {
  type OprfCs = opaque_ke::Ristretto255;
  type KeyExchange = opaque_ke::TripleDh<opaque_ke::Ristretto255, sha2::Sha512>;
  type Ksf = ConcreteKsf;
}
