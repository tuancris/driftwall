#!/usr/bin/env bash
# Regenerates assets/icon/driftwall.icns (macOS) and driftwall.ico (Windows)
# from the 1024x1024 master assets/icon/driftwall.png. macOS only.
set -euo pipefail
cd "$(dirname "$0")/.."

SRC=assets/icon/driftwall.png
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT

# --- .icns -------------------------------------------------------------------
ICONSET="$TMP/driftwall.iconset"
mkdir "$ICONSET"
for size in 16 32 128 256 512; do
  sips -z $size $size "$SRC" --out "$ICONSET/icon_${size}x${size}.png" >/dev/null
  double=$((size * 2))
  sips -z $double $double "$SRC" --out "$ICONSET/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET" -o assets/icon/driftwall.icns

# --- .ico (PNG-compressed entries, supported since Windows Vista) -------------
for size in 16 24 32 48 64 128 256; do
  sips -z $size $size "$SRC" --out "$TMP/ico_$size.png" >/dev/null
done
python3 - "$TMP" assets/icon/driftwall.ico <<'PY'
import struct, sys
tmp, out = sys.argv[1], sys.argv[2]
sizes = [16, 24, 32, 48, 64, 128, 256]
blobs = [open(f"{tmp}/ico_{s}.png", "rb").read() for s in sizes]
header = struct.pack("<HHH", 0, 1, len(sizes))
offset = 6 + 16 * len(sizes)
entries = b""
for s, blob in zip(sizes, blobs):
    dim = 0 if s == 256 else s  # 0 means 256 in the ICO format
    entries += struct.pack("<BBBBHHII", dim, dim, 0, 0, 1, 32, len(blob), offset)
    offset += len(blob)
with open(out, "wb") as f:
    f.write(header + entries + b"".join(blobs))
PY

echo "wrote assets/icon/driftwall.icns and assets/icon/driftwall.ico"
