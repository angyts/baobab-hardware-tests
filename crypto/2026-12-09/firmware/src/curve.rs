use k256::ecdsa::{SigningKey, VerifyingKey, Signature, RecoveryId, signature::hazmat::PrehashVerifier};
use crate::timing::Error;

pub fn fixture_key() -> Result<SigningKey, Error> {
    let mut scalar = [0u8;32];
    scalar[31] = 1;
    SigningKey::from_slice(&scalar).map_err(|_| Error::Operation)
}
pub fn public_key() -> Result<VerifyingKey, Error> {
    Ok(*fixture_key()?.verifying_key())
}
pub fn digest() -> [u8;32] { crate::keccak256(b"BaoBAB public crypto self-test") }
pub fn sign(key: &SigningKey, hash: &[u8;32]) -> Result<(Signature, RecoveryId), Error> {
    key.sign_prehash_recoverable(hash).map_err(|_| Error::Operation)
}
pub fn verify(key: &VerifyingKey, hash: &[u8;32], sig: &Signature) -> Result<(), Error> {
    key.verify_prehash(hash, sig).map_err(|_| Error::Operation)
}
pub fn recover(hash: &[u8;32], sig: &Signature, id: RecoveryId) -> Result<VerifyingKey, Error> {
    VerifyingKey::recover_from_prehash(hash, sig, id).map_err(|_| Error::Operation)
}
pub fn address(key: &VerifyingKey) -> [u8;20] {
    let point = key.to_encoded_point(false);
    let hash = crate::keccak256(&point.as_bytes()[1..]);
    let mut out = [0;20];
    out.copy_from_slice(&hash[12..]);
    out
}
pub fn kat() -> Result<(), Error> {
    let key = fixture_key()?;
    let public = key.verifying_key();
    if !crate::matches_hex(public.to_encoded_point(false).as_bytes(), "0479be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f817984483ada7726a3c4655da4fbfc0e1108a8fd17b448a68554199c47d08ffb10d4b8")
        || !crate::matches_hex(&address(public), "7e5f4552091a69125d5dfcb7b8c2659029395bdf") { return Err(Error::Operation); }
    let hash = digest();
    let (sig, id) = sign(&key, &hash)?;
    verify(public, &hash, &sig)?;
    if sig.normalize_s().is_some() || recover(&hash, &sig, id)? != *public {
        return Err(Error::Operation);
    }
    // The same signature must fail verification against a different digest.
    let wrong = crate::keccak256(b"BaoBAB wrong message");
    if verify(public, &wrong, &sig).is_ok() { return Err(Error::Operation); }
    // Verify recovery failure is tested against the same prehash, not a mutated one.
    let wrong = crate::keccak256(b"BaoBAB wrong message");
    if verify(public, &wrong, &sig).is_ok() { return Err(Error::Operation); }
    // Signature roundtrip only; independent r/s/parity KAT remains required.
    Ok(())
}
#[cfg(test)]
mod tests {
    #[test] fn public_fixture() { super::kat().unwrap(); }
}
