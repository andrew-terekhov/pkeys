#!/bin/bash
# swipes.sh BINARY [RUNS]: runs on the phone, in a labwc of its own without a screen. How long swiping takes, how much
# memory and processor time pkeys needs for it, and whether it does anything while nobody types. BINARY has its folder
# `words` beside it. QUIET=1 leaves out the protocol log, which costs time itself: for the processor time.
H=$(cd "$(dirname "$0")" && pwd); D=$(mktemp -d); mkdir -m700 $D/run; mkdir -p $D/c $D/config/pkeys; echo "languages = ru, en" >$D/config/pkeys/config; cp "$H/rc.xml" $D/c/; J=()
stop() { kill ${J[@]} 2>/dev/null; sleep .3; rm -r "$D"; }; trap stop EXIT
export XDG_RUNTIME_DIR=$D/run XDG_CONFIG_HOME=$D/config XDG_DATA_HOME=$D/data PSHELL_FONTS=$H/../fonts; unset WAYLAND_DISPLAY DISPLAY
WLR_BACKENDS=headless WLR_HEADLESS_OUTPUTS=1 labwc -C $D/c >$D/labwc.log 2>&1 & J+=($!)
sleep 2; export WAYLAND_DISPLAY=wayland-0; wlr-randr --output HEADLESS-1 --custom-mode 828x1792@60 --scale 2
foot sh -c "cat >$D/got" >/dev/null 2>&1 & J+=($!); sleep 1.5
PKEYS_PROF=1 WAYLAND_DEBUG=$([ -z "$QUIET" ] && echo client) "$H/$1" 2>$D/pkeys.log & P=$!; J+=($P); sleep 1.5
memory() { awk -v n="$1" '/^(Rss|Pss|Private_Dirty)/{s = s " " $1 " " sprintf("%.1f", $2/1024)} END {print n s " MB"}' /proc/$P/smaps_rollup; }
ticks() { awk '{print $14 + $15}' /proc/$P/stat; }; turns() { awk '/ctxt/{s += $2} END {print s}' /proc/$P/status; }
memory "shown, before:"; a=$(ticks)
# The keys of the Russian page, at 414x896.
word() { python3 -c '
import sys
rows = ["йцукенгшщзх", "фывапролджэ", " ячсмитьбю"]
at = {c: (4 + (i + .5) * 406 / 11, 651 + 54 * y) for y, r in enumerate(rows) for i, c in enumerate(r)}
print("way", 110 * len(sys.argv[1]), *(f"{v:.0f}" for c in sys.argv[1] for v in at[c]))' $1; }
w=(); for i in привет меня который человек работать; do w+=("$(word $i)" "wait 60"); done
for i in $(seq ${2:-10}); do
  python3 $H/ptr.py 414 896 "${w[@]}" >/dev/null
done
b=$(ticks); memory "after swiping:"; echo "processor time: $(((b - a) * 10)) ms for $((5 * ${2:-10})) swipes"
grim $H/swipes.png; a=$(turns); sleep 10; echo "woke up $(($(turns) - a)) times in 10 s with nobody typing"
"$H/$1" hide; sleep 1; memory "hidden:"; cp $D/pkeys.log $H/swipes.log; tr '\n' ' ' <$D/got | head -c 200; echo
python3 - $D/pkeys.log <<'P'
import re, sys
l = open(sys.argv[1], errors='replace').read().splitlines(); f = lambda v: 'none' if not v else f'{sorted(v)[len(v)//2]:.2f} usual, {sorted(v)[int(len(v)*.95)]:.2f} p95, {max(v):.2f} worst of {len(v)} ms'
print('reading a swipe:', f([float(m[1]) for x in l if (m := re.search(r'read in ([\d.]+)', x))]))
def t(x):
    m = re.search(r'\[\s*(?:(\d+):(\d+):)?([\d.]+)\]', x)
    return None if not m else (int(m[1]) * 3600 + int(m[2]) * 60 + float(m[3])) * 1000 if m[1] else float(m[3])
move, M, frames = None, [], []
for x in l:
    if (at := t(x)) is None: continue
    if 'wl_pointer' in x and '.motion' in x: move = at
    elif re.search(r'-> .*wl_surface[@#]\d+\.attach', x) and move is not None: new = True; M.append(at - move); move = None
print('finger moved to its way drawn:', f(M))
P
