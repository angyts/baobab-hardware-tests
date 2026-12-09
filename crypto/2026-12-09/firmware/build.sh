#!/usr/bin/env bash
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REV=ce9a96e16c18aaff69a3a17635c177c3e4026df6
TARGET=riscv32imac-unknown-xous-elf
: "${ROLLBACK_DIR:?Set ROLLBACK_DIR to verified installed firmware backup}"
for f in apps.uf2 xous.uf2 loader.uf2; do test -s "$ROLLBACK_DIR/$f"; done
ROLLBACK_DIR="$(cd "$ROLLBACK_DIR" && pwd)"
WORK="$(mktemp -d "${TMPDIR:-/tmp}/baobab-crypto.XXXXXX")"
echo "Independent build directory: $WORK"
BAOBAB_DIR="${BAOBAB_DIR:-$HOME/Documents/Code/BaoBAB}"
BAOBAB_REV="$(git -C "$BAOBAB_DIR" rev-parse origin/main)"
USB_PATCH="$WORK/usb-baseline.py"
git -C "$BAOBAB_DIR" show "$BAOBAB_REV:firmware/patches/xous-usb-baseline/apply.py" > "$USB_PATCH"
echo "BaoBAB USB baseline source: $BAOBAB_REV"
git clone https://github.com/betrusted-io/xous-core "$WORK/xous"
git -C "$WORK/xous" checkout --detach "$REV"
X="$WORK/xous"
# Stage SCE before the console overlay dirties the independent checkout.
if [[ "${ENABLE_VENDOR_SCE:-0}" == 1 ]]; then
    if [[ "${ENABLE_EXPERIMENTAL_SCE:-0}" == 1 || "${HAL_COMPILE_REVIEW:-0}" == 1 || "${VENDOR_LINK_REVIEW:-0}" == 1 ]]; then
        echo "Select exactly one SCE build mode"; exit 1
    fi
    test "${ACK_UNQUALIFIED_HARDWARE:-0}" = 1 || { echo "Explicit experimental acknowledgement required"; exit 1; }
    D="$WORK/vendor-runtime"
    bash "$HERE/../vendor/compat/build-review.sh" "$D"
    python3 "$HERE/../hal/apply.py" "$X" --enable-vendor-sce --acknowledge-unqualified-hardware
elif [[ "${ENABLE_EXPERIMENTAL_SCE:-0}" == 1 ]]; then
    if [[ "${HAL_COMPILE_REVIEW:-0}" == 1 ]]; then
        echo "Choose either activated HAL build or compile-only review"; exit 1
    fi
    python3 "$HERE/../hal/apply.py" "$X" --enable-experimental-sce
fi
if [[ "${ENABLE_EXPERIMENTAL_SCE:-0}" == 1 || "${ENABLE_VENDOR_SCE:-0}" == 1 ]]; then
    python3 "$HERE/console-overlay.py" "$X" --with-sce
else
    python3 "$HERE/console-overlay.py" "$X"
fi
python3 "$USB_PATCH" "$X"
python3 "$USB_PATCH" "$X" --verify
# Compile-only HAL review in a separate clean checkout; never publish this
# as an SCE-enabled candidate. Startup is intentionally not activated.
if [[ "${HAL_COMPILE_REVIEW:-0}" == 1 ]]; then
    H="$WORK/hal-review"
    git -C "$X" worktree add --detach "$H" "$REV"
    python3 "$HERE/../hal/apply.py" "$H"
    (cd "$H" && cargo xtask install-toolkit && cargo check --release --target "$TARGET" -p bao1x-hal-service --features board-dabao,utralib/std)
    echo "HAL compile review complete; no firmware packaged or flashed."
    exit 0
fi
# Full vendor link review remains isolated from hardware activation and packaging.
if [[ "${VENDOR_LINK_REVIEW:-0}" == 1 ]]; then
    if [[ "${ENABLE_EXPERIMENTAL_SCE:-0}" == 1 ]]; then
        echo "Vendor review cannot enable experimental SCE startup"; exit 1
    fi
    H="$WORK/vendor-hal-review"
    D="$WORK/vendor-runtime"
    git -C "$X" worktree add --detach "$H" "$REV"
    bash "$HERE/../vendor/compat/build-review.sh" "$D"
    python3 "$HERE/../hal/apply.py" "$H" --vendor-link-review
    (cd "$H" && cargo xtask install-toolkit && cargo rustc --release --target "$TARGET" -p bao1x-hal-service --bin bao1x-hal-service --features board-dabao,utralib/std -- -L "native=$D")
    ELF="$H/target/$TARGET/release/bao1x-hal-service"
    test -s "$ELF"
    for symbol in baobab_qualify_three_g bn_mult_mod_EX ecc_init ecc_PointMul; do
        /usr/bin/nm "$ELF" | grep -E "[[:space:]]T[[:space:]]${symbol}$"
    done
    echo "Vendor link review complete; no hardware activation or firmware packaging."
    exit 0
