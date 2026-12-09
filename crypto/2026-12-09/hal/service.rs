//! Experimental HAL service; requires exclusive SCE RAM and ComboHash ownership.
use crate::{sce_registers::ComboHash, owner_io::MappedIo, keccak_bench};
pub const SERVER: &str = "_BaoBAB SCE Bench_";

pub fn serve(mut owner: ComboHash<MappedIo<'static>>) {
    let names = xous_names::XousNames::new().expect("names");
    let sid = names.register_name(SERVER, None).expect("SCE benchmark name");
    let timer = ticktimer::Ticktimer::new().expect("timer");
    loop {
        let msg = xous::receive_message(sid).expect("receive");
        if let xous::Message::BlockingScalar(s) = &msg.body {
            let ok = if s.id == 1 && [s.arg1,s.arg2,s.arg3,s.arg4] == [0;4] {
                keccak_bench::run(&mut owner, || timer.elapsed_ms(), |len,result| {
                    log::info!("SCE Keccak bytes={} result={:?}",len,result);
                }).is_ok()
            } else { false };
            let _ = xous::return_scalar(msg.sender, usize::from(ok));
        }
    }
}
