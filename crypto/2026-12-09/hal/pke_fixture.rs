//! Public secp256k1 field fixture. No MMIO, secrets or fallback.
//! (p-1)*(p-2) mod p = 2; exercises reduction, not just small multiplication.
pub const P: [u32; 8] = [0xfffffc2f, 0xfffffffe, 0xffffffff, 0xffffffff,
    0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff];
pub const X: [u32; 8] = [0xfffffc2e, 0xfffffffe, 0xffffffff, 0xffffffff,
    0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff];
pub const Y: [u32; 8] = [0xfffffc2d, 0xfffffffe, 0xffffffff, 0xffffffff,
    0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff];
pub const EXPECTED: [u32; 8] = [2,0,0,0,0,0,0,0];

/// Manufacturer pke_init LE layout: p || d || 2^256.
pub fn parameters() -> [u32; 25] {
    let mut words = [0; 25];
    words[..8].copy_from_slice(&P);
    words[8..16].copy_from_slice(&P);
    words[24] = 1;
    words
}

pub fn check(output: &[u32; 8]) -> bool { output == &EXPECTED }
