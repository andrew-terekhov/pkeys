#!/bin/bash
# replace.sh: pkeys instead of the stock keyboard, now and in every session. stock.sh takes it back.
set -eu
here=$(cd "$(dirname "$0")" && pwd); rc=~/.config/labwc/rc.xml; auto=~/.config/labwc/autostart
stock='<onScreenKeyboard listener="omarchy-keyboard listen" />'; line="$here/desktop.sh & # pkeys"
if grep -qF "$stock" $rc; then
  cp -p $rc $rc.before-pkeys
  sed "s|$stock|<onScreenKeyboard listener=\"$here/pkeys listen\" />|" $rc >$rc.new
  chmod --reference=$rc $rc.new; mv $rc.new $rc
fi
grep -qF "$here/pkeys listen" $rc || { echo "rc.xml has another listener than expected" >&2; exit 1; }
if ! grep -qF "$line" $auto; then
  cp -p $auto $auto.before-pkeys
  # Before the session's own part, so that the stock keyboard finds its place taken.
  awk -v l="$line" '!done && /^\. .*autostart/ {print l; done=1} {print} END {if (!done) print l}' $auto >$auto.new
  chmod --reference=$auto $auto.new; mv $auto.new $auto
fi
"$here/pkeys" quit 2>/dev/null || true; sleep .5
setsid "$here/desktop.sh" </dev/null >/dev/null 2>&1 &
sleep 1.5; labwc -r
pkill -u "$UID" -f '^omarchy-keyboard listen$' || true # labwc starts the new one with the next thing it has to tell
