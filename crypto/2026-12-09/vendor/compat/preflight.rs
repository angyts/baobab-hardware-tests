//! Read-only diagnostic; not an authorization to execute PKE.
#[derive(Debug)]
pub struct Snapshot {
    pub mode: u32,
    pub clocks: u32,
    pub busy: u32,
    pub done: u32,
    pub errors: u32,
}
/// Caller must own a valid mapped SCE control page and serialize access.
pub unsafe fn inspect(base: *const u32) -> Snapshot {
    let read = |offset: usize| unsafe { core::ptr::read_volatile(base.add(offset / 4)) };
    Snapshot { mode: read(0), clocks: read(4), busy: read(0x10),
        done: read(0x14), errors: read(0x18) }
}
impl Snapshot {
    pub fn preliminary_ready(&self) -> bool {
        self.mode & 3 == 0 && self.clocks & 5 == 5 &&
            self.busy == 0 && self.errors == 0
    }
}

/// Read-only probe for a separately authorized diagnostic session.
/// The caller must establish that mapping this page does not conflict with
/// the existing SCE owner. Retain the mapping for the service lifetime.
pub unsafe fn report_owned_control(base: *const u32) -> bool {
    if base.is_null() || (base as usize) & 4095 != 0 {
        log::error!("SCE preflight: invalid control mapping");
        return false;
    }
    let s = unsafe { inspect(base) };
    log::info!("SCE preflight mode={:#010x} clocks={:#010x} busy={:#010x} done={:#010x} errors={:#010x}",
        s.mode, s.clocks, s.busy, s.done, s.errors);
    log::info!("SCE preflight SDMA clock={} PKE clock={} preliminary_ready={}",
        s.clocks & 1 != 0, s.clocks & 4 != 0, s.preliminary_ready());
    s.preliminary_ready()
}

/// Diagnostic-only claim. Caller must verify platform ownership before calling.
/// No writable mapping is requested. Retain the claim until reboot.
pub unsafe fn claim_and_report() -> Result<bool, xous::Error> {
    let page = xous::syscall::map_memory(
        xous::MemoryAddress::new(0x40028000), None, 4096,
        xous::MemoryFlags::R)?;
    Ok(unsafe { report_owned_control(page.as_ptr() as *const u32) })
}
