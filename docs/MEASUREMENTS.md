# Measurements

On an iPhone XR (Apple A12, 828×1792 at scale 2) with Orchard, 2026-12-29, by `bench/phone.sh`: 25 presses of 70 ms
each from a virtual pointer, in a labwc without a screen, one keyboard after the other. The usual value is the median.
Times are taken where messages enter and leave the keyboard.

## Against the stock keyboard

| | pkeys | stock (wvkbd) |
|---|---|---|
| Letter sent after the press | 0.15 ms, worst 0.18 | 70.9 ms: when the finger leaves |
| Letter that has more behind it (e, a, о…) | 70.5 ms: when the finger leaves | 70.9 ms |
| Press to picture handed over | 0.85 ms, worst 2.8 | 1.55 ms, worst 6.1 |
| Memory, shown | 9.5 MB | 21.8 MB |
| Memory, hidden | 7.2 MB | not measured |
| Memory, emoji page open | 21.6 MB | has none |

The 70 ms are the length of the test's own press: what waits for the finger to leave takes as long as the finger does.

The test's compositor had pkeys' picture 2.5 ms after the press, 5.2 at worst. A real screen adds up to one frame,
16.7 ms at 60 Hz, for any keyboard.

Opening the emoji page takes 98 ms (one press, on an earlier build of the same day): it reads the font, 10 MB, each
time, and frees it after.

These are with single files of Inter. With `inter-font` of Arch, which has all of Inter in one file of 13 MB, the
emoji page needs 33 MB while it is open; everything else is the same.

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
- Battery.
- How the vibration feels: it asks for strength 0.36 for 11 ms, where the stock keyboard has 0.8 for 18 ms.
