use opaque_ke::CipherSuite;

pub struct OpaqueConf;
impl CipherSuite for OpaqueConf {
    type OprfCs = opaque_ke::Ristretto255;
    type KeGroup = opaque_ke::Ristretto255;
    type KeyExchange = opaque_ke::key_exchange::tripledh::TripleDh;
    type Ksf = opaque_ke::ksf::Identity; // TODO use argon2id
}

pub const OPAQUE_SERVER_IDENTIFIER: &[u8] = b"amadou.grandperrin.fr"; // maybe use something random for future proofness