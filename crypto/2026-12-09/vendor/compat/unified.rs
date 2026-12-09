//! Inactive integration review. No IPC registration or startup.
use crate::{vendor_ownership::OwnedSce, vendor_worker, owner_io::MappedIo, sce_registers::ComboHash, keccak_bench};
pub struct Unified { owner: OwnedSce, quarantined: bool, pke_attempted: bool }
impl Unified {
    /// Caller must verify platform ownership and all vendor activation gates.
    pub unsafe fn new(owner: OwnedSce) -> Self {
        Self { owner, quarantined: false, pke_attempted: false }
    }
    pub unsafe fn dispatch(&mut self, opcode: usize, args: [usize;4]) -> bool {
        if self.quarantined || args != [0;4] { return false; }
        let ok = match opcode {
            1 => {
                let timer = match ticktimer::Ticktimer::new() { Ok(t) => t, Err(_) => return false };
                let io = unsafe { MappedIo::from_owned_pages(self.owner.hash.as_ptr() as *mut u32, self.owner.ram.as_ptr() as *mut u32) };
                keccak_bench::run(&mut ComboHash::new(io), || timer.elapsed_ms(), |len, result| {
                    log::info!("SCE Keccak bytes={} result={:?}", len, result);
                }).is_ok()
            }
            2 if !self.pke_attempted => {
                self.pke_attempted = true;
                unsafe { vendor_worker::qualify_once(&mut self.owner) }
            }
            _ => return false,
        };
        self.quarantined = !ok;
        ok
    }
}
