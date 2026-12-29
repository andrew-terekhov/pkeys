# pkeys enable|disable|session, run by the program itself: $1 is its path, $2 the word.
# Only the user's own files change, and nothing breaks when the program is gone: both lines look for it first.
set -u
me=$1
labwc=${XDG_CONFIG_HOME:-$HOME/.config}/labwc; rc=$labwc/rc.xml; auto=$labwc/autostart
stock='omarchy-keyboard listen'
ours="sh -c 'test -x $me || exec $stock; exec $me listen'"

fail() { echo "pkeys: $1" >&2; exit 1; }
# Through the file and not in its place, so that a link stays one.
put() { cat "$1.new" >"$1" && rm "$1.new"; }
listener() { sed "s#<onScreenKeyboard listener=\"[^\"]*\" */>#<onScreenKeyboard listener=\"$1\" />#" "$rc" >"$rc.new" && put "$rc"; }
known() { grep -q "<onScreenKeyboard listener=\"\($stock\|[^\"]*pkeys listen'\{0,1\}\)\" */>" "$rc"; }
# labwc starts the new one with the next thing it has to tell.
again() {
  labwc -r
  pkill -u "$(id -u)" -f "^$stock\$"
  pkill -u "$(id -u)" -f '^[^ ]*pkeys listen$'
}
here() { [ -n "${LABWC_PID:-}" ] && [ -n "${WAYLAND_DISPLAY:-}" ] && kill -0 "$LABWC_PID" 2>/dev/null; }

enable() {
  case $me in *[!A-Za-z0-9/._-]*) fail "put the program in a folder without spaces or signs in its name" ;; esac
  [ -f "$rc" ] && known || fail "$rc has no <onScreenKeyboard listener=\"$stock\" />: this needs the desktop of Orchard"
  touch "$auto" || exit
  if ! grep -q '# pkeys$' "$auto"; then
    cp -p "$rc" "$rc.before-pkeys" && cp -p "$auto" "$auto.before-pkeys" || exit
  fi
  # Before the session's own part, so that the stock keyboard finds its place taken.
  sed '/# pkeys$/d' "$auto" | awk -v l="test -x $me && $me session & # pkeys" '
    !done && /^\. .*autostart/ {print l; done = 1} {print} END {if (!done) print l}' >"$auto.new" && put "$auto" || exit
  listener "$ours" || exit
  here || { echo "pkeys is the keyboard from the next login on."; return; }
  "$me" quit 2>/dev/null; sleep .5
  setsid "$me" session </dev/null >/dev/null 2>&1 &
  sleep 1.5
  again
  echo "pkeys is the keyboard now. The stock one again: pkeys disable"
}

disable() {
  [ ! -f "$rc" ] || ! known || listener "$stock" || exit
  [ ! -f "$auto" ] || { sed '/# pkeys$/d' "$auto" >"$auto.new" && put "$auto"; } || exit
  here || { echo "The stock keyboard is back from the next login on."; return; }
  "$me" quit 2>/dev/null
  again
  sleep .5
  omarchy-keyboard restart
}

# Runs with the session, and starts the keyboard again if it dies. When it can't stay alive, the stock one comes back.
session() {
  log=${XDG_RUNTIME_DIR:-/tmp}/pkeys.log
  fonts=$(dirname "$me")/fonts
  [ ! -d "$fonts" ] || export PSHELL_FONTS="$fonts"
  : >"$log"
  bad=0
  while start=$(date +%s); ! "$me" --desktop 2>>"$log"; do
    here || exit 0 # the session is over
    [ $(($(date +%s) - start)) -le 60 ] || bad=0
    bad=$((bad + 1))
    [ $bad -lt 5 ] || { disable; exit; }
    sleep 1
  done
}

"$2"
