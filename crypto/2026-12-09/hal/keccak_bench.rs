//! HAL-side execution entry point; resource acquisition remains the HAL's responsibility.
use crate::sce_keccak::{self, Fault};
use crate::sce_registers::{ComboHash, OwnerIo};
use crate::timing::{self, Error, Report};

pub fn run<I: OwnerIo>(
    owner: &mut ComboHash<I>,
    mut clock: impl FnMut() -> u64,
    mut emit: impl FnMut(usize, Result<Report, Error>),
) -> Result<(), Fault> {
    sce_keccak::qualify(|state| sce_keccak::permute_public(owner, state, &mut clock))
        .map_err(|e| match e {
            sce_keccak::QualificationError::Transport(f) => f,
            _ => Fault::Hardware,
        })?;
    let data = [0x5au8;4096];
    // Separate clock closures use interior mutability to share the HAL timer.
    let clock = core::cell::RefCell::new(clock);
    let mut failed = false;
    for len in [0,3,135,136,137,256,1024,4096] {
        let mut op = || sce_keccak::keccak_public(
            core::hint::black_box(&data[..len]),
            |state| sce_keccak::permute_public(owner,state,|| (clock.borrow_mut())()),
        ).map_err(|_| Error::Operation);
        let result = timing::calibrate(1, || (clock.borrow_mut())(), &mut op)
            .and_then(|n| timing::measure(n,1,|| (clock.borrow_mut())(), &mut op));
        let hardware_failed = matches!(&result, Err(Error::Operation));
        failed |= result.is_err();
        emit(len,result);
        if hardware_failed { return Err(Fault::Hardware); }
    }
    if failed { Err(Fault::Hardware) } else { Ok(()) }
}
