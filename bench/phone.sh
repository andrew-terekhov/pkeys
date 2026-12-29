#!/bin/bash
# phone.sh BINARY: runs on the phone. pkeys and the keyboard of the system, one after the other, in a labwc of their own
# that has no screen: nothing of it touches the desktop. Tells how long a press takes until the key and the picture.
H=$(cd "$(dirname "$0")" && pwd); D=$(mktemp -d); mkdir -m700 $D/run; mkdir -p $D/c $D/config/pkeys; echo "languages = en, ru" >$D/config/pkeys/config; cp "$H/rc.xml" $D/c/; J=()
stop() { kill ${J[@]} 2>/dev/null; sleep .3; rm -r "$D"; }; trap stop EXIT
export XDG_RUNTIME_DIR=$D/run XDG_CONFIG_HOME=$D/config PSHELL_FONTS=$H/../fonts WVKBD_STATE_FILE=$D/state; unset WAYLAND_DISPLAY DISPLAY
WLR_BACKENDS=headless WLR_HEADLESS_OUTPUTS=1 labwc -C $D/c >$D/labwc.log 2>&1 & J+=($!)
sleep 2; export WAYLAND_DISPLAY=wayland-0; [ -S $D/run/wayland-0 ] || { tail -5 $D/labwc.log; exit 1; }
wlr-randr --output HEADLESS-1 --custom-mode 828x1792@60 --scale 2
foot sh -c "cat >$D/got" >/dev/null 2>&1 & J+=($!); sleep 1.5
taps() { local a=(); for i in $(seq 25); do a+=("tap $1 $2 70" "wait $((90 + i * 7 % 17))"); done; python3 $H/ptr.py 414 896 "${a[@]}" >/dev/null; }
PKEYS_PROF=1 WAYLAND_DEBUG=client "$H/$1" 2>>$D/pkeys.log & P=$!; J+=($P); sleep 1.5
taps 288 705; sleep .2; echo ==== >>$D/pkeys.log   # j: nothing behind it
taps 105 651; grim $H/bench.png; grep MB <(awk '/VmRSS/{print $2/1024 " MB"}' /proc/$P/status); grep -E 'late|error' $D/pkeys.log
echo ==== >>$D/pkeys.log; taps 87 867; echo ==== >>$D/pkeys.log; python3 $H/ptr.py 414 896 "tap 78 813" "wait 600" >/dev/null; awk '/VmRSS/{print "emoji " $2/1024 " MB"}' /proc/$P/status; grim $H/bench-emoji.png; "$H/$1" hide; sleep .8; awk '/VmRSS/{print "hidden " $2/1024 " MB"}' /proc/$P/status; cp $D/pkeys.log $H/last.log
kill $P; sleep .5
WAYLAND_DEBUG=client omarchy-keyboard run >/dev/null 2>$D/stock.log & P=$!; J+=($P); sleep 1; kill -USR2 $P; sleep 1
taps 200 736; grim $H/bench-stock.png; awk '/VmRSS/{print "stock " $2/1024 " MB"}' /proc/$P/status
python3 - $D <<'P'
import re, sys
def t(l):
    m = re.search(r'\[\s*(?:(\d+):(\d+):)?([\d.]+)\]', l)
    if not m: return
    return (int(m[1]) * 3600 + int(m[2]) * 60 + float(m[3])) * 1000 if m[1] else float(m[3])
def table(name, lines):
    down = key = pic = None; new = False; K, C = [], []
    for l in lines:
        if (x := t(l)) is None: continue
        if re.search(r'wl_pointer[@#]\d+\.button.*272, (1|Value\(Pressed\))\)', l): down, key, pic, new = x, None, None, False
        elif down is None: continue
        elif 'virtual_keyboard_v1' in l and '.key(' in l and l.rstrip().endswith(', 1)') and key is None: key = x; K.append(x - down)
        elif re.search(r'-> .*wl_surface[@#]\d+\.attach', l): new = True  # a commit alone only asks for the next frame
        elif re.search(r'-> .*wl_surface[@#]\d+\.commit', l) and pic is None and new: pic = x; C.append(x - down)
    f = lambda v: 'none' if not v else f'{sorted(v)[len(v)//2]:.2f} usual, {max(v):.2f} worst of {len(v)}'
    print(f'{name}: press to key {f(K)} | press to picture {f(C)} ms')
a, b, c, e = open(sys.argv[1] + '/pkeys.log', errors='replace').read().split('====')
table('pkeys, plain letter ', a.splitlines()); table('pkeys, letter with more', b.splitlines())
table('pkeys, language   ', c.splitlines()); table('pkeys, emoji      ', e.splitlines()); table('stock', open(sys.argv[1] + '/stock.log', errors='replace').read().splitlines())
s = [float(x) for x in re.findall(r'on the screen ([\d.]+)', a + b + c)]
if s: print(f'pkeys, press to shown by the compositor: {sorted(s)[len(s)//2]:.1f} usual, {max(s):.1f} worst of {len(s)} ms')
P
tr -d '\n' <$D/got | head -c 80; echo; tail -3 $D/labwc.log
