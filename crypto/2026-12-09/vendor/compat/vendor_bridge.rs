//! Compile-review bridge only. Do not register or execute vendor operations yet.
use core::ffi::c_char;
use core::sync::atomic::{AtomicBool, Ordering};

#[no_mangle] pub static mut baobab_sce_alu: usize = 0;
#[no_mangle] pub static mut baobab_sce_ctrl: usize = 0;
#[no_mangle] pub static mut baobab_sce_hash: usize = 0;
#[no_mangle] pub static mut baobab_sce_pke: usize = 0;
#[no_mangle] pub static mut baobab_sce_ram: usize = 0;
#[no_mangle] pub static mut baobab_sce_sdma: usize = 0;

static FATAL: AtomicBool = AtomicBool::new(false);

#[no_mangle]
pub extern "C" fn baobab_now_ms() -> u64 {
    // Monotonic review clock only. Hardware bridge remains inactive.
    0
}

#[no_mangle]
pub extern "C" fn baobab_vendor_log_format(_format: *const c_char) {
    // Do not dereference foreign pointers in the compile-review bridge.
    log::info!("Vendor diagnostic callback");
}

#[no_mangle]
pub extern "C" fn baobab_vendor_fatal(stage: u32, status: u32) -> ! {
    FATAL.store(true, Ordering::Release);
    log::error!("Vendor fatal stage={} status={:#x}; execution stopped", stage, status);
    loop { xous::yield_slice(); }
}

/// Compile-review resource binding. Caller must independently establish exclusive
/// ownership, retain all mappings until reboot, and serialize every C call.
/// No MMIO is performed here; this does not authorize hardware execution.
pub(crate) unsafe fn bind_owned_pages(ram: usize, pke: usize, sdma: usize, ctrl: usize, alu: usize, hash: usize) -> Result<(), &'static str> {
    let pages = [ram, pke, sdma, ctrl, alu, hash];
    for (i, &page) in pages.iter().enumerate() {
        if page == 0 || page & 4095 != 0 || page.checked_add(if i == 0 {8192} else {4096}).is_none() {
            return Err("invalid vendor mapping");
        }
        for (j, &other) in pages[..i].iter().enumerate() {
            let end = other + if j == 0 {8192} else {4096};
            if page < end && other < page + 4096 { return Err("overlapping vendor mappings"); }
        }
    }
    if unsafe { baobab_sce_ram } != 0 { return Err("already bound"); }
    unsafe {
        baobab_sce_ram = ram;
        baobab_sce_pke = pke;
        baobab_sce_sdma = sdma;
        baobab_sce_ctrl = ctrl;
        baobab_sce_alu = alu;
        baobab_sce_hash = hash;
    }
    Ok(())
}
