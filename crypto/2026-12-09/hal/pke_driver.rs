//! Experimental trusted HAL only. No mapping, reset, or security mode changes.
//! Sequence adapted from Daric SDK pke_curve.c and auth.h.
use utralib::{CSR, utra::pke as reg};
use crate::pke_fixture;
#[derive(Debug)]
pub enum Fault { Busy, Stale, Timeout, Clock, Incorrect, Quarantined }

pub struct Pke<'a> {
    csr: CSR<u32>,
    ram: *mut u32,
    quarantined: bool,
    pub completions: u64,
    _owner: core::marker::PhantomData<&'a mut ()>,
}
impl<'a> Pke<'a> {
    /// Caller must own PKE registers and both SCE RAM pages exclusively,
    /// serialize with ComboHash, and preserve existing boot configuration.
    pub unsafe fn new(regs: *mut u32, ram: *mut u32, _owner: &'a mut ()) -> Self {
        Self { csr: CSR::new(regs), ram, quarantined: false, completions: 0,
            _owner: core::marker::PhantomData }
    }
    fn fence() {
        unsafe { core::arch::asm!("fence iorw, iorw", options(nostack)); }
    }
    fn execute(&mut self, op: u32, now: &mut impl FnMut() -> u64) -> Result<(), Fault> {
        if self.csr.rf(reg::SFR_SRMFSM_MFSM) != 0 { return Err(Fault::Busy); }
        self.csr.wo(reg::SFR_CRFUNC, op);
        self.csr.wo(reg::SFR_FR, 0x1f);
        Self::fence();
        if self.csr.rf(reg::SFR_FR_MFSM_DONE) != 0 { return Err(Fault::Stale); }
        let start = now();
        self.csr.wo(reg::SFR_AR2, 0x5a);
        Self::fence();
        for _ in 0..1_000_000 {
            if now().checked_sub(start).ok_or(Fault::Clock)? >= 1000 {
                log::error!("PKE deadline opcode={:#x} flags={:#x} fsm={:#x}", op, self.csr.r(reg::SFR_FR), self.csr.r(reg::SFR_SRMFSM));
                return Err(Fault::Timeout);
            }
            if self.csr.rf(reg::SFR_FR_MFSM_DONE) != 0 &&
                self.csr.rf(reg::SFR_SRMFSM_MFSM) == 0 {
                Self::fence();
                self.csr.wo(reg::SFR_FR, 0x1f);
                self.completions += 1;
                return Ok(());
            }
        }
        log::error!("PKE timeout opcode={:#x} flags={:#x} fsm={:#x}", op, self.csr.r(reg::SFR_FR), self.csr.r(reg::SFR_SRMFSM));
        Err(Fault::Timeout)
    }
    fn init_modulus(&mut self, now: &mut impl FnMut() -> u64) -> Result<(), Fault> {
            self.csr.wo(reg::SFR_OPTNW, 256);
            self.csr.wo(reg::SFR_OPTEW, 0);
            self.csr.wo(reg::SFR_OPTLTX, 0);
            self.csr.wo(reg::SFR_SEGPTR_PTRID_PCON, 0);
            for (i,w) in pke_fixture::parameters().iter().enumerate() {
                unsafe { self.ram.add(0x800/4+i).write_volatile(*w); }
            }
            self.execute(1, now)?;
        Ok(())
    }
    pub fn qualify_mul(&mut self, mut now: impl FnMut() -> u64) -> Result<(), Fault> {
        if self.quarantined { return Err(Fault::Quarantined); }
        let result = (|| {
            if self.csr.rf(reg::SFR_SRMFSM_MFSM) != 0 { return Err(Fault::Busy); }
            self.init_modulus(&mut now)?;
            for (i,w) in pke_fixture::X.iter().chain(pke_fixture::Y.iter()).enumerate() {
                unsafe { self.ram.add(0xc00/4+i).write_volatile(*w); }
            }
            self.csr.wo(reg::SFR_SEGPTR_PTRID_PIB0, 0);
            self.csr.wo(reg::SFR_SEGPTR_PTRID_PIB1, 8);
            self.csr.wo(reg::SFR_SEGPTR_PTRID_POB, 0);
            self.execute(2, &mut now)?;
            let output = core::array::from_fn(|i| unsafe {
                self.ram.add(0x1400/4+i).read_volatile()
            });
            if !pke_fixture::check(&output) { return Err(Fault::Incorrect); }
            Ok(())
        })();
        if result.is_err() { self.quarantined = true; }
        result
    }
    /// Public fixture: inverse of p-1 is p-1. Reinitialize using the
    /// already qualified field configuration before issuing ECINV.
    pub fn qualify_inv(&mut self, mut now: impl FnMut() -> u64) -> Result<(), Fault> {
        if self.quarantined { return Err(Fault::Quarantined); }
        let result = (|| {
            if self.csr.rf(reg::SFR_SRMFSM_MFSM) != 0 { return Err(Fault::Busy); }
            self.init_modulus(&mut now)?;
            for (i,w) in pke_fixture::X.iter().enumerate() {
                unsafe { self.ram.add(0xc00/4+i).write_volatile(*w); }
            }
            self.csr.wo(reg::SFR_SEGPTR_PTRID_PIB0, 0);
            self.csr.wo(reg::SFR_SEGPTR_PTRID_POB, 0);
            self.execute(8, &mut now)?;
            let start = now();
            let mut ready = false;
            for _ in 0..1_000_000 {
                if now().checked_sub(start).ok_or(Fault::Clock)? >= 1000 {
                    break;
                }
                if self.csr.rf(reg::SFR_SRMFSM_MODINVREADY) != 0 {
                    ready = true;
                    break;
                }
            }
            if !ready { return Err(Fault::Timeout); }
            Self::fence();
            let output: [u32;8] = core::array::from_fn(|i| unsafe {
                self.ram.add(0x1400/4+i).read_volatile()
            });
            if output != pke_fixture::X { return Err(Fault::Incorrect); }
            Ok(())
        })();
        if result.is_err() { self.quarantined = true; }
        result
    }

