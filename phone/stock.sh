#!/bin/bash
# stock.sh: the stock keyboard again, now and in every session.
here=$(cd "$(dirname "$0")" && pwd); rc=~/.config/labwc/rc.xml; auto=~/.config/labwc/autostart
sed "s|listener=\"$here/pkeys listen\"|listener=\"omarchy-keyboard listen\"|" $rc >$rc.new && chmod --reference=$rc $rc.new && mv $rc.new $rc
grep -vF "$here/desktop.sh" $auto >$auto.new && chmod --reference=$auto $auto.new && mv $auto.new $auto
labwc -r; "$here/pkeys" quit 2>/dev/null; pkill -u "$UID" -f "^$here/pkeys listen\$"; sleep .5
omarchy-keyboard restart
