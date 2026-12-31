#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
"""invent.py en|ru|nl|nl-be TEXT COUNT [aim=0.3] [ends=0.35] [round=0.5] [shake=0.03] [speed=1]: made up swipes over the words
of a text, for examples/score.rs. Lengths are in widths of a key: how far from the middles of the keys the finger aims
(at the ends more), how much it rounds corners, how it trembles. Not people: only for languages without swipes of any,
and to see what each kind of carelessness costs."""
import random, re, sys

ROWS = {
    "en": ["qwertyuiop", "asdfghjkl", "zxcvbnm"],
    "ru": ["йцукенгшщзх", "фывапролджэ", "ячсмитьбю"],
    "nl": ["qwertyuiop", "asdfghjkl", "zxcvbnm"],
    "nl-be": ["azertyuiop", "qsdfghjklm", "wxcvbn'"],
}
language, text, count = sys.argv[1], sys.argv[2], int(sys.argv[3])
how = dict(aim=0.3, ends=0.35, round=0.5, shake=0.03, speed=1.0) | {k: float(v) for k, v in (a.split("=") for a in sys.argv[4:])}
rows = ROWS[language]
most = max(map(len, rows))
W = 406 / most
keys = {c: ((i + 0.5 + (most - len(r)) / 2) * W, (y + 0.5) * 54) for y, r in enumerate(rows) for i, c in enumerate(r)}
shown = ";".join(f"{c},{x:.1f},{y:.1f}" for c, (x, y) in keys.items())
random.seed(5)
words = [w for w in re.findall(r"[^\W\d_]+(?:['’-][^\W\d_]+)*", open(text).read())]
random.shuffle(words)
for w in words:
    way = [keys.get({"ё": "е", "ъ": "ь"}.get(c, c)) for c in w.lower() if c not in "'’-"]
    way = [p for i, p in enumerate(way) if i == 0 or p != way[i - 1]]
    if None in way or len(way) < 2:
        continue
    aim = lambda i: how["ends"] if i in (0, len(way) - 1) else how["aim"]
    way = [(x + random.gauss(0, aim(i)) * W, y + random.gauss(0, aim(i)) * W) for i, (x, y) in enumerate(way)]
    # From key to key, slower at each; a point for each 4 ms.
    fine = []
    for a, b in zip(way, way[1:]):
        far = ((b[0] - a[0]) ** 2 + (b[1] - a[1]) ** 2) ** 0.5 / W
        n = max(3, int((60 + 45 * far) / how["speed"] / 4))
        for i in range(n):
            t = i / n
            t = t * t * (3 - 2 * t) * 0.6 + t * 0.4
            fine.append((a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t))
    fine.append(way[-1])
    # Rounded: each point is the mean of those as near as this along the way, but not at the ends.
    out, reach = [], int(how["round"] * 14 / how["speed"])
    for i in range(0, len(fine), 4):
        r = min(reach, i, len(fine) - 1 - i)
        near = fine[i - r : i + r + 1]
        x, y = (sum(p[k] for p in near) / len(near) + random.gauss(0, how["shake"]) * W for k in (0, 1))
        out.append(f"{x:.1f},{y:.1f},{i * 0.004:.3f}")
    if len(out) > 2:
        print("\t".join([w.replace("’", "'"), f"{W:.2f}", shown, ";".join(out)]))
        count -= 1
        if count == 0:
            break
