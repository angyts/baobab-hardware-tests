use crate::timing::Error;
use bip32::{XPrv, DerivationPath};
use bip39::{Mnemonic, Language};

pub const WORDS: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
pub const SEED: [u8;16] = [0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15];

pub fn mnemonic() -> Result<Mnemonic, Error> {
    Mnemonic::parse_in(Language::English, WORDS).map_err(|_| Error::Operation)
}
pub fn seed(m: &Mnemonic) -> [u8;64] { m.to_seed("TREZOR") }
pub fn path() -> Result<DerivationPath, Error> {
    "m/0'/1/2'/2/1000000000".parse().map_err(|_| Error::Operation)
}
pub fn derive(path: &DerivationPath) -> Result<XPrv, Error> {
    XPrv::derive_from_path(SEED, path).map_err(|_| Error::Operation)
}
pub fn kat() -> Result<(), Error> {
    let m = mnemonic()?;
    if m.to_entropy() != [0u8;16] || !crate::matches_hex(&seed(&m), "c55257c360c07c72029aebc1b53c05ed0362ada38ead3e3e9efa3708e53495531f09a6987599d18264c1e1c92f2cf141630c7a3c4ab7c81b2f001698e7463b04") {
        return Err(Error::Operation);
    }
    let root = XPrv::new(SEED).map_err(|_| Error::Operation)?;
    if !crate::matches_hex(root.private_key().to_bytes().as_ref(), "e8f32e723decf4051aefac8e2c93c9c5b214313817cdb01a1494b917c8436b35") {
        return Err(Error::Operation);
    }
    // Child path independent expected output still required.
    derive(&path()?)?;
    Ok(())
}
#[cfg(test)]
mod tests {
    #[test] fn public_vectors() { super::kat().unwrap(); }
}
