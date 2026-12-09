//! CPU ISA backend. Enable only after verifying target ISA and user-mode support.
#[cfg(all(target_arch="riscv32", target_os="xous", feature="cpu-aes"))]
use crate::timing::{Error, Report};
pub const AES_COMPILED: bool = cfg!(all(target_arch="riscv32", target_os="xous", feature="cpu-aes"));

#[cfg(all(target_arch="riscv32", target_os="xous", feature="cpu-aes"))]
pub fn run(mut clock: impl FnMut()->u64, mut emit: impl FnMut(&str, usize, Result<Report,Error>)) -> Result<(),Error> {
    use xous_aes::cipher::{BlockEncrypt, KeyInit};
    use crate::timing;
    let key128: [u8;16] = core::array::from_fn(|i| i as u8);
    let key256: [u8;32] = core::array::from_fn(|i| i as u8);
    let input = [0x00,0x11,0x22,0x33,0x44,0x55,0x66,0x77,0x88,0x99,0xaa,0xbb,0xcc,0xdd,0xee,0xff];
    let op128 = || {
        let cipher = xous_aes::Aes128::new(core::hint::black_box(&key128).into());
        let mut block = input.into();
        cipher.encrypt_block(&mut block);
        Ok::<[u8;16],Error>(block.into())
    };
    let op256 = || {
        let cipher = xous_aes::Aes256::new(core::hint::black_box(&key256).into());
        let mut block = input.into();
        cipher.encrypt_block(&mut block);
        Ok::<[u8;16],Error>(block.into())
    };
    if !crate::matches_hex(&op128()?, "69c4e0d86a7b0430d8cdb78070b4c55a") ||
       !crate::matches_hex(&op256()?, "8ea2b7ca516745bfeafc49904b496089") {
        return Err(Error::Operation);
    }
    emit("cpu_aes128",16,timing::calibrate(1,&mut clock,op128).and_then(|n|timing::measure(n,1,&mut clock,op128)));
    emit("cpu_aes256",16,timing::calibrate(1,&mut clock,op256).and_then(|n|timing::measure(n,1,&mut clock,op256)));
    Ok(())
}
// SHA ISA support is unverified. No CPU SHA, Keccak or ECC fallback.
