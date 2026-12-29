#!/bin/bash
# themes.sh: every theme, and one of Omarchy put in place while pkeys is up -> out/themes.png
cd "$(dirname "$0")/.."
docker run --rm --init -v "$PWD/out":/out -v "$PWD/bench/ptr.py":/ptr.py:ro \
  -v /usr/share/fonts/noto/NotoColorEmoji.ttf:/usr/share/fonts/NotoColorEmoji.ttf:ro -e PSHELL_FONTS=/out/fonts pkeys-bench timeout 50 bash -c '
export XDG_RUNTIME_DIR=/tmp/r HOME=/tmp/h; mkdir -m700 /tmp/r; S=$HOME/.local/state/omarchy/current; mkdir -p $S/theme
put() { mkdir $S/next; printf "accent = \"%s\"\nbackground = \"%s\"\nforeground = \"%s\"\n" $@ >$S/next/colors.toml; rm -r $S/theme; mv $S/next $S/theme; sleep .4; }
shot() { grim -g "0,580 414x316" /out/theme-$1.png; }
WLR_BACKENDS=headless WLR_RENDERER=pixman labwc >/dev/null 2>&1 & sleep 1.5; export WAYLAND_DISPLAY=wayland-0
wlr-randr --output HEADLESS-1 --custom-mode 828x1792 --scale 2
put "#7aa2f7" "#1a1b26" "#a9b1d6"; mkdir -p $HOME/.config/pkeys; echo "languages = en, ru" >$HOME/.config/pkeys/config
/out/pkeys-amd64 2>/tmp/l & sleep 1; shot 1; python3 /ptr.py 414 896 "tap 87 867" "tap 20 760" "tap 180 604" "wait 20" "tap 180 604"; shot 2
/out/pkeys-amd64 theme light; sleep .3; shot 3; /out/pkeys-amd64 theme system; sleep .3; shot 4
put "#1e66f5" "#eff1f5" "#4c4f69"; shot 5; put "#7daea3" "#282828" "#d4be98"; shot 6
python3 /ptr.py 414 896 "tap 80 813" "wait 200"; shot 7; awk "/VmRSS/{print \"emoji \" \$2/1024 \" MB\"}" /proc/$(pgrep pkeys)/status
python3 /ptr.py 414 896 "tap 25 813" "wait 200"; awk "/VmRSS/{print \"letters \" \$2/1024 \" MB\"}" /proc/$(pgrep pkeys)/status
/out/pkeys-amd64 theme pink; /out/pkeys-amd64 theme; cat $HOME/.config/pkeys/config /tmp/l'
magick montage out/theme-[1-7].png -tile 4x2 -geometry 620x+8+8 out/themes.png
