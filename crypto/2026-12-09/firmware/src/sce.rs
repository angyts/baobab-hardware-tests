//! SCE execution is unavailable until an authorized owner is qualified.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status { Unavailable, Unsupported, Qualified }

pub const WORKLOADS: &[&str] = &[
    "keccak_f1600", "keccak256", "secp256k1_scalar_mul",
    "field_mul", "field_inverse", "scalar_mul", "scalar_inverse",
    "ecdsa_sign", "ecdsa_verify", "ecdsa_recover",
    "sha256", "sha512", "hmac256", "hmac512", "aes128", "aes256",
];

pub fn capabilities(mut emit: impl FnMut(&str, Status)) {
    for &operation in WORKLOADS {
        emit(operation, Status::Unavailable);
    }
}
// No execution API until ownership, completion evidence and KATs are established.
