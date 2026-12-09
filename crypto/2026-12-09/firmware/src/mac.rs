use hmac::{Hmac, Mac};
use sha2::{Sha256, Sha512};

pub fn hmac256(key: &[u8], data: &[u8]) -> [u8;32] {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("HMAC accepts any key length");
    mac.update(data);
    mac.finalize().into_bytes().into()
}
pub fn hmac512(key: &[u8], data: &[u8]) -> [u8;64] {
    let mut mac = Hmac::<Sha512>::new_from_slice(key).expect("HMAC accepts any key length");
    mac.update(data);
    mac.finalize().into_bytes().into()
}
pub fn pbkdf2_seed(password: &[u8], salt: &[u8]) -> [u8;64] {
    let mut out = [0;64];
    pbkdf2::pbkdf2_hmac::<Sha512>(password, salt, 2048, &mut out);
    out
}
pub fn kat() -> bool {
    let key = [0x0b;20];
    super::matches_hex(&hmac256(&key, b"Hi There"), "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7")
    && super::matches_hex(&hmac512(&key, b"Hi There"), "87aa7cdea5ef619d4ff0b4241a1d6cb02379f4e2ce4ec2787ad0b30545e17cdedaa833b7d6b8a702038b274eaea3f4e4be9d914eeb61f1702e696c203a126854")
    && super::matches_hex(&pbkdf2_seed(b"abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about", b"mnemonicTREZOR"), "c55257c360c07c72029aebc1b53c05ed0362ada38ead3e3e9efa3708e53495531f09a6987599d18264c1e1c92f2cf141630c7a3c4ab7c81b2f001698e7463b04")
}
#[cfg(test)]
mod tests {
    #[test] fn public_vectors() { assert!(super::kat()); }
}
