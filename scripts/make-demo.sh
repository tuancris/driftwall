#!/usr/bin/env bash
# Renders the README demo animation from the real shaders (no screen recording,
# so the result is identical on every machine and contains no personal desktop).
#
#   docs/images/demo.webp           animated, shown at the top of the README (committed)
#   dist/demo/driftwall-demo.mp4    1080p H.264 for X / Reddit / Hacker News (not committed)
#
# Requires ffmpeg and img2webp:  brew install ffmpeg webp
set -euo pipefail
cd "$(dirname "$0")/.."

W=1920 H=1080 FPS=30 SECONDS=4 FADE=0.6
WEBP_W=960 WEBP_FPS=20

for tool in ffmpeg img2webp cargo; do
  command -v "$tool" >/dev/null || { echo "missing $tool (brew install ffmpeg webp)"; exit 1; }
done

OUT=dist/demo
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
mkdir -p "$OUT" docs/images

cargo build --release -q -p driftwall-core --example render-demo
BIN=target/release/examples/render-demo

# Caption each wallpaper with its name (bottom-left), timed from --list.
FONT=/System/Library/Fonts/Supplemental/Arial.ttf
[ -f "$FONT" ] || FONT=$(fc-match -f '%{file}' sans 2>/dev/null || true)
CAPTIONS=""
if ffmpeg -hide_banner -filters 2>/dev/null | grep -q drawtext && [ -n "$FONT" ]; then
  while IFS=$'\t' read -r start name; do
    end=$(echo "$start + $SECONDS - $FADE" | bc)
    s=$(echo "$start + 0.15" | bc)
    CAPTIONS+="drawtext=fontfile=$FONT:text='$name':x=56:y=h-110:fontsize=44:fontcolor=white:alpha='if(lt(t,$s+0.3),(t-$s)/0.3,if(gt(t,$end-0.3),($end-t)/0.3,1))':shadowcolor=black@0.6:shadowx=2:shadowy=2:enable='between(t,$s,$end)',"
  done < <("$BIN" --list --seconds "$SECONDS")
  CAPTIONS+="drawtext=fontfile=$FONT:text='Driftwall':x=w-tw-56:y=h-100:fontsize=30:fontcolor=white@0.75:shadowcolor=black@0.6:shadowx=2:shadowy=2,"
else
  echo "note: ffmpeg has no drawtext filter, captions skipped"
fi

echo "==> Rendering ${W}x${H} @ ${FPS} fps"
"$BIN" --width $W --height $H --fps $FPS --seconds $SECONDS --fade $FADE \
  | ffmpeg -hide_banner -loglevel error -y \
      -f rawvideo -pix_fmt rgba -s ${W}x${H} -r $FPS -i - \
      -vf "${CAPTIONS}format=yuv420p" \
      -c:v libx264 -preset slow -crf 18 -movflags +faststart \
      "$OUT/driftwall-demo.mp4"

echo "==> Encoding docs/images/demo.webp"
ffmpeg -hide_banner -loglevel error -y -i "$OUT/driftwall-demo.mp4" \
  -vf "fps=$WEBP_FPS,scale=$WEBP_W:-2:flags=lanczos" "$TMP/f_%04d.png"
img2webp -loop 0 -lossy -q 70 -m 6 -d $((1000 / WEBP_FPS)) "$TMP"/f_*.png -o docs/images/demo.webp >/dev/null

ls -lh "$OUT/driftwall-demo.mp4" docs/images/demo.webp
