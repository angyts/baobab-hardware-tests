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
    match ticktimer::Ticktimer::new() {
        Ok(timer) => timer.elapsed_ms(),
        Err(_) => baobab_vendor_fatal(6, 0),
    }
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
