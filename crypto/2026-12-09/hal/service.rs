//! Experimental HAL service; requires exclusive SCE RAM and ComboHash ownership.
use crate::{sce_registers::ComboHash, owner_io::MappedIo, keccak_bench};
pub const SERVER: &str = "_BaoBAB SCE Bench_";

pub fn serve(mut owner: ComboHash<MappedIo<'_>>) {
    let mut quarantined = false;
    let names = xous_names::XousNames::new().expect("names");
    let sid = names.register_name(SERVER, None).expect("SCE benchmark name");
    log::info!("SCE service registered");
    let timer = ticktimer::Ticktimer::new().expect("timer");
    loop {
        let msg = xous::receive_message(sid).expect("receive");
        if let xous::Message::BlockingScalar(s) = &msg.body {
            let ok = if !quarantined && s.id == 1 && [s.arg1,s.arg2,s.arg3,s.arg4] == [0;4] {
                log::info!("SCE suite: Keccak qualification and timing start");
                let hash_ok = keccak_bench::run(&mut owner, || timer.elapsed_ms(), |len,result| {
                    log::info!("SCE Keccak bytes={} result={:?}",len,result);
                }).is_ok();
                let ok = hash_ok;
                log::info!("SCE Keccak pass={}; PKE disabled pending ECINIT timeout investigation", ok);
                quarantined = !ok;
                ok
            } else { false };
            let _ = xous::return_scalar(msg.sender, usize::from(ok));
        }
    }
}
