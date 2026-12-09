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
