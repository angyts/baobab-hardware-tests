//! Public-fixture benchmark timing; no hardware ownership or logging.
pub const WARMUPS: usize = 5;
pub const SAMPLES: usize = 30;
pub const MAX_BATCH: u32 = 65536;

#[derive(Debug, PartialEq, Eq)]
pub enum Error { InvalidBatch, ClockReversed, Resolution, Operation }

#[derive(Debug)]
pub struct Report {
    pub iterations: u32,
    pub raw_ms: [u64; SAMPLES],
    pub median_ms: f64,
    pub p95_ms: f64,
    pub max_ms: f64,
}

pub fn measure<T>(
    batch: u32,
    resolution_ms: u64,
    mut clock: impl FnMut() -> u64,
    mut operation: impl FnMut() -> Result<T, Error>,
) -> Result<Report, Error> {
    if batch == 0 || batch > MAX_BATCH || resolution_ms == 0 {
        return Err(Error::InvalidBatch);
    }
    for _ in 0..WARMUPS {
        for _ in 0..batch { core::hint::black_box(operation()?); }
    }
    let mut raw_ms = [0; SAMPLES];
    for sample in &mut raw_ms {
        let start = clock();
        for _ in 0..batch { core::hint::black_box(operation()?); }
        *sample = clock().checked_sub(start).ok_or(Error::ClockReversed)?;
        if *sample < resolution_ms.saturating_mul(100) {
            return Err(Error::Resolution);
        }
    }
    let mut sorted = raw_ms;
    sorted.sort_unstable();
    let n = batch as f64;
    Ok(Report {
        iterations: batch,
        raw_ms,
        median_ms: (sorted[14] as f64 + sorted[15] as f64) / (2.0 * n),
        p95_ms: sorted[28] as f64 / n,
        max_ms: sorted[29] as f64 / n,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn constant_clock_intervals() {
        let mut t = 0;
        let mut calls = 0;
        let report = measure(10, 1, || { t += 100; t }, || {
            calls += 1;
            Ok(42)
        }).unwrap();
        assert_eq!(calls, 350);
        assert_eq!(report.raw_ms, [100; SAMPLES]);
        assert_eq!(report.median_ms, 10.0);
        assert_eq!(report.p95_ms, 10.0);
        assert_eq!(report.max_ms, 10.0);
    }
    #[test]
    fn rejects_insufficient_resolution() {
        assert_eq!(measure(1, 1, || 0, || Ok(())).unwrap_err(), Error::Resolution);
    }
}
