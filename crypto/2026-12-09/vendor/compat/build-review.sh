#!/usr/bin/env bash
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
OUT="${1:?Specify a new output directory}"
CC="${CC_RISCV:-riscv-none-elf-gcc}"
python3 "$HERE/prepare.py" "$OUT"
cd "$OUT"
mkdir objects
flags=(-march=rv32imac -mabi=ilp32 -mno-relax -msmall-data-limit=0)
for src in *.c; do
  "$CC" "${flags[@]}" -std=gnu11 -O2 -ffreestanding -fno-builtin -ffunction-sections -fdata-sections -I. -c "$src" -o "objects/${src%.c}.o"
done
"$CC" "${flags[@]}" -nostdlib -r objects/*.o -o vendor-combined.o
"$CC" "${flags[@]}" -nostdlib -r vendor-combined.o -Wl,--start-group -lc -lgcc -Wl,--end-group -o vendor-runtime-review.o
file vendor-runtime-review.o
/usr/bin/nm -u vendor-runtime-review.o
# Archive the combined runtime for an isolated Rust link review.
AR="$("$CC" -print-prog-name=ar)"
"$AR" rcs libbaobab_vendor.a vendor-runtime-review.o
echo "Static archive: $PWD/libbaobab_vendor.a"
echo "Review only: not a flashable image"
