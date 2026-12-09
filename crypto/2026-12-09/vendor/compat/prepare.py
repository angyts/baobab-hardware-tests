#!/usr/bin/env python3
"""Stage vendor sources without editing originals. No hardware activation."""
from pathlib import Path
import shutil
import sys

vendor = Path(__file__).resolve().parents[1]
out = Path(sys.argv[1]).resolve()
out.mkdir(parents=True, exist_ok=False)
for src in vendor.iterdir():
    if src.suffix in (".c", ".h"):
        shutil.copy2(src, out / src.name)
header = out / "auth.h"
source = header.read_text()
# Replace only platform address definitions; each resource is independently
# mapped by the trusted HAL. Unbound resources must never be accessed.
mapping = {
    "SCE_BASE_ADDR": "baobab_sce_ram",
    "SCE_REG_CTRL": "baobab_sce_ctrl",
    "SCE_REG_SDMA": "baobab_sce_sdma",
    "SCE_REG_HASH": "baobab_sce_hash",
    "SCE_REG_PKE": "baobab_sce_pke",
    "SCE_REG_AES": "baobab_sce_aes",
    "SCE_REG_ALU": "baobab_sce_alu",
}
import re
for name, value in mapping.items():
    source, count = re.subn(r"(?m)^#define " + name + r"\s+[^\n]+", "#define " + name + " (" + value + ")", source)
    if count != 1:
        raise SystemExit("Unexpected vendor definition: " + name)
# Replace only the two audited PKE wait loops in the staged header.
for name, register, mask, stage in (
    ("SCE_PKE_DONE", "REG_SCE_PKE_FR", "0x01", "1"),
    ("SCE_PKE_INV_READY", "REG_SCE_PKE_SRMFSM", "0x100", "2"),
):
    pattern = r"(?m)^#define " + name + r"\(\)[^\n]*\\\n(?:[^\n]*\\\n)*[^\n]*"
    replacement = ("#define " + name + "() do { baobab_wait_bits(&" +
                   register + ", " + mask + ", " + stage + "); " +
                   register + (" = " if name == "SCE_PKE_DONE" else " |= ") + mask + "; } while (0)")
    source, count = re.subn(pattern, lambda _: replacement, source)
    if count != 1:
        raise SystemExit("Unexpected vendor wait macro: " + name)
# Bound internal DMA completion; acknowledge only the requested W1C bit.
pattern = r"(?m)^#define SCE_SDMA_DONE\(t\)[^\n]*\\\n(?:[^\n]*\\\n)*[^\n]*"
replacement = "#define SCE_SDMA_DONE(t) do { baobab_wait_bits(&REG_SCE_CTRL_DONEFR, (t), 7); REG_SCE_CTRL_DONEFR = (t); } while (0)"
source, count = re.subn(pattern, lambda _: replacement, source)
if count != 1:
    raise SystemExit("Unexpected vendor DMA wait macro")
source = '#include "bounded_wait.h"\n' + source
shutil.copy2(vendor / "compat" / "bounded_wait.h", out)
shutil.copy2(vendor / "compat" / "fault_boundary.c", out)
header.write_text('#include "baobab_platform.h"\n' + source)
shutil.copy2(vendor / "compat" / "baobab_platform.h", out)
for name in ("daric.h", "daric_util.h", "daric_hal_atimer.h", "platform_time.c"):
    shutil.copy2(vendor / "compat" / name, out)
print("Staged address and platform adaptation; NOT approved for execution")

# External DMA is not authorized in this experiment. Preserve internal DMA.
sdma = out / "sdma.c"
s = sdma.read_text()
start = s.index("    ASSERT_4BYTE_ALIGNED(address);")
end = s.index("\n}", start)
s = s[:start] + "    baobab_vendor_fault(4, 0); /* external DMA prohibited */" + s[end:]
sdma.write_text(s)

shutil.copy2(vendor / "compat" / "diagnostics.c", out)

# The bare-metal global initializer resets shared SCE state. Xous owns it.
curve = out / "pke_curve.c"
s = curve.read_text()
pattern = r"(?m)^void sce_Sysinit_Pke\(void\)\s*\{[^}]*\}"
s, count = re.subn(pattern, lambda _: "void sce_Sysinit_Pke(void) { baobab_vendor_fault(8, 0); }", s)
if count != 1:
    raise SystemExit("Unexpected vendor global initializer")
curve.write_text(s)

shutil.copy2(vendor / "compat" / "qualification.c", out)
