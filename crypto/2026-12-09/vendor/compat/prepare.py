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
header.write_text('#include "baobab_platform.h"\n' + source)
shutil.copy2(vendor / "compat" / "baobab_platform.h", out)
print("Staged address adaptation only; NOT approved for execution")
