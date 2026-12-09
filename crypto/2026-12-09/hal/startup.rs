//! Trusted experimental HAL only. Do not call from detached applications.
use crate::{owner_io::MappedIo, sce_registers::ComboHash, service};

/// # Safety
/// Caller must establish exclusive ownership of both SCE RAM pages and
/// ComboHash/PKE engines, excluding all overlapping users.
/// Kernel TRNG and global SCE configuration must remain untouched.
/// Mapping success alone is not evidence of hardware ownership.
pub unsafe fn start_exclusive() -> Result<(), xous::Error> {
    let flags = xous::MemoryFlags::R | xous::MemoryFlags::W;
    log::info!("SCE startup: claiming ComboHash registers");
    let regs = xous::syscall::map_memory(
        xous::MemoryAddress::new(0x4002b000), None, 4096, flags)?;
    log::info!("SCE startup: claiming PKE registers");
    let pke_regs = xous::syscall::map_memory(
        xous::MemoryAddress::new(0x4002c000), None, 4096, flags)?;
    log::info!("SCE startup: claiming contiguous RAM");
    let ram = match xous::syscall::map_memory(
        xous::MemoryAddress::new(0x40020000), None, 8192, flags) {
        Ok(ram) => ram,
        Err(e) => {
            // Peripheral register mappings may not be unmappable in Xous.
            // Retain the claim until reboot; do not retry startup in this boot.
            log::error!("SCE RAM claim failed; register claims retained until reboot: {:?}", e);
            return Err(e);
        }
    };
    // Construct the owner inside the service thread; no raw pointer is sent
    // between threads. The mappings are retained for the service lifetime.
    let reg_addr = regs.as_ptr() as usize;
    let ram_addr = ram.as_ptr() as usize;
    let pke_addr = pke_regs.as_ptr() as usize;
    log::info!("SCE startup: all mappings acquired; spawning service");
    std::thread::spawn(move || {
        // Device memory is accessed through raw volatile pointers, never Rust
        // references to shared RAM. Both adapters stay in this one service thread.
        let mut token = ();
        let io = unsafe { MappedIo::from_owned_pages(reg_addr as *mut u32, ram_addr as *mut u32) };
        let pke = unsafe { crate::pke_driver::Pke::new(pke_addr as *mut u32, ram_addr as *mut u32, &mut token) };
        service::serve(ComboHash::new(io), pke);
    });
    Ok(())
}
