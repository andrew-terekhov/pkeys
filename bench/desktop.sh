#!/bin/bash
# desktop.sh BINARY: runs on the phone. pkeys as the keyboard of the desktop, in a labwc of Orchard without a screen: when
# it opens and closes, and whether omarchy-keyboard still works. Nothing of it touches the real desktop.
H=$(cd "$(dirname "$0")" && pwd); B=$H/$1; D=$(mktemp -d); mkdir -m700 $D/run; mkdir -p $D/c $D/config/pkeys; echo "languages = en, ru" >$D/config/pkeys/config; J=()
stop() { "$B" quit; sleep .2; kill ${J[@]} 2>/dev/null; sleep .3; rm -r "$D"; }; trap stop EXIT
sed "s|<keyboard>|<onScreenKeyboard listener=\"$B listen\" /><keyboard>|; s|/tmp/super|$D/super|g" $H/rc.xml >$D/c/rc.xml
export XDG_RUNTIME_DIR=$D/run XDG_CONFIG_HOME=$D/config OMARCHY_PATH=/usr/share/omarchy PSHELL_FONTS=$H/../fonts; unset WAYLAND_DISPLAY DISPLAY
WLR_BACKENDS=headless WLR_HEADLESS_OUTPUTS=1 labwc -C $D/c >$D/labwc.log 2>&1 & L=$!; J+=($L); sleep 1.5; export WAYLAND_DISPLAY=wayland-0 LABWC_PID=$L
wlr-randr --output HEADLESS-1 --custom-mode 828x1792@60 --scale 2
omarchy-keyboard run >/dev/null 2>&1 & sleep .7; echo "stock is $(cat $D/run/omarchy-keyboard.pid)"
"$B" --desktop 2>$D/log & sleep 1.2
S=$D/run/omarchy-keyboard-visible
is() { [ "$(cat $S)" = "$2" ] && r=ok || r=BAD; echo "$r  $1: $(cat $S)"; }
one() { P=$(cat $D/run/omarchy-keyboard.pid); echo "$1: stand-in $P $(awk '/State|VmRSS/{printf $2" "}' /proc/$P/status) keyboards: $(for p in $(pgrep wvkbd); do tr '\0' '\n' </proc/$p/environ | grep -qx "XDG_RUNTIME_DIR=$D/run" && echo -n "$p "; done)"; }
tap() { python3 $H/ptr.py 414 896 "tap $1 $2" >/dev/null; sleep ${3:-.7}; }
one start; is start 0
GDK_BACKEND=wayland python3 -c '
import gi; gi.require_version("Gtk","3.0"); from gi.repository import Gtk
w=Gtk.Window(); b=Gtk.VBox(); w.add(b); e=Gtk.Entry(); k=Gtk.Button(label="x"); b.pack_start(e,0,0,20); b.pack_start(k,0,0,20)
w.show_all(); Gtk.main()' 2>/dev/null & A=$!; J+=($A); sleep 2
is "an app with its field in focus" 0
tap 200 35; is "a tap on the field" 1
grim $H/desktop.png
tap 248 867 .9; is "the key that hides" 0
tap 200 110; is "a tap on a button" 0
tap 200 35; is "the field again" 1
omarchy-keyboard toggle; sleep .6; is "toggle" 0; omarchy-keyboard toggle; sleep .6; is "toggle" 1; one toggled
omarchy-keyboard hide; sleep .6; is hide 0
labwc -O; sleep .8; labwc -O; sleep .8; is "through the overview, hidden" 0
tap 200 35; labwc -O; sleep .8; is "in the overview" 1; grim $H/overview.png; labwc -O; sleep .8; is "back from it" 1
labwc -H; sleep 1; is "home" 0
time omarchy-keyboard restart; sleep 1; one restarted; is restarted 0
kill $A; sleep .5; foot sh -c "cat >$D/got" 2>/dev/null & J+=($!); sleep 1.2; is "a terminal opens" 0
tap 200 200; is "a tap in it" 1; tap 166 867 .2; tap 85 707 .3; tap 166 867 .2; tap 166 867 .3; [ -e $D/super-s ] && [ -e $D/super ] && echo "ok  super" || echo "BAD super"
kill -9 $(cat $D/run/omarchy-keyboard.pid); omarchy-keyboard show; sleep 1; one killed; is "show after that" 1; cat $D/log
