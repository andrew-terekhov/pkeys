#!/bin/bash
# shots.sh: the pictures of words and swiping for the README, typed into GTK 3 -> docs/words.jpg
# Looks best with Inter in out/fonts.
cd "$(dirname "$0")/.."
docker run --rm --init -v "$PWD/out":/out -v "$PWD/bench/ptr.py":/ptr.py:ro -v "$PWD/bench/rc.xml":/rc.xml:ro -e PSHELL_FONTS=/out/fonts pkeys-bench timeout 50 bash -c '
export XDG_RUNTIME_DIR=/tmp/r HOME=/tmp/h; mkdir -m700 /tmp/r; mkdir -p $HOME/.config/{pkeys,labwc,fontconfig}; cp /rc.xml $HOME/.config/labwc/
echo "<fontconfig><dir>/usr/share/fonts</dir><dir>/out/fonts</dir></fontconfig>" >$HOME/.config/fontconfig/fonts.conf
WLR_BACKENDS=headless WLR_RENDERER=pixman labwc >/dev/null 2>&1 & sleep 1.5; export WAYLAND_DISPLAY=wayland-0
wlr-randr --output HEADLESS-1 --custom-mode 828x1792 --scale 2
/out/pkeys-amd64 2>/tmp/l & sleep 1
GDK_BACKEND=wayland python3 -c "
import gi; gi.require_version(\"Gtk\", \"3.0\"); from gi.repository import Gtk, Gdk
c = Gtk.CssProvider(); c.load_from_data(b\"textview, text {font: 19px Inter; background: #fff; color: #111; caret-color: #0a84ff}\")
Gtk.StyleContext.add_provider_for_screen(Gdk.Screen.get_default(), c, 800)
t = Gtk.TextView(wrap_mode=Gtk.WrapMode.WORD, left_margin=16, right_margin=16, top_margin=506); w = Gtk.Window(); w.add(t); w.show_all(); Gtk.main()" 2>/dev/null & sleep 2.5
echo "grim -g \"0,490 414x406\" /out/words-\$1.png" >/tmp/shot
cat >/tmp/t.py <<"P"
import subprocess, sys, time
ROWS = ["qwertyuiop", "asdfghjkl", "zxcvbnm"]
def at(c):
    if c == " ": return 207, 813
    y = next(i for i, r in enumerate(ROWS) if c in r)
    return 4 + ((10 - len(ROWS[y])) / 2 + ROWS[y].index(c) + .5) * 40.6, 651 + 54 * y
def ptr(*a): subprocess.run(["python3", "/ptr.py", "414", "896", *a], check=True, stdout=subprocess.DEVNULL); time.sleep(.3)
def tap(t):
    for c in t: ptr("tap %f %f" % at(c))
def swipe(w, stop=None, shot=None):
    p = [at(c) for c in w]; n = 5
    way = [(a[0] + (b[0] - a[0]) * i / n, a[1] + (b[1] - a[1]) * i / n) for a, b in zip(p, p[1:]) for i in range(1, n + 1)]
    out = ["down %f %f" % p[0]]
    for i, (x, y) in enumerate(way):
        out += ["move %f %f" % (x, y), "wait 16"]
        if i == stop: out += ["run sh /tmp/shot %s" % shot]
    ptr(*out, "up")
def shot(n): subprocess.run(["sh", "/tmp/shot", str(n)], check=True)
swipe("see"); swipe("you"); tap(" tom"); shot(1)
ptr("tap 60 605")
swipe("morning", 23, 2); shot(3)
P
python3 /tmp/t.py; cat /tmp/l'
magick montage out/words-[123].png -tile 3x1 -geometry 520x+6+6 -quality 88 docs/words.jpg
