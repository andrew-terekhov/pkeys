#!/bin/bash
# enable.sh BINARY: runs on the phone. `pkeys enable`, taking the program away, and `pkeys disable`, in a labwc of its own
# with its own home. The desktop's listener is started again by it, which the desktop doesn't notice.
H=$(cd "$(dirname "$0")" && pwd); D=$(mktemp -d); mkdir -m700 $D/run; mkdir -p $D/bin $D/.config/labwc; J=(); cp "$H/$1" $D/bin/pkeys; B=$D/bin/pkeys
stop() { "$B" quit 2>/dev/null; sleep .3; for p in $(pgrep -u $UID "wvkbd|pkeys|labwc"); do tr '\0' '\n' </proc/$p/environ 2>/dev/null | grep -qx "HOME=$D" && kill $p; done; sleep .3; rm -r "$D"; }; trap stop EXIT
export HOME=$D XDG_RUNTIME_DIR=$D/run OMARCHY_PATH=/usr/share/omarchy; unset WAYLAND_DISPLAY DISPLAY XDG_CONFIG_HOME XDG_STATE_HOME LABWC_PID
mkdir -p $D/.local/state/omarchy; cp -rL ${REAL:-/home/$USER}/.local/state/omarchy/current $D/.local/state/omarchy/
C=$D/.config/labwc; sed "s|<keyboard>|<onScreenKeyboard listener=\"omarchy-keyboard listen\" /><keyboard>|" $H/rc.xml >$C/rc.xml
printf '%s\n' '#!/bin/sh' "env >$D/env" '# . autostart' "$OMARCHY_PATH/bin/omarchy-keyboard run >/dev/null 2>&1 &" >$C/autostart; cp $C/rc.xml $D/rc; cp $C/autostart $D/auto
start() { WLR_BACKENDS=headless WLR_HEADLESS_OUTPUTS=1 labwc -C $C >$D/labwc.log 2>&1 & L=$!; sleep 2; export WAYLAND_DISPLAY=wayland-0 LABWC_PID=$L; wlr-randr --output HEADLESS-1 --custom-mode 828x1792@60 --scale 2; }
end() { kill $L; sleep 1; unset WAYLAND_DISPLAY LABWC_PID; }
ours() { "$B" show 2>/dev/null; }
is() { if [ "$2" = "$3" ]; then echo "ok   $1"; else echo "BAD  $1: $2"; fi; }
opens() { # a field that is tapped, by whichever listener there is
  foot sh -c 'sleep 9' 2>/dev/null & sleep 1; python3 $H/ptr.py 414 896 "tap 200 200" >/dev/null; sleep .9; is "$1" "$(cat $D/run/omarchy-keyboard-visible)" 1; kill $! ; sleep .4; }
start; "$B" enable; ours; is "enabled, it runs" $? 0; omarchy-keyboard hide; sleep .4; opens "and opens after a tap"
end; start; ours; is "in the next session too" $? 0; omarchy-keyboard hide
"$B" quit; sleep .5; end; mv $B $B.away; start; opens "the program is gone: the stock one opens"
mv $B.away $B; "$B" enable >/dev/null; "$B" disable; sleep 1; ours; is "disabled, it is gone" $? 1; opens "the stock one opens"
cmp $C/rc.xml $D/rc && cmp $C/autostart $D/auto && echo "ok   the files are as they were"; cat $D/run/pkeys.log
