#[cfg(target_os = "xous")]
fn main() {
    use baobab_crypto_bench::{runner, cpu, timing::{Report, Error}};
    log_server::init_wait().expect("log service");
    log::set_max_level(log::LevelFilter::Info);
    let names = xous_names::XousNames::new().expect("names");
    let sid = names.register_name("_BaoBAB Crypto Bench_", None).expect("register");
    let timer = ticktimer::Ticktimer::new().expect("timer");
    fn emit(backend: &str, op: &str, bytes: usize, result: Result<Report, Error>) {
        match result {
            Ok(r) => log::info!("BENCH backend={} op={} bytes={} batch={} median_ms={} p95_ms={} max_ms={} raw_ms={:?}", backend,op,bytes,r.iterations,r.median_ms,r.p95_ms,r.max_ms,r.raw_ms),
            Err(e) => log::warn!("BENCH backend={} op={} error={:?}",backend,op,e),
        }
    }
    log::info!("Crypto benchmark ready; no automatic tests");
    loop {
        let msg = xous::receive_message(sid).expect("receive");
        if let xous::Message::BlockingScalar(s) = &msg.body {
            let reply = if [s.arg1,s.arg2,s.arg3,s.arg4] != [0;4] { 0 } else {
                match s.id {
                    0 => {
                        log::info!("CPU AES compiled={}",cpu::AES_COMPILED);
                        log::info!("SCE Keccak: experimental HAL; current qualification requires explicit benchmark request");
                        log::warn!("SCE PKE: explicit public qualification requires vendor-enabled HAL; other SCE algorithms not qualified");
                        1
                    }
                    1 => {
                        let result = runner::run(||timer.elapsed_ms(), |op,bytes,r|emit("software",op,bytes,r));
                        match result {
                            Ok(summary) => {
                                log::info!("BENCH SUMMARY backend=software total={} passed={} failed={}",summary.total,summary.passed,summary.failed);
                                if summary.failed == 0 { 1 } else { 0 }
                            }
                            Err(error) => { log::warn!("Software correctness preflight failed: {:?}",error); 0 }
                        }
                    }
                    2 => {
                        #[cfg(all(target_arch="riscv32",feature="cpu-aes"))]
                        { if cpu::run(||timer.elapsed_ms(),|op,bytes,r|emit("cpu",op,bytes,r)).is_ok() {1} else {0} }
                        #[cfg(not(all(target_arch="riscv32",feature="cpu-aes")))]
                        { log::warn!("CPU AES unavailable"); 0 }
                    }
                    3 | 4 => {
                        match names.request_connection("_BaoBAB SCE Bench_") {
                            Ok(cid) => match xous::send_message(cid, xous::Message::new_blocking_scalar(if s.id == 3 { 1 } else { 2 },0,0,0,0)) {
                                Ok(xous::Result::Scalar1(1)) => 1,
                                other => { log::warn!("SCE HAL benchmark failed: {:?}",other); 0 }
                            },
                            Err(_) => { log::warn!("SCE HAL unavailable; no fallback"); 0 }
                        }
                    }
                    _ => 0
                }
            };
            let _ = xous::return_scalar(msg.sender,reply);
        }
    }
}
#[cfg(not(target_os = "xous"))]
fn main() {
    eprintln!("Host build: use cargo test; physical timing requires Xous");
}
