#!/bin/bash
# make.sh [LANGUAGE...]: makes words/<language>.words again, with uv. Nothing of this is needed on the phone.
set -euo pipefail
cd "$(dirname "$0")"
cache=${XDG_CACHE_HOME:-$HOME/.cache}/pkeys-words
mkdir -p "$cache"
exec uv run --no-project --python 3.12 --with wordfreq==3.1.1 --with pymorphy3==2.0.3 --with pymorphy3-dicts-ru==2.4.417150.4580142 \
  python make.py "$cache" . "$@"
