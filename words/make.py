#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
"""make.py CACHE OUT LANGUAGE...: makes the word lists of pkeys, OUT/<language>.words.

Run it by make.sh, which brings the right versions of its modules. What it reads is fetched once into CACHE, each at
one fixed version. The same versions give the same bytes. The format is described in docs/WORDS.md.
"""
import math, pathlib, re, struct, sys, unicodedata, urllib.request
import wordfreq

LIBRE = "https://raw.githubusercontent.com/LibreOffice/dictionaries/79195b017e6d70151337856c59e7d13d311d6630/"
FREQUENCY = "https://raw.githubusercontent.com/hermitdave/FrequencyWords/525f9b560de45753a5ea01069454e72e9aa541c6/content/2018/"

# letters: those with a key of their own. most: how many words to keep. rare: a word that no spelling dictionary knows
# stays only when it is at least this frequent (Zipf scale: 3 is once in a million words). joined: how many words with
# a hyphen, which wordfreq doesn't count.
LANGUAGES = {
    "en": dict(letters="abcdefghijklmnopqrstuvwxyz", spelling=["en/en_US"], most=100_000, rare=2.6, joined=2000),
    "ru": dict(letters="абвгдежзийклмнопрстуфхцчшщъыьэюя", spelling=["ru_RU/ru_RU"], most=250_000, rare=2.6, joined=3000),
    "nl": dict(letters="abcdefghijklmnopqrstuvwxyz", spelling=["nl_NL/nl_NL"], most=150_000, rare=2.6, joined=2000),
}
SINGLE = {"en": "ai", "ru": "авикосуя", "nl": "u"}
# The same, in words with a hyphen: e-mail, t-shirt, x-ray.
SINGLE_JOINED = {"en": {"e", "t", "x"}}
# Words that spelling dictionaries leave out on purpose. Whoever uses them can still teach them to pkeys.
RUDE = {"ru": r"ху[йеёяию]|пизд|[её]б[аеёиулнщ]|бля(?!ш|х)|муд[аои][кзл]|пид[оа]р|шлюх|г[ао]ндон|залуп"}
# As they are without these, they'd look like mistakes; wordfreq has them in small letters only.
CAPITALS = {"en": ["I", "I'm", "I'll", "I've", "I'd"]}


def fetch(cache, url):
    path = cache / url.split("//")[1].replace("/", "_")
    if not path.exists():
        path.write_bytes(urllib.request.urlopen(url, timeout=60).read())
    return path.read_text(encoding="utf-8-sig")


def forms(aff, dic):
    """All forms a spelling dictionary knows, and those it never offers."""
    rules, never, wrong = {}, None, None
    # FLAG long: each flag is two characters (Dutch).
    wide = 2 if re.search(r"^FLAG\s+long", aff, re.M) else 1
    for line in aff.splitlines():
        p = line.split()
        if len(p) >= 5 and p[0] in ("SFX", "PFX"):
            strip, add = ("" if x == "0" else x for x in (p[2], p[3].split("/")[0]))
            end = p[0] == "SFX"
            when = re.compile(f"(?:{p[4]})$" if end else f"^(?:{p[4]})")
            rules.setdefault(p[1], []).append((end, strip, add, when))
        elif p[:1] == ["NOSUGGEST"]:
            never = p[1]
        elif p[:1] == ["FORBIDDENWORD"]:
            wrong = p[1]
    all, hidden = set(), set()
    for line in dic.splitlines()[1:]:
        if not line.strip() or line[0] in "#\t":
            continue
        stem, _, flags = line.split()[0].partition("/")
        flags = [flags[i : i + wide] for i in range(0, len(flags), wide)]
        if wrong and wrong in flags:
            continue
        ends, starts = {stem}, []
        for end, strip, add, when in (r for f in flags for r in rules.get(f, [])):
            if when.search(stem):
                if end and stem.endswith(strip):
                    ends.add(stem[: len(stem) - len(strip)] + add)
                elif not end and stem.startswith(strip):
                    starts.append((strip, add))
        new = ends | {add + w[len(strip):] for strip, add in starts for w in ends if w.startswith(strip)}
        (hidden if never and never in flags else all).update(new)
    return all, hidden


def key(word, letters):
    """The keys a word is written with: no capitals, accents, apostrophes or hyphens. None when one has no key."""
    out = ""
    for c in word.lower():
        if c not in letters:
            c = "".join(x for x in unicodedata.normalize("NFD", c) if not unicodedata.combining(x))
        if c in "'-":
            continue
        if not c or any(x not in letters for x in c):
            return None
        out += c
    return out


