use crate::{self as crypto, timing::{self, Error, Report}};
pub fn run(mut clock: impl FnMut() -> u64, mut emit: impl FnMut(&str, usize, Result<Report, Error>)) -> Result<(), Error> {
    if !crypto::hash_kat() || !crypto::aes_kat() || !crypto::mac::kat() { return Err(Error::Operation); }
    crypto::curve::kat()?;
    crypto::wallet::kat()?;
    macro_rules! bench {
        ($name:expr, $bytes:expr, $batch:expr, $op:expr) => {{
            let result = timing::calibrate(1, &mut clock, || $op)
                .and_then(|batch| timing::measure(batch, 1, &mut clock, || $op));
            emit($name, $bytes, result);
        }};
    }
    let data = [0x5au8;4096];
    for len in [0,3,55,56,63,64,65,256,1024,4096] {
        bench!("sha256", len, 4096, Ok(crypto::sha256(core::hint::black_box(&data[..len]))));
    }
    for len in [0,3,111,112,127,128,129,256,1024,4096] {
        bench!("sha512", len, 4096, Ok(crypto::sha512(core::hint::black_box(&data[..len]))));
    }
    for len in [0,3,135,136,137,256,1024,4096] {
        bench!("keccak256", len, 4096, Ok(crypto::keccak256(core::hint::black_box(&data[..len]))));
    }
    let key = [0x0bu8;20];
    bench!("hmac256", 256, 2048, Ok(crypto::mac::hmac256(core::hint::black_box(&key), &data[..256])));
    bench!("hmac512", 256, 2048, Ok(crypto::mac::hmac512(core::hint::black_box(&key), &data[..256])));
    let block = [0u8;16];
    bench!("aes128", 16, 4096, Ok(crypto::aes128(core::hint::black_box(&[0u8;16]), &block)));
    bench!("aes256", 16, 4096, Ok(crypto::aes256(core::hint::black_box(&[0u8;32]), &block)));
    let signing = crypto::curve::fixture_key()?;
    let public = signing.verifying_key();
    let hash = crypto::curve::digest();
    let (sig,id) = crypto::curve::sign(&signing,&hash)?;
    bench!("public_key", 0, 16, crypto::curve::public_key());
    bench!("ecdsa_sign", 0, 16, crypto::curve::sign(core::hint::black_box(&signing), &hash));
    bench!("ecdsa_verify", 0, 16, crypto::curve::verify(public, core::hint::black_box(&hash), &sig));
    bench!("ecdsa_recover", 0, 16, crypto::curve::recover(core::hint::black_box(&hash), &sig, id));
    bench!("ethereum_address", 0, 4096, Ok(crypto::curve::address(core::hint::black_box(public))));
    let mnemonic = crypto::wallet::mnemonic()?;
    let path = crypto::wallet::path()?;
    bench!("bip39_checksum", 0, 1024, crypto::wallet::mnemonic());
    bench!("bip39_seed", 0, 1, Ok(crypto::wallet::seed(core::hint::black_box(&mnemonic))));
    bench!("pbkdf2_hmac512", 0, 1, Ok(crypto::mac::pbkdf2_seed(core::hint::black_box(crypto::wallet::WORDS.as_bytes()), b"mnemonicTREZOR")));
    bench!("bip32_path", 0, 4, crypto::wallet::derive(core::hint::black_box(&path)));
    Ok(())
}
