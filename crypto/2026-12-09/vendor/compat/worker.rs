//! Link review only. No startup or IPC registration.
use crate::{vendor_bridge, vendor_ownership::OwnedSce, vendor_preflight};
extern "C" {
    fn baobab_qualify_full_scalar(stage: *mut u32, status: *mut u32) -> i32;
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
    if rc != 0 { return false; }
    let mut operation = || {
        let (mut stage, mut status) = (0, 0);
        let rc = unsafe { baobab_qualify_full_scalar(&mut stage, &mut status) };
        if rc != 0 {
            log::error!("Vendor full scalar failed rc={} stage={} status={:#x}", rc, stage, status);
            return Err(crate::timing::Error::Operation);
        }
        Ok(())
    };
    log::info!("Vendor full scalar qualification and timing start");
    if operation().is_err() { return false; }
    let batch = match crate::timing::calibrate(1, || vendor_bridge::baobab_now_ms(), &mut operation) {
        Ok(batch) => batch,
        Err(e) => { log::error!("Vendor timing calibration failed: {:?}", e); return false; }
    };
    match crate::timing::measure(batch, 1, || vendor_bridge::baobab_now_ms(), operation) {
        Ok(r) => {
            log::info!("BENCH backend=sce_vendor op=secp256k1_full_scalar_end_to_end batch={} median_ms={} p95_ms={} max_ms={} raw_ms={:?}", r.iterations, r.median_ms, r.p95_ms, r.max_ms, r.raw_ms);
            true
        }
        Err(e) => { log::error!("Vendor timing failed: {:?}", e); false }
    }
}
