#!/bin/bash
# flash.sh BINARY: runs on the phone, in a labwc of its own without a screen. Records going from a window with the
# keyboard to one without and back -> flash.mp4, to look at frame by frame: nothing bare may show where the keys are.
H=$(cd "$(dirname "$0")" && pwd); B=$H/$1; O=$H/flash; D=$(mktemp -d); mkdir -m700 $D/run; mkdir -p $D/c $D/config/pkeys; echo "languages = en, ru" >$D/config/pkeys/config; J=()
stop() { "$B" quit; sleep .2; kill ${J[@]} 2>/dev/null; sleep .4; rm -r "$D"; }; trap stop EXIT
sed "s|<keyboard>|<onScreenKeyboard listener=\"$B listen\" /><keyboard>|; s|/tmp/super|$D/super|g; s|</labwc_config>|<windowRules><windowRule identifier=\"*\"><action name=\"Maximize\"/></windowRule></windowRules></labwc_config>|" $H/rc.xml >$D/c/rc.xml
export XDG_RUNTIME_DIR=$D/run XDG_CONFIG_HOME=$D/config OMARCHY_PATH=/usr/share/omarchy PSHELL_FONTS=$H/../fonts; unset WAYLAND_DISPLAY DISPLAY
WLR_BACKENDS=headless WLR_HEADLESS_OUTPUTS=1 labwc -C $D/c >$D/labwc.log 2>&1 & L=$!; J+=($L); sleep 1.5; export WAYLAND_DISPLAY=wayland-0 LABWC_PID=$L
wlr-randr --output HEADLESS-1 --custom-mode 828x1792@60 --scale 2
"$B" --desktop 2>$D/log & sleep 1.2
tap() { python3 $H/ptr.py 414 896 "tap $1 $2" >/dev/null; sleep ${3:-.7}; }
foot -o colors-dark.background=c02020 -o colors.background=c02020 -T RED sh -c 'seq 60; cat' 2>/dev/null & J+=($!); sleep 1
foot -o colors-dark.background=20a020 -o colors.background=20a020 -T GREEN sh -c 'seq 60; cat' 2>/dev/null & J+=($!); sleep 1.2
tap 200 200 1; grim -s .5 $O-0.png
wf-recorder -y -c libx264 -p preset=ultrafast -p crf=18 -r 60 -f $O.mp4 >$O.log 2>&1 & R=$!; sleep 1.5
labwc -O; sleep .8; tap 30 450 1.5; grim -s .5 $O-1.png   # to red, which has no keyboard
labwc -O; sleep .8; tap 30 450 1.5; grim -s .5 $O-2.png   # back to green, whose keyboard comes back
kill -INT $R; sleep 3; kill -9 $R 2>/dev/null; tail -3 $D/labwc.log; cat $D/log
