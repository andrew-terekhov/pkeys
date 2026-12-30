#!/bin/bash
# run.sh [words] [APP...]: types into real apps in a headless labwc, each in its own container -> out/APP-*.png
# With `words` it swipes and takes offers instead.
cd "$(dirname "$0")/.."
[ "${1:-}" = words ] && { shift; w="-e WORDS=1 -v $PWD/bench/words.py:/words.py:ro"; }
for a in ${@:-foot xterm gtk qt firefox}; do
  docker run --rm --init ${w:-} ${SECRET:+-e SECRET=1} -v "$PWD/out":/out -v "$PWD/bench/inside.py":/inside.py:ro -v "$PWD/bench/ptr.py":/ptr.py:ro -v "$PWD/bench/rc.xml":/bench-rc.xml:ro -v /usr/share/fonts/noto/NotoColorEmoji.ttf:/usr/share/fonts/NotoColorEmoji.ttf:ro pkeys-bench timeout 110 python3 /inside.py $a 2>&1 &
done; wait
