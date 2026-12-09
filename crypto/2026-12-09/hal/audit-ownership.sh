#!/usr/bin/env bash
set -euo pipefail
ROOT="${1:?Pass pinned Xous checkout}"
REV=ce9a96e16c18aaff69a3a17635c177c3e4026df6
test "$(git -C "$ROOT" rev-parse HEAD)" = "$REV"
echo "=== Pinned upstream runtime SCE references ==="
git -C "$ROOT" grep -n -i -E 'HW_(SEG_[A-Z0-9_]+_MEM|COMBOHASH_BASE|PKE_BASE|SCE_MEM|SCEDMA_BASE|SCE_GLBSFR_BASE)|0x4002_?[0-9a-f]{4}|combohash::|sce_glbsfr::|pke::' "$REV" -- kernel services libs api loader || test "$?" -eq 1
echo "=== Runtime hardware mapping policy references ==="
git -C "$ROOT" grep -n -E 'fn (map_memory|map_range|map_page)|MemoryFlags::DEV|MemoryFlags::DEVICE' "$REV" -- kernel || test "$?" -eq 1
echo "Review all runtime users, aliases, mapping permissions and shared RAM before enabling startup."
echo "This source scan is not proof of exclusive ownership."
