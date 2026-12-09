//! Experimental HAL service; requires exclusive SCE RAM and ComboHash ownership.
use crate::{sce_registers::ComboHash, owner_io::MappedIo, keccak_bench};
pub const SERVER: &str = "_BaoBAB SCE Bench_";

pub fn serve(mut owner: ComboHash<MappedIo<'_>>, mut pke: crate::pke_driver::Pke<'_>) {
    let mut quarantined = false;
    let names = xous_names::XousNames::new().expect("names");
    let sid = names.register_name(SERVER, None).expect("SCE benchmark name");
    let timer = ticktimer::Ticktimer::new().expect("timer");
    loop {
        let msg = xous::receive_message(sid).expect("receive");
        if let xous::Message::BlockingScalar(s) = &msg.body {
            let ok = if !quarantined && s.id == 1 && [s.arg1,s.arg2,s.arg3,s.arg4] == [0;4] {
                let hash_ok = keccak_bench::run(&mut owner, || timer.elapsed_ms(), |len,result| {
                    log::info!("SCE Keccak bytes={} result={:?}",len,result);
                }).is_ok();
                let ok = hash_ok && pke.qualify_mul(|| timer.elapsed_ms()).map_err(|e| log::error!("PKE mul: {:?}", e)).is_ok()
                    && pke.qualify_inv(|| timer.elapsed_ms()).map_err(|e| log::error!("PKE inv: {:?}", e)).is_ok()
                    && pke.qualify_scalar(|| timer.elapsed_ms()).map_err(|e| log::error!("PKE scalar: {:?}", e)).is_ok();
                log::info!("PKE cumulative completions={} suite_pass={}", pke.completions, ok);
                quarantined = !ok;
                ok
            } else { false };
            let _ = xous::return_scalar(msg.sender, usize::from(ok));
        }
    }
}
