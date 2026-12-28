#!/bin/bash
# desktop.sh: pkeys as the keyboard of the desktop, started with the session and again if it dies. When it can't stay
# alive, the stock keyboard comes back.
cd "$(dirname "$0")" || exit
export PSHELL_FONTS="$PWD/fonts"
: >pkeys.log
bad=0
while start=$SECONDS; ! ./pkeys --desktop 2>>pkeys.log; do
  kill -0 "${LABWC_PID:?}" 2>/dev/null || exit # the session is over
  ((SECONDS - start > 60)) && bad=0
  ((++bad < 5)) || exec ./stock.sh
  sleep 1
done
