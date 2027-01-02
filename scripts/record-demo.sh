#!/usr/bin/env bash
# Record the README demos: run the record_demo example, then make a GIF and a
# PNG of each environment in showcase/. Needs ffmpeg. A window opens for a few
# seconds while the frames are drawn.
set -euo pipefail
cd "$(dirname "$0")/.."

frames="$(mktemp -d)"
cargo run --release --example record_demo --features render -- "$frames"

for name in cartpole mountain-car; do
  # Hold the last frame for 1.5 seconds before the loop
  ffmpeg -v error -y -framerate 30 -i "$frames/$name/%04d.png" -vf \
    "scale=900:-2:flags=lanczos,tpad=stop_mode=clone:stop_duration=1.5,split[a][b];[a]palettegen=max_colors=64[p];[b][p]paletteuse=dither=none:diff_mode=rectangle" \
    "showcase/$name.gif"
  last="$(ls "$frames/$name" | tail -n 1)"
  cp "$frames/$name/$last" "showcase/$name.png"
done
