# BaoBAB TRNG smoke test — 2026-12-09

Owner physical UAT, pinned Xous bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9, BaoBAB benchmark implementation 0773b55 and build verification a9879d5. Debug two-process firmware, 452 KiB remaining RRAM per build log. Commands eth trng and eth trng test. Five runs of four 8192-byte batches, 1024 scalar calls per batch. SHA-256 truncated to 64 bits; disposable samples only.

| Run | ms | Ones per batch | Fingerprints in order |
|---|---:|---|---|
| Initial | 670 | 32680,32897,32636,32724 | b7c5c5e8730a6396, a919f765bc002019, a9f29f61c6bc6342, 099c7265fecf7d89 |
| Repeat | 672 | 32759,32634,32804,32913 | 9195e8a7e1008707, dbb1c3c78102822b, 2dfa641350928bd4, cbf603c2266fe5a1 |
| Reconnect 1 | 671 | 32807,32767,32902,32689 | c541776ca1bdafce, c9bde3ae54888905, 26c7c6ea764944cb, 0541a85389b29729 |
| Reconnect 2 | 671 | 32725,32897,32537,32643 | 0815b8115cf05705, 2a032ef286734ca6, e7056752b881af09, 0d52ca28dcc1e69f |
| After display full refresh | 671 | 32736,32776,32878,32905 | dfa62cc1fd9d5149, 0641b8b74d999539, fd1743bbb93191cc, 3096c276546527ac |

Total 163840 bytes, 1310720 bits, 655309 ones (49.9961%), 3355 ms measured, 47.69 KiB/s. All 20 fingerprints distinct; zero consecutive repeated words and zero extreme words reported; maximum observed IPC latency 5 ms in every batch. All five smoke tests passed. Batch durations 164–169 ms. Two serial disconnect/reconnect events observed; full power removal not independently established by logs. Display refresh succeeded before final run. Timing includes IPC, hashing and counters, not raw entropy rate. No raw random samples retained in this report. This is a transcription of benchmark results, not the original serial log.

These tests do not establish entropy quality, independence, unpredictability, or true randomness. Inspect pinned Dabao TRNG implementation and reseeding/conditioning before wallet generation. No production security claims. Future tests: verified cold power cycles, larger sample sets, service failure behavior, bulk IPC throughput, documented health checks. No firmware changes here.
