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

/// Stage-specific checks make failures actionable instead of collapsing every
/// curve invariant into one opaque Operation error.
pub fn check_public_key() -> Result<(), Error> {
    let public = fixture_key()?.verifying_key().to_encoded_point(false);
    if crate::matches_hex(public.as_bytes(), "0479be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f817984483ada7726a3c4655da4fbfc0e1108a8fd17b448a68554199c47d08ffb10d4b8") {
        Ok(())
    } else { Err(Error::Operation) }
}
pub fn check_address() -> Result<(), Error> {
    if crate::matches_hex(&address(&fixture_key()?.verifying_key()), "7e5f4552091a69125d5dfcb7b8c2659029395bdf") {
        Ok(())
    } else { Err(Error::Operation) }
}
pub fn check_sign_verify() -> Result<(Signature, RecoveryId), Error> {
    let key = fixture_key()?;
    let hash = digest();
    let (sig, id) = sign(&key, &hash)?;
    verify(key.verifying_key(), &hash, &sig)?;
    if sig.normalize_s().is_some() { return Err(Error::Operation); }
    Ok((sig,id))
}
pub fn check_recovery(sig: &Signature, id: RecoveryId) -> Result<(), Error> {
    let key = fixture_key()?;
    if recover(&digest(), sig, id)? == *key.verifying_key() { Ok(()) }
    else { Err(Error::Operation) }
}
pub fn check_wrong_message(sig: &Signature) -> Result<(), Error> {
    let key = fixture_key()?;
    let wrong = crate::keccak256(b"BaoBAB wrong message");
    if verify(key.verifying_key(), &wrong, sig).is_err() { Ok(()) }
    else { Err(Error::Operation) }
}
pub fn kat() -> Result<(), Error> {
    check_public_key()?;
    check_address()?;
    let (sig,id) = check_sign_verify()?;
    check_recovery(&sig,id)?;
    check_wrong_message(&sig)?;
    Ok(())
}
#[cfg(test)]
mod tests {
    #[test] fn public_key_vector() { super::check_public_key().unwrap(); }
    #[test] fn ethereum_address_vector() { super::check_address().unwrap(); }
    #[test] fn signing_and_verification() { super::check_sign_verify().unwrap(); }
    #[test] fn recovery_matches_public_key() {
        let (sig,id)=super::check_sign_verify().unwrap();
        super::check_recovery(&sig,id).unwrap();
    }
    #[test] fn wrong_message_is_rejected() {
        let (sig,_)=super::check_sign_verify().unwrap();
        super::check_wrong_message(&sig).unwrap();
    }
    #[test] fn complete_curve_fixture() { super::kat().unwrap(); }
}
