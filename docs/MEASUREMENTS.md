# Measurements

On an iPhone XR (Apple A12, 828×1792 at scale 2) with Orchard, 0.3.0 on 2026-12-31, by `bench/phone.sh`: 25 presses of
70 ms each from a virtual pointer, in a labwc without a screen, one keyboard after the other. The usual value is the
median of three such runs (nine for the stock keyboard), the worst is that of all of them.
Times are taken where messages enter and leave the keyboard.

## Against the stock keyboard

| | pkeys | stock (wvkbd) |
|---|---|---|
| Letter sent after the press | 0.16 ms, worst 0.23 | 70.9 ms: when the finger leaves |
| Letter that has more behind it (e, a, о…) | 70.5 ms: when the finger leaves | 70.9 ms |
| Press to picture handed over | 0.86 ms, worst 5.0 | 1.57 ms, worst 7.9 |
| Memory, shown, after typing | 11.3 MB | 22.0 MB |
| Memory, hidden | 7.5 MB | not measured |
| Memory, emoji page open | 23.4 MB | has none |

The 70 ms are the length of the test's own press: what waits for the finger to leave takes as long as the finger does.

The test's compositor had pkeys' picture 2.6 ms after the press, 8.6 at worst. A real screen adds up to one frame,
16.7 ms at 60 Hz, for any keyboard.

Opening the emoji page takes 98 ms (one press, on a build of 2026-12-29): it reads the font, 10 MB, each
time, and frees it after.

These are with single files of Inter. With `inter-font` of Arch, which has all of Inter in one file of 13 MB, the
emoji page needed 33 MB while it was open, in 0.1.0; everything else was the same.

## Words and swipes

The same phone and day, by `bench/swipes.sh` and `bench/phone.sh`. The memory of 0.2.1 is from 2026-12-30. How well words are found is in
[WORDS.md](WORDS.md).

| | 0.2.1 | 0.3.0 |
|---|---|---|
| Letter sent after the press | 0.16 ms | 0.16 ms |
| Press to picture handed over | 0.87 ms | 0.86 ms |
| Memory shown: all, own share, private | 9.7, 6.8, 3.3 MB | 10.1, 6.0, 3.6 MB |
| The same after 20 Russian swipes | | 15.1, 10.9, 3.6 MB |
| Hidden | 7.7, 5.8, 3.3 MB | 8.1, 4.9, 3.6 MB |
| Woken up in 10 s with nobody typing | 0 times | 0 times |

The own share of 0.3.0 is smaller here because the desktop ran the same program and shared its code. What swiping adds
is nearly all the word list, which the kernel reads from its file and can drop at any time.

The first four lines are from 2026-12-30, before the release:

| Time | usual | p95 | p99 | worst |
|---|---|---|---|---|
| Finding offers, Russian, processor busy | 0.006 ms | 0.026 | 0.046 | 0.9 |
| The same with thousands of learned words, an earlier build | 0.025 ms | 0.22 | 0.49 | 1.9 |
| Reading a swipe, Russian, 1500 in a row | 1.2 ms | 3.7 | 5.1 | 8.2 |
| Reading a swipe, English, 1500 in a row | 0.8 ms | 2.0 | 2.9 | 8.5 |
| Reading one in the keyboard, Russian, 20 swipes | 16.6 ms | 29 | | 29 |

The last line is what a person gets: between swipes the processor slows down, and then a word takes about as long as
one frame, at worst two. The keyboard waits meanwhile, but there is nothing to draw: the finger has just left.

Twenty swipes, about 15 s of them, took 1.4 s of processor time at that low speed, most of it for drawing the way of
the finger. From the finger's move to its picture handed over it was 1.3 ms, 4.0 at p95 and 21 at worst.

## As the keyboard of the desktop

`pkeys --desktop` right after the start, hidden: 5.8 MB, the listener 3.1 MB, the stand-in for the stock keyboard
0.05 MB. Together 9 MB. Memory is resident memory (`VmRSS`), so code that two of them share is counted twice.

## Graphics card or processor

The first version drew with OpenGL ES. These are from the same phone and script, a day earlier:

| | GPU | processor, first version |
|---|---|---|
| Press to picture handed over | 0.7 ms | 2.0 ms |
| Memory, shown | 53 MB | 8.6 MB |
| Memory, hidden | 46 MB | 6.7 MB |
| All keys anew | | 14 ms |

Nearly all of the 53 MB were the driver and its compiler. The present look has no metal or shadows and draws a pressed
key faster than that first version. The GPU version is in the first commit, in
`old/`.

## What isn't measured

- From the glass to the screen, with a camera.
- Battery. Neither the processor time nor the wakeups above are power.
- Swiping with a thumb on this phone: the swipes above came from a virtual pointer.
- How the vibration feels: it asks for strength 0.36 for 11 ms, where the stock keyboard has 0.8 for 18 ms.
