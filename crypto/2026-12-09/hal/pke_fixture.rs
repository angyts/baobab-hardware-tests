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

// Public generator and 3G coordinates, LE words.
pub const GX: [u32;8] = [0x16f81798, 0x59f2815b, 0x2dce28d9, 0x029bfcdb, 0xce870b07, 0x55a06295, 0xf9dcbbac, 0x79be667e];
pub const GY: [u32;8] = [0xfb10d4b8, 0x9c47d08f, 0xa6855419, 0xfd17b448, 0x0e1108a8, 0x5da4fbfc, 0x26a3c465, 0x483ada77];
pub const THREE_G_X: [u32;8] = [0xbce036f9, 0x8601f113, 0x836f99b0, 0xb531c845, 0xf89d5229, 0x49344f85, 0x9258c310, 0xf9308a01];
pub const THREE_G_Y: [u32;8] = [0x84b8e672, 0x6cb9fd75, 0x34c2231b, 0x6500a999, 0x2a37f356, 0x0fe337e6, 0x632de814, 0x388f7b0f];
pub const SCALAR: [u32;8] = [3,0,0,0,0,0,0,0];

// PUBLIC ONLY: SHA256("BaoBAB public benchmark fixture 2026-12-09") with bit 255 set.
// Expected coordinates generated independently using Python cryptography/OpenSSL SECP256K1.
pub const FULL_SCALAR: [u32;8] = [0x67df5da4, 0x0bfec43b, 0xcbcb3fd2, 0xc4d12de0, 0x3b795ad2, 0x4f2e7a7e, 0x2c738533, 0x80db5a9d];
pub const FULL_X: [u32;8] = [0x5f275dcb, 0x19063c68, 0xaf6a309d, 0x9b91cee5, 0x777ac138, 0xf69a67dd, 0x9f246de3, 0xa48cbc27];
pub const FULL_Y: [u32;8] = [0xb6d29bb2, 0xc4bb228a, 0x3f187ef0, 0x6e3ac50a, 0x8989c675, 0x4fd4eb57, 0x3c905da0, 0xe473376c];
