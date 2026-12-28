#!/bin/bash
# turn.sh: turns the screen while pkeys is up, hides and shows it on its side -> out/turn-*.png
cd "$(dirname "$0")/.."
docker run --rm --init -v "$PWD/out":/out -v "$PWD/bench/ptr.py":/ptr.py:ro pkeys-bench timeout 50 bash -c '
export XDG_RUNTIME_DIR=/tmp/r; mkdir -m700 /tmp/r
WLR_BACKENDS=headless WLR_RENDERER=pixman labwc >/dev/null 2>&1 & sleep 1.5; export WAYLAND_DISPLAY=wayland-0
o="wlr-randr --output HEADLESS-1"; $o --custom-mode 828x1792 --scale 2; foot sh -c "cat >/tmp/g" 2>/dev/null & sleep 1
/out/pkeys-amd64 2>/tmp/l & sleep 1; $o --transform 90; sleep 1; grim /out/turn-1.png
python3 /ptr.py 896 414 "tap 448 300"; /out/pkeys-amd64 hide; sleep .6; /out/pkeys-amd64 show; sleep .6
python3 /ptr.py 896 414 "tap 448 300"; $o --transform normal; sleep .6; grim /out/turn-2.png
$o --scale 2.5; sleep .6; grim /out/turn-3.png
python3 /ptr.py 331 717 "tap 25 680"; for i in $(seq 30); do /out/pkeys-amd64 toggle; sleep .04; done; /out/pkeys-amd64 show; sleep .5
/out/pkeys-amd64 quit; sleep .3; jobs | grep pkeys; cat /tmp/l; ls /tmp/r'
magick out/turn-1.png out/turn-2.png out/turn-3.png -resize x700 +append out/turn.png
