//! Experimental HAL service; requires exclusive SCE RAM and ComboHash ownership.
use crate::{sce_registers::ComboHash, owner_io::MappedIo, keccak_bench};
pub const SERVER: &str = "_BaoBAB SCE Bench_";

pub fn serve(mut owner: ComboHash<MappedIo<'_>>, mut pke: crate::pke_driver::Pke<'_>) {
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
                log::info!("SCE suite: Keccak pass={}; PKE qualification next", hash_ok);
                let ok = hash_ok && pke.qualify_mul(|| timer.elapsed_ms()).map_err(|e| log::error!("PKE mul: {:?}", e)).is_ok()
                    && pke.qualify_inv(|| timer.elapsed_ms()).map_err(|e| log::error!("PKE inv: {:?}", e)).is_ok()
                    && pke.qualify_scalar(|| timer.elapsed_ms()).map_err(|e| log::error!("PKE scalar: {:?}", e)).is_ok();
                let ok = ok && pke.qualify_full_scalar(|| timer.elapsed_ms()).map_err(|e| log::error!("PKE full scalar: {:?}", e)).is_ok();
                log::info!("SCE suite: PKE qualification pass={}", ok);
                let ok = ok && benchmark_pke(&mut pke, || timer.elapsed_ms());
                log::info!("PKE cumulative completions={} suite_pass={}", pke.completions, ok);
                quarantined = !ok;
                ok
            } else { false };
            let _ = xous::return_scalar(msg.sender, usize::from(ok));
        }
    }
}

fn benchmark_pke(pke: &mut crate::pke_driver::Pke<'_>, clock: impl FnMut() -> u64) -> bool {
    use crate::timing::{self, Error};
    let clock = core::cell::RefCell::new(clock);
    for label in ["mul", "inv", "scalar_256bit"] {
        log::info!("PKE {} calibration and measurement start", label);
        let before = pke.completions;
        let report = {
            let mut op = || {
                let now = || (clock.borrow_mut())();
                let result = match label {
                    "mul" => pke.qualify_mul(now),
                    "inv" => pke.qualify_inv(now),
                    _ => pke.qualify_full_scalar(now),
                };
                result.map_err(|e| {
                    log::error!("PKE {} operation failed: {:?}", label, e);
                    Error::Operation
                })
            };
            timing::calibrate(1, || (clock.borrow_mut())(), &mut op)
                .and_then(|batch| timing::measure(batch, 1, || (clock.borrow_mut())(), &mut op))
        };
        match report {
            Ok(r) => log::info!(
                "PKE {} workload=init_transfer_compute_check batch={} raw_ms={:?} median_ms={} p95_batch_mean_ms={} max_batch_mean_ms={} ops_per_sec={} completions_including_calibration_warmup={}",
                label, r.iterations, r.raw_ms, r.median_ms, r.p95_ms, r.max_ms,
                1000.0 / r.median_ms, pke.completions - before),
            Err(e) => {
                log::error!("PKE {} benchmark failed: {:?}", label, e);
                return false;
            }
        }
    }
    true
}