def chosen(language, cache):
    """What each word looks like, with its share of all words."""
    how = LANGUAGES[language]
    letters = how["letters"]
    known, hidden = set(), set()
    for name in how["spelling"]:
        a, h = forms(fetch(cache, LIBRE + name + ".aff"), fetch(cache, LIBRE + name + ".dic"))
        known |= a
        hidden |= h
    hidden = {w.lower() for w in hidden}
    small = {w for w in known if w == w.lower()}
    # Names: only known with a capital. Not those in capitals throughout, which are short for something.
    names = {w.lower(): w for w in sorted(known) if w[1:] == w[1:].lower() and w.lower() not in small}
    capitals = {w.lower(): w for w in CAPITALS.get(language, [])}
    short = {w.lower(): w for w in sorted(known) if len(w) > 1 and w == w.upper() and w.lower() not in small}
    rude = re.compile(RUDE.get(language, "$^"))
    counts = {}
    for w, p in wordfreq.get_frequency_dict(language, "large").items():
        if key(w, letters) and re.fullmatch(r"\w+('\w+)*", w):
            counts[w] = p

    named = {}
    if language == "ru":
        # Most people write е for ё, and so it is counted. Where the word with е is no other word, it is the same one.
        import pymorphy3
        morph = pymorphy3.MorphAnalyzer(lang="ru")
        real = morph.dictionary.words
        for w in [w for w in counts if "ё" in w]:
            plain = w.replace("ё", "е")
            if plain in counts and plain not in real and (w in real or w in small):
                counts[w] += counts.pop(plain)
        # Names that the spelling dictionary lacks.
        for w, p in counts.items():
            if w not in small and w not in names and w in real and math.log10(p) + 9 >= how["rare"]:
                if any(x in morph.parse(w)[0].tag for x in ("Name", "Surn", "Patr", "Geox")):
                    named[w] = w.capitalize()

    out = {}
    for w, p in counts.items():
        if len(w) == 1 and w not in SINGLE[language] or w in hidden:
            continue
        shown = capitals.get(w) or (w if w in small else names.get(w) or short.get(w) or named.get(w))
        if shown is None and (rude.search(w) or math.log10(p) + 9 < how["rare"]):
            continue
        out[shown or w] = p
    # A word without its apostrophe is only a mistake: "dont", but not "its".
    whole = {w.replace("'", "").lower() for w in out if "'" in w and w in known}
    for w in [w for w in out if w.lower() in whole and w not in known]:
        del out[w]

    lines = [l.rsplit(" ", 1) for l in fetch(cache, f"{FREQUENCY}{language}/{language}_full.txt").splitlines()]
    total, joined = sum(int(n) for _, n in lines), {}
    for w, n in lines:
        parts = w.split("-")
        stutter = len(set(parts)) == 1 and len(parts[0]) < 3 or len(parts) > 3
        good = all(x in small or x in names or x in SINGLE_JOINED.get(language, ()) for x in parts)
        good = good and all(len(x) > 1 or x in SINGLE_JOINED.get(language, ()) for x in parts)
        if len(parts) > 1 and good and not stutter and key(w, letters):
            if language == "ru":
                w = "-".join(x if x in counts else next((y for y in counts if y.replace("ё", "е") == x), x) for x in parts)
            joined[w] = joined.get(w, 0) + int(n) / total
            if len(joined) >= how["joined"]:
                break
    out.update(joined)
    best = sorted(out, key=lambda w: (-out[w], w))[: how["most"]]
    return {w: out[w] for w in best}


def pack(words, letters):
    code = {c: i for i, c in enumerate(letters)}
    list_ = sorted((bytes(code[c] for c in key(w, letters)), -p, w) for w, p in words.items())
    keys, starts, freq, ids, shown, text = b"", [0], [], [], [0], b""
    ends = [[] for _ in range(len(letters) ** 2)]
    parts = []
    for i, (k, p, w) in enumerate(list_):
        parts.append(k)
        starts.append(starts[-1] + len(k))
        freq.append(min(65535, round(-math.log(-p) * 2048)))
        ends[k[0] * len(letters) + k[-1]].append(i)
        if key(w, letters) != w:
            ids.append(i)
            text += w.encode()
            shown.append(len(text))
    keys = b"".join(parts)
    pad = lambda b: b + b"\0" * (-len(b) % 4)
    u32 = lambda l: struct.pack(f"<{len(l)}I", *l)
    bounds = [0]
    for e in ends:
        e.sort(key=lambda i: (freq[i], i))
        bounds.append(bounds[-1] + len(e))
    head = b"pkwords1" + u32([len(list_), len(letters), len(ids), len(keys), len(text)])
    return head + b"".join([
        u32([ord(c) for c in letters]), u32(starts), u32(bounds), u32([i for e in ends for i in e]), u32(ids), u32(shown),
        pad(struct.pack(f"<{len(freq)}H", *freq)), pad(keys), pad(text),
    ])


if __name__ == "__main__":
    cache, to = map(pathlib.Path, sys.argv[1:3])
    for language in sys.argv[3:] or LANGUAGES:
        words = chosen(language, cache)
        data = pack(words, LANGUAGES[language]["letters"])
        (to / f"{language}.words").write_bytes(data)
        print(f"{language}: {len(words)} words, {len(data)} bytes, rarest {math.log10(min(words.values())) + 9:.2f}")