fi
unset CARGO_TARGET_DIR
(cd "$X" && cargo xtask install-toolkit)
(cd "$HERE" && CARGO_TARGET_DIR="$WORK/bench-target" cargo test)
FEATURES=()
if [[ "${ENABLE_CPU_AES:-0}" == 1 ]]; then FEATURES+=(--features cpu-aes); fi
(cd "$HERE" && CARGO_TARGET_DIR="$WORK/bench-target" cargo build --release --target "$TARGET" "${FEATURES[@]}")
ELF="$WORK/bench-target/$TARGET/release/baobab-crypto-bench"
test -s "$ELF"
(cd "$X"
 if [[ "${ENABLE_VENDOR_SCE:-0}" == 1 ]]; then
   export CARGO_TARGET_RISCV32IMAC_UNKNOWN_XOUS_ELF_RUSTFLAGS="${CARGO_TARGET_RISCV32IMAC_UNKNOWN_XOUS_ELF_RUSTFLAGS:-} -L native=$D"
 fi
 if ! cargo xtask dabao dabao-console --no-timestamp; then
   A="$X/target/$TARGET/release/build/SVD_PATH"
   B="$X/target/$TARGET/release/build/utralib/SVD_PATH"
   if [[ ! -f "$A" && -f "$B" ]]; then
     cp "$B" "$A"
     cargo xtask dabao dabao-console --no-timestamp
   else
     exit 1
   fi
 fi
)
REL="$X/target/$TARGET/release"
if [[ "${ENABLE_EXPERIMENTAL_SCE:-0}" == 1 || "${ENABLE_VENDOR_SCE:-0}" == 1 ]]; then
    test -s "$REL/bao1x-hal-service"
    python3 "$USB_PATCH" "$X" --verify
    echo "Experimental HAL built; image compatibility and inventory review required."
    echo "Build directory: $WORK"
    echo "No flashable candidate published by this gate."
    if [[ "${ENABLE_VENDOR_SCE:-0}" != 1 || "${PACKAGE_VENDOR_REVIEW:-0}" != 1 ]]; then exit 0; fi
    echo "Packaging review artifacts only; NOT approved for flashing."
fi
test -s "$REL/dabao-console"
# Conservative compatibility gate: do not publish if the matching images differ.
if [[ "${ENABLE_VENDOR_SCE:-0}" == 1 ]]; then
    OUT="$WORK/vendor-package-review"
    for f in xous.uf2 loader.uf2; do test -s "$REL/$f"; done
else
    for f in xous.uf2 loader.uf2; do
        cmp "$ROLLBACK_DIR/$f" "$REL/$f" || { echo "Compatibility review required: $f differs"; exit 1; }
    done
    OUT="$WORK/candidate"
fi
mkdir "$OUT"
(cd "$X"
 cargo run --package xous-tools --bin xous-create-detached-app --features bao1x -- "$OUT/app-presign.img" --inif "$REL/dabao-console" --inif "$ELF" --detached-offset 0x260000 | tee "$OUT/inventory.txt"
 grep -F 'PID 1: dabao-console' "$OUT/inventory.txt"
 grep -F 'PID 2: baobab-crypto-bench' "$OUT/inventory.txt"
 test "$(grep -c 'PID [0-9]*:' "$OUT/inventory.txt")" -eq 2
 cargo run --package xous-tools --bin xous-sign-image -- --kernel-image "$OUT/app-presign.img" --kernel-key devkey/dev.key --kernel-output "$OUT/apps.img" --min-xous-ver v0.9.8-791 --sig-length 768 --with-jump --bao1x --function-code app
)
python3 - "$OUT/apps.uf2" <<'PY'
import struct, sys
from pathlib import Path
data = Path(sys.argv[1]).read_bytes()
if not data or len(data)%512: raise SystemExit("Invalid UF2 length")
end = 0
for i in range(0,len(data),512):
    a,b,flags,addr,size,num,total,family = struct.unpack_from("<8I",data,i)
    if (a,b)!=(0x0a324655,0x9e5d5157) or struct.unpack_from("<I",data,i+508)[0]!=0x0ab16f30:
        raise SystemExit("Invalid UF2 magic")
    if not (0<size<=476 and 0x602ffd00<=addr and addr+size<=0x603da000):
        raise SystemExit("Outside app partition")
    end=max(end,addr+size)
print("RRAM remaining KiB:",(0x603da000-end)/1024)
PY
cp "$ELF" "$OUT/"
cp "$HERE/Cargo.lock" "$OUT/"
{ git -C "$HERE" rev-parse HEAD; echo "Xous $REV"; rustc -Vv; echo "CPU AES ${ENABLE_CPU_AES:-0}"; } > "$OUT/BUILD-INFO.txt"
(cd "$OUT" && shasum -a 256 apps.uf2 baobab-crypto-bench Cargo.lock > SHA256SUMS.txt && shasum -a 256 -c SHA256SUMS.txt)
if [[ "${ENABLE_VENDOR_SCE:-0}" == 1 ]]; then
    cp "$REL/xous.uf2" "$REL/loader.uf2" "$OUT/"
    (cd "$OUT" && shasum -a 256 apps.uf2 xous.uf2 loader.uf2 baobab-crypto-bench Cargo.lock > SHA256SUMS.txt && shasum -a 256 -c SHA256SUMS.txt)
    echo "NOT APPROVED FOR FLASHING: hardware ownership and image compatibility review pending." > "$OUT/NOT-APPROVED.txt"
    echo "Vendor package review: $OUT"
else
    echo "Candidate $OUT/apps.uf2; review before flashing. No flash performed."
fi
