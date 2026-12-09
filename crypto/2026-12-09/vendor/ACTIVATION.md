# Manufacturer PKE activation gates

Verified on the Mac: original C source cross-compilation, relocatable runtime linking without Newlib syscall dependencies, and Xous HAL linking with ecc_init, ecc_PointMul, curve_modular_mul and pke_init retained (overlay 9b4d622).

Later changes are not yet build-qualified. Do not flash the link-review executable.

## Activation requirements
- Audit kernel TRNG and other SCE users, including shared control and RAM accesses.
- Use one serialized owner for Keccak and PKE; do not start independent overlapping workers.
- Preserve security mode and kernel TRNG; no global reset.
- Verify all reachable vendor MMIO addresses, RAM bounds, DMA waits and status acknowledgement semantics.
- Verify C-local fault containment, runtime ABI and persistent clock on target.
- Independently verify public fixture coordinates and buffer layout.
- Qualify manufacturer cache workaround and ECC initialization before timing.
- Preserve known-good USB rollback and software baseline.
- Package only after consolidated build and symbol checks pass.

Physical PKE, remaining benchmarks and final firmware packaging are outstanding. Mapping success alone is not exclusive ownership.
