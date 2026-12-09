//! Trusted experimental HAL only. Do not call from detached applications.
use crate::{owner_io::MappedIo, sce_registers::ComboHash, service};

/// # Safety
/// Caller must establish exclusive ownership of the SCE RAM page and
/// ComboHash engine, including exclusion of PKE and other overlapping users.
/// Kernel TRNG and global SCE configuration must remain untouched.
/// Mapping success alone is not evidence of hardware ownership.
pub unsafe fn start_exclusive() -> Result<(), xous::Error> {
    let flags = xous::MemoryFlags::R | xous::MemoryFlags::W;
    let regs = xous::syscall::map_memory(
        xous::MemoryAddress::new(0x4002b000), None, 4096, flags)?;
    let ram = match xous::syscall::map_memory(
        xous::MemoryAddress::new(0x40020000), None, 4096, flags) {
        Ok(ram) => ram,
        Err(e) => {
            // Peripheral register mappings may not be unmappable in Xous.
            // Retain the claim until reboot; do not retry startup in this boot.
            log::error!("SCE RAM claim failed; register claim retained until reboot: {:?}", e);
            return Err(e);
        }
    };
    // Construct the owner inside the service thread; no raw pointer is sent
    // between threads. The mappings are retained for the service lifetime.
    let reg_addr = regs.as_ptr() as usize;
    let ram_addr = ram.as_ptr() as usize;
    std::thread::spawn(move || {
        let regs = unsafe { &mut *(reg_addr as *mut [u32;1024]) };
        let ram = unsafe { &mut *(ram_addr as *mut [u32;1024]) };
        let io = unsafe { MappedIo::from_owned_pages(regs, ram) };
        service::serve(ComboHash::new(io));
    });
    Ok(())
}
