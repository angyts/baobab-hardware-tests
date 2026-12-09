//! Review-only resource acquisition. Never call without platform ownership audit.
pub struct OwnedSce {
    pub ram: xous::MemoryRange,
    pub pke: xous::MemoryRange,
    pub sdma: xous::MemoryRange,
    pub ctrl: xous::MemoryRange,
    pub alu: xous::MemoryRange,
    pub hash: xous::MemoryRange,
}
impl OwnedSce {
    /// Caller must exclude all competing SCE users, including kernel users.
    /// Partial claims are retained until reboot; no retry on failure.
    pub unsafe fn acquire() -> Result<Self, xous::Error> {
        let map = |address, size| {
            log::info!("Vendor SCE claim address={:#x} size={}", address, size);
            xous::syscall::map_memory(xous::MemoryAddress::new(address), None, size,
                xous::MemoryFlags::R | xous::MemoryFlags::W)
        };
        Ok(Self {
            ram: map(0x40020000, 8192)?,
            pke: map(0x4002c000, 4096)?,
            sdma: map(0x40029000, 4096)?,
            ctrl: map(0x40028000, 4096)?,
            alu: map(0x4002f000, 4096)?,
            hash: map(0x4002b000, 4096)?,
        })
    }
}