    // CPU copies public intermediate point words between the same segments
    // used by vendor Ich_TranData. No software elliptic curve arithmetic.
    fn transfer_point(&mut self, dest_word: usize) {
        Self::fence();
        for i in 0..24 {
            unsafe {
                let w = self.ram.add(0x1400/4+i).read_volatile();
                self.ram.add(0xc00/4+dest_word+i).write_volatile(w);
            }
        }
        Self::fence();
    }

    pub fn qualify_scalar(&mut self, now: impl FnMut() -> u64) -> Result<(), Fault> {
        self.scalar_fixture(false, now)
    }
    pub fn qualify_full_scalar(&mut self, now: impl FnMut() -> u64) -> Result<(), Fault> {
        self.scalar_fixture(true, now)
    }
    fn scalar_fixture(&mut self, full: bool, mut now: impl FnMut() -> u64) -> Result<(), Fault> {
        let (scalar, bits, expected_x, expected_y) = if full {
            (pke_fixture::FULL_SCALAR, 256, pke_fixture::FULL_X, pke_fixture::FULL_Y)
        } else {
            (pke_fixture::SCALAR, 2, pke_fixture::THREE_G_X, pke_fixture::THREE_G_Y)
        };
        if self.quarantined { return Err(Fault::Quarantined); }
        let result = (|| {
            if self.csr.rf(reg::SFR_SRMFSM_MFSM) != 0 { return Err(Fault::Busy); }
            // secp256k1 curve coefficient a=0, unlike modular multiply's d=p.
            let mut params = pke_fixture::parameters();
            params[8..16].fill(0);
            self.csr.wo(reg::SFR_OPTNW, 256);
            self.csr.wo(reg::SFR_OPTEW, 0);
            self.csr.wo(reg::SFR_OPTLTX, 0);
            self.csr.wo(reg::SFR_SEGPTR_PTRID_PCON, 0);
            for (i,w) in params.iter().enumerate() {
                unsafe { self.ram.add(0x800/4+i).write_volatile(*w); }
            }
            self.execute(1, &mut now)?;
            self.csr.wo(reg::SFR_OPTEW, bits);
            for (i,w) in scalar.iter().enumerate() {
                unsafe { self.ram.add(0x800/4+i).write_volatile(*w); }
            }
            for (i,w) in pke_fixture::GX.iter().chain(pke_fixture::GY.iter()).enumerate() {
                unsafe { self.ram.add(0xc00/4+i).write_volatile(*w); }
            }
            self.csr.wo(reg::SFR_SEGPTR_PTRID_PKB, 0);
            self.csr.wo(reg::SFR_SEGPTR_PTRID_PIB0, 0);
            self.csr.wo(reg::SFR_SEGPTR_PTRID_POB, 0);
            self.execute(4, &mut now)?;
            self.transfer_point(0);
            self.execute(6, &mut now)?;
            self.transfer_point(24);
            self.csr.wo(reg::SFR_SEGPTR_PTRID_PIB1, 24);
            self.execute(0x0b, &mut now)?;
            self.transfer_point(0);
            self.execute(7, &mut now)?;
            let x: [u32;8] = core::array::from_fn(|i| unsafe {
                self.ram.add(0x1400/4+i).read_volatile()
            });
            let y: [u32;8] = core::array::from_fn(|i| unsafe {
                self.ram.add(0x1400/4+8+i).read_volatile()
            });
            if x != expected_x || y != expected_y {
                return Err(Fault::Incorrect);
            }
            Ok(())
        })();
        if result.is_err() { self.quarantined = true; }
        result
    }

}
