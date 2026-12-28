#!/bin/bash
# What the icon starts. When it already runs, it only comes up.
HERE=$(cd "$(dirname "$0")" && pwd)
PKEYS_PROF=1 exec "$HERE/pkeys" "$@" 2>>"$HERE/pkeys.log"
