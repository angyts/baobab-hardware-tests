//! Link review only. No startup or IPC registration.
use crate::{vendor_bridge, vendor_ownership::OwnedSce, vendor_preflight};
extern "C" {
    fn baobab_qualify_three_g(stage: *mut u32, status: *mut u32) -> i32;
}
/// Requires independently verified exclusive ownership of all shared SCE resources.
/// Must run once on the owning thread. Retain claims until reboot.
pub unsafe fn qualify_once(owner: &mut OwnedSce) -> bool {
    if !unsafe { vendor_preflight::report_owned_control(owner.ctrl.as_ptr() as *const u32) } {
        log::error!("Vendor qualification blocked by preflight");
        return false;
    }
    if vendor_bridge::init_clock().is_err() { return false; }
    if unsafe { vendor_bridge::bind_owned_pages(
        owner.ram.as_ptr() as usize, owner.pke.as_ptr() as usize,
        owner.sdma.as_ptr() as usize, owner.ctrl.as_ptr() as usize,
        owner.alu.as_ptr() as usize, owner.hash.as_ptr() as usize) }.is_err() {
        return false;
    }
    let (mut stage, mut status) = (0, 0);
    log::info!("Vendor public 3G qualification start");
    let rc = unsafe { baobab_qualify_three_g(&mut stage, &mut status) };
    log::info!("Vendor public 3G qualification rc={} stage={} status={:#x}", rc, stage, status);
    rc == 0
}
