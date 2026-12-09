use crate::{self as crypto, timing::{self, Error, Report}};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Summary { pub total: usize, pub passed: usize, pub failed: usize }

pub fn run(
    mut clock: impl FnMut() -> u64,
    mut emit: impl FnMut(&str, usize, Result<Report, Error>),
) -> Result<Summary, Error> {
    if !crypto::hash_kat() || !crypto::aes_kat() || !crypto::mac::kat() { return Err(Error::Operation); }
    crypto::curve::kat()?;
    crypto::wallet::kat()?;

    let mut total = 0usize;
    let mut passed = 0usize;
    macro_rules! bench {
        ($name:expr, $bytes:expr, $op:expr) => {{
            total += 1;
            let result = timing::calibrate(1, &mut clock, || $op)
                .and_then(|batch| timing::measure(batch, 1, &mut clock, || $op));
            if result.is_ok() { passed += 1; }
            emit($name, $bytes, result);
        }};
    }
    let data = [0x5au8;4096];
    for len in [0,3,55,56,63,64,65,256,1024,4096] {
        bench!("sha256", len, Ok(crypto::sha256(core::hint::black_box(&data[..len]))));
    }
    for len in [0,3,111,112,127,128,129,256,1024,4096] {
        bench!("sha512", len, Ok(crypto::sha512(core::hint::black_box(&data[..len]))));
    }
    for len in [0,3,135,136,137,256,1024,4096] {
        bench!("keccak256", len, Ok(crypto::keccak256(core::hint::black_box(&data[..len]))));
    }
    let key = [0x0bu8;20];
    bench!("hmac256", 256, Ok(crypto::mac::hmac256(core::hint::black_box(&key), &data[..256])));
    bench!("hmac512", 256, Ok(crypto::mac::hmac512(core::hint::black_box(&key), &data[..256])));
    let block = [0u8;16];
    let k128 = [0u8;16];
    let k256 = [0u8;32];
    bench!("aes128", 16, Ok(crypto::aes128(core::hint::black_box(&k128), &block)));
    bench!("aes256", 16, Ok(crypto::aes256(core::hint::black_box(&k256), &block)));
    let signing = crypto::curve::fixture_key()?;
    let public = signing.verifying_key();
    let hash = crypto::curve::digest();
    let (sig,id) = crypto::curve::sign(&signing,&hash)?;
    bench!("public_key", 0, crypto::curve::public_key());
    bench!("ecdsa_sign", 0, crypto::curve::sign(core::hint::black_box(&signing), &hash));
    bench!("ecdsa_verify", 0, crypto::curve::verify(public, core::hint::black_box(&hash), &sig));
    bench!("ecdsa_recover", 0, crypto::curve::recover(core::hint::black_box(&hash), &sig, id));
    bench!("ethereum_address", 0, Ok(crypto::curve::address(core::hint::black_box(public))));
    let mnemonic = crypto::wallet::mnemonic()?;
    let path = crypto::wallet::path()?;
    bench!("bip39_checksum", 16, crypto::wallet::mnemonic());
    bench!("bip39_seed", 64, Ok(crypto::wallet::seed(core::hint::black_box(&mnemonic))));
    bench!("pbkdf2_hmac512", 64, Ok(crypto::mac::pbkdf2_seed(core::hint::black_box(crypto::wallet::WORDS.as_bytes()), b"mnemonicTREZOR")));
    bench!("bip32_master", 64, crypto::wallet::derive(&"m".parse().map_err(|_| Error::Operation)?));
    bench!("bip32_path", 64, crypto::wallet::derive(core::hint::black_box(&path)));
    Ok(Summary { total, passed, failed: total - passed })
}
