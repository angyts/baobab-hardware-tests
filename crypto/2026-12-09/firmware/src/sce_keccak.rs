//! Public qualification fixtures; no MMIO or software fallback.
//! Expected zero-state permutation lanes from Keccak-f[1600] reference.
pub const ZERO_EXPECTED: [u64;25] = [
    0xf1258f7940e1dde7,0x84d5ccf933c0478a,0xd598261ea65aa9ee,
    0xbd1547306f80494d,0x8b284e056253d057,0xff97a42d7f8e6fd4,
    0x90fee5a0a44647c4,0x8c5bda0cd6192e76,0xad30a6f71b19059c,
    0x30935ab7d08ffc64,0xeb5aa93f2317d635,0xa9a6e6260d712103,
    0x81a57c16dbcf555f,0x43b831cd0347c826,0x01f22f1a11a5569f,
    0x05e5635a21d9ae61,0x64befef28cc970f2,0x613670957bc46611,
    0xb87c5a554fd00ecb,0x8c3ee88a1ccf32c8,0x940c7922ae3a2614,
    0x1841f924a2c509e4,0x16f53526e70465c2,0x75f644e97f30a13b,
    0xeaf1ff7b5ceca249,
];

/// Compare all 200 bytes, using canonical little-endian lane encoding.
/// The caller must independently establish hardware completion and ownership.
pub fn check_zero_output(output: &[u8;200]) -> bool {
    output.chunks_exact(8).zip(ZERO_EXPECTED.iter())
        .all(|(bytes, lane)| bytes == lane.to_le_bytes())
}

#[cfg(test)]
mod tests {
    #[test]
    fn checks_entire_state() {
        let mut output = [0u8;200];
        for (bytes,lane) in output.chunks_exact_mut(8).zip(super::ZERO_EXPECTED.iter()) {
            bytes.copy_from_slice(&lane.to_le_bytes());
        }
        assert!(super::check_zero_output(&output));
        output[199] ^= 1;
        assert!(!super::check_zero_output(&output));
    }
}
