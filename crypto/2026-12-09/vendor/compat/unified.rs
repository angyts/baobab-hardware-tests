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

/// Experimental service entry point. Not called by link-review startup.
/// Caller must establish all activation gates before registration.
pub unsafe fn serve(owner: OwnedSce) {
    let mut dispatcher = unsafe { Unified::new(owner) };
    let names = xous_names::XousNames::new().expect("names");
    let sid = names.register_name(crate::service::SERVER, None).expect("SCE benchmark name");
    log::info!("Unified public SCE benchmark service registered");
    loop {
        let msg = xous::receive_message(sid).expect("receive");
        if let xous::Message::BlockingScalar(s) = &msg.body {
            let ok = unsafe { dispatcher.dispatch(s.id, [s.arg1, s.arg2, s.arg3, s.arg4]) };
            let _ = xous::return_scalar(msg.sender, usize::from(ok));
        }
    }
}

/// Experimental startup entry; caller must establish platform activation gates.
/// Never start alongside the legacy SCE service.
pub unsafe fn start_exclusive() -> Result<(), xous::Error> {
    let owner = unsafe { OwnedSce::acquire()? };
    log::info!("Vendor SCE mappings acquired; explicit public requests only");
    std::thread::spawn(move || unsafe { serve(owner) });
    Ok(())
}
