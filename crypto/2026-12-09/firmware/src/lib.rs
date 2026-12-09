pub mod sce_registers;
pub mod sce_keccak;
pub mod sce;
pub mod cpu;
pub mod runner;
pub mod wallet;
pub mod curve;
pub mod mac;
pub mod timing;
use sha2::{Digest, Sha256, Sha512};
use sha3::Keccak256;
use aes::cipher::{BlockEncrypt, KeyInit};

pub fn sha256(input: &[u8]) -> [u8; 32] { Sha256::digest(input).into() }
pub fn sha512(input: &[u8]) -> [u8; 64] { Sha512::digest(input).into() }
pub fn keccak256(input: &[u8]) -> [u8; 32] { Keccak256::digest(input).into() }

pub fn aes128(key: &[u8;16], input: &[u8;16]) -> [u8;16] {
    let cipher = aes::Aes128::new(key.into());
    let mut block = (*input).into();
    cipher.encrypt_block(&mut block);
    block.into()
}
pub fn aes256(key: &[u8;32], input: &[u8;16]) -> [u8;16] {
    let cipher = aes::Aes256::new(key.into());
    let mut block = (*input).into();
    cipher.encrypt_block(&mut block);
    block.into()
}

fn matches_hex(bytes: &[u8], expected: &str) -> bool {
    const HEX: &[u8] = b"0123456789abcdef";
    expected.len() == bytes.len()*2 && bytes.iter().zip(expected.as_bytes().chunks_exact(2))
        .all(|(&b, h)| h == [HEX[(b >> 4) as usize], HEX[(b & 15) as usize]])
}

pub fn hash_kat() -> bool {
    matches_hex(&sha256(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
    && matches_hex(&sha512(b"abc"), "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f")
    && matches_hex(&keccak256(b""), "c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470")
    && matches_hex(&keccak256(b"abc"), "4e03657aea45a94fc7d47ba826c8d667c0d1e6e33a64a036ec44f58fa12d6c45")
}

pub fn aes_kat() -> bool {
    // FIPS 197 public example vectors.
    let input = [0x00,0x11,0x22,0x33,0x44,0x55,0x66,0x77,0x88,0x99,0xaa,0xbb,0xcc,0xdd,0xee,0xff];
    let key128 = core::array::from_fn(|i| i as u8);
    let key256 = core::array::from_fn(|i| i as u8);
    matches_hex(&aes128(&key128, &input), "69c4e0d86a7b0430d8cdb78070b4c55a")
    && matches_hex(&aes256(&key256, &input), "8ea2b7ca516745bfeafc49904b496089")
}

#[cfg(test)]
mod tests {
    #[test] fn hashes() { assert!(super::hash_kat()); }
    #[test] fn aes() { assert!(super::aes_kat()); }
}
