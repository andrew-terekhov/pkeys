#!/bin/bash
# dictation.sh: the microphone while something listens, and while it writes, in each theme -> out/mic.png
cd "$(dirname "$0")/.."
docker run --rm --init -v "$PWD/out":/out -v "$PWD/bench/ptr.py":/ptr.py:ro \
  -v /usr/share/fonts/noto/NotoColorEmoji.ttf:/usr/share/fonts/NotoColorEmoji.ttf:ro -e PSHELL_FONTS=/out/fonts pkeys-bench timeout 50 bash -c '
export XDG_RUNTIME_DIR=/tmp/r HOME=/tmp/h; mkdir -m700 /tmp/r; S=$HOME/.local/state/omarchy/current/theme; mkdir -p $S
printf "accent = \"#7aa2f7\"\nbackground = \"#1a1b26\"\nforeground = \"#a9b1d6\"\n" >$S/colors.toml
WLR_BACKENDS=headless WLR_RENDERER=pixman labwc >/dev/null 2>&1 & sleep 1.5; export WAYLAND_DISPLAY=wayland-0
wlr-randr --output HEADLESS-1 --custom-mode 828x1792 --scale 2; P=/out/pkeys-amd64; $P 2>/tmp/l & sleep 1
say() { echo $1 >$XDG_RUNTIME_DIR/voxtype/state; sleep .3; }; shot() { grim -g "0,580 414x316" /out/mic-$1.png; }
mkdir $XDG_RUNTIME_DIR/voxtype; sleep .2
for t in system dark light; do $P theme $t; say recording; shot $t-1; say transcribing; shot $t-2; say idle; shot $t-3; done
$P theme system; say recording; wlr-randr --output HEADLESS-1 --custom-mode 1792x828 --scale 2; sleep .6; grim /out/mic-side.png
wlr-randr --output HEADLESS-1 --custom-mode 828x1792 --scale 2; sleep .4; $P hide; sleep .6; say idle; $P show; sleep .6; shot shown-after; cat /tmp/l'
magick compare -metric AE out/mic-light-3.png out/mic-shown-after.png null: 2>/dev/null
magick montage out/mic-{system,dark,light}-[123].png -tile 3x3 -geometry 414x+6+6 out/mic.png
