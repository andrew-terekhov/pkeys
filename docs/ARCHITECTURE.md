# How pkeys works

One process, one thread, one loop in `src/main.rs`. It waits for the compositor, for its own socket and for a few
files, and does nothing in between: no timer runs while no key is held, nothing moves and nobody dictates.

    finger ──> main ──> board ──> main ──> compose ──> line ──> virtual keyboard ──> the app
                          │                   │
                          │                 words (which word is meant)
                          └──> look ──> screen ──> the compositor

What was typed is sent before anything is drawn, so drawing never delays a letter.

| File | What it does |
|---|---|
| `main.rs` | Wayland, the loop, the slide in and out, the commands |
| `board.rs` | Which keys there are and where, and what fingers do to them. Knows nothing of the screen |
| `compose.rs` | What stands before the cursor, and what to send to change it |
| `words/` | A crate of its own: word lists, completing, reading swipes. See [WORDS.md](WORDS.md) |
| `practice.rs` | Writing down swipes on purpose, to measure how well they are read |
| `keymap.rs` | Which key of a real keyboard writes a character; the xkb keymap |
| `line.rs` | What is on its way to the app, in order: keys, and emoji as text |
| `emoji.rs` | The emoji, by kind |
| `look.rs` | Draws the keys that look different from before |
| `screen.rs` | The buffers shared with the compositor |
| `config.rs` | The settings, the themes, the colours of Omarchy |
| `dictation.rs` | Whether something is being dictated, for the light on the microphone |
| `sound.rs` | The two notes when dictation starts and stops, by the player of PipeWire |
| `buzz.rs` | Vibration, by feedbackd |
| `policy.rs` | When the keyboard opens and closes by itself |
| `place.rs` | Taking the place of the stock keyboard |
| `desktop.sh` | `enable`, `disable`, and keeping it running |

## Sizes

`Shape::of` in `board.rs` chooses rows and sides by the width and the height of the screen: a phone upright or on its
side, or a tablet, whose shorter side has 600 dp or more. Letters, signs and gaps are measured in units, which are 1 dp
on a phone and 1.25 on a tablet, and less where the keys would else take more than 58 % of the height. The layer only
learns its width, so the height comes from `xdg-output`; without it every screen is taken for a phone, by its width.
When the screen turns, the new width and the new size of the output come in any order, and the shape is right after
both.

## Fingers

`Board::touch` gets each touch and gives back what was typed. A key acts at one of two moments:

- **When the finger goes down**: letters with nothing behind them, esc, tab, Back and the arrows. The last two
  repeat while held.
- **Both**: `123` shows the signs when the finger goes down, and what it has slid to is written when it goes up.
- **When it goes up**: letters with something behind them, since holding for 0.4 s opens the strip above, and keys
  that change the keyboard: Shift, ctrl, alt, Super, the globe, `ABC`, Enter. A second finger going down also makes
  them act, so two thumbs keep their order.

The strip opens with its first letter lit, right over the finger, and the others go on to the right. Where they don't
fit they go to the left, as on iOS. What is lit stays until the finger has slid 8 dp, since a resting thumb trembles.

Thumbs land low. All of the bottom strip below `123` therefore belongs to `123`, and its first 12 dp belong to the
row of the space bar.

The microphone is the one key that must not be hit by accident, so it is less than its place in the row: 22 dp around
its middle, which is the circle that is drawn and a little more. A touch beside it does nothing, not even buzz: nobody
aims there, and Enter or Hide by accident would be no better. The 12 dp below Enter are still Enter's. It acts when the
finger is lifted from it. Sliding off cancels it, and so does a second finger, which makes other keys act. How short
the touch was doesn't matter: a quick tap is as short as a brush.

Shift, ctrl and alt are for one key, or stay on when pressed twice quickly. Super never stays on, because with some
letters it closes windows; pressed twice it is Super alone.

A finger that came down on a letter swipes once it is 0.6 of a key away and over another one. Until then it is a tap, and
a letter with nothing behind it has been written already: that way typing is as quick as without swiping. If the word
starts with that letter only the rest of it is sent, and else Back first. A letter that was held until its strip opened
doesn't swipe, and neither does anything with ctrl, alt or Super. A second finger ends a swipe, as it ends a press.

## Typing

Text goes through `zwp_virtual_keyboard_v1` with a keymap of our own, as from a real keyboard, so it works in every
app, in terminals and in XWayland. The keymap has four layouts, which is all that xkb allows:

| Layout | What it has |
|---|---|
| 1 | American. Spare keys hold what no layout has: é, €, №, « |
| 2 | Russian, on the keys where it really is |
| 3, 4 | Emoji |

Emoji beyond `U+FFFF` go as text by `zwp_input_method_v2` where the app takes that, because Chromium cuts their keysyms
to 16 bits: 😀 became `U+F600`. Elsewhere, as in XWayland, they are keys. `line.rs` keeps the order of the two:

- The compositor drops text that crosses with news of the field. A `wl_display.sync` after it tells, and it goes again.
- GTK and Firefox may read text before a key that came first, when they are busy. So an emoji right after a key waits
  until the app has said what the key did, for 0.6 s at most. In an app that lags further behind than that, a Back and
  the emoji after it can still change places. Keys never wait for the app, only for an emoji before them.

There can be only one input method. With `suggestions` and `swipe` both off, pkeys is it only from when the emoji are
opened until the keyboard is away.

With ctrl, alt or Super a key is always sent in layout 1, so ctrl with С on the Russian page is the ctrl+C that apps
know. An emoji must be one character. The red heart gets `U+FE0F` after it to be in colour.

## Dictation

`dictation.rs` says what a dictation program does now. The kernel tells when such a program starts or writes its state;
while one works it is asked again each 0.25 s, and each 0.05 s for up to 2 s after the microphone was pressed or a
program showed up. When `App::listen` sees it start or stop, a thread makes the notes, gives them to `pw-cat` as a file
in memory and waits for its end, so the loop doesn't. What is only found when the keyboard comes up makes no sound,
and neither does what happens while it is hidden.

## Drawing

The processor draws, with no graphics driver loaded: that costs a millisecond and saves about 44 MB (see
[MEASUREMENTS.md](MEASUREMENTS.md)). `look.rs` compares each key with what the picture has and draws only those that
changed; the compositor is told of only those parts. A test checks that the parts add up to the same picture as
drawing everything.

Letters are drawn once at the start and kept as masks, and the fonts are let go. Emoji are drawn when their page
opens, and they and the fonts are freed when it closes. While the keyboard is hidden its buffers are freed too.

The slide is a margin of the layer that the compositor moves; the picture stays the same.

The way of a finger is drawn over the copy that the compositor gets and not into the picture, so no key is drawn again
when the finger moves on. It has no timer: it ends with the finger.

## The light on the microphone

`dictation.rs` knows two programs, by what they leave in `$XDG_RUNTIME_DIR`. tinyasr-dictate was checked in version
0.2.0; [it describes the same](https://github.com/andrew-terekhov/tinyasr-dictate/blob/v0.2.0/docs/ARCHITECTURE.md#the-socket).

| Microphone | tinyasr-dictate: `status` sent to `tinyasr-dictate/socket` | voxtype: the file `voxtype/state` |
|---|---|---|
| lit | `recording` | `recording`, `streaming` |
| grey | `recognizing`, `typing` | `transcribing` |
| off | an empty answer, or nobody answers | anything else, or no file |

tinyasr-dictate types sentences while it still records, and answers `recording` all the while, so the light stays on
until the recording ends. Then it answers `recognizing`, also while it types the last sentences; `typing` comes only
when it is set to type everything at the end. After `cancel` the answer is empty. The socket is there only while it
works.

## Opening by itself

This needs the labwc of Orchard, which tells a listener what happens, one line each: `field on 1`, `press`,
`release 60 1`. `pkeys listen` is that listener. It only passes the lines on to the running pkeys, because labwc
starts it before there is a screen to connect to, and because pkeys can then be replaced without touching labwc.

The rules, in `policy.rs`:

- It opens when a field gets the focus within 0.6 s of a touch, or is tapped while it has it. An app that focuses its
  own field opens nothing.
- Put away, it stays away until the field is tapped.
- A window that comes back has the keyboard as it was left. Then it neither slides in nor out: labwc moves the window with
  the keyboard in it, and a slide of our own would leave a bare strip in between.
- Typing on a real keyboard puts it away.

Text input version 1 can't tell a tap on the field from one beside it. Most apps drop the focus on a tap beside it, so
pkeys waits 0.2 s and opens only if the field still has it.

## In place of the stock keyboard

The desktop's tile, its panels and its theme switcher all run `omarchy-keyboard`, which belongs to the system.
`pkeys --desktop` changes nothing of it and takes the place of the program behind it:

- It listens on `omarchy-keyboard.sock`, where that command says what the person asked for.
- It writes `omarchy-keyboard-visible`, which the desktop reads.
- `omarchy-keyboard` also sends signals to the keyboard it started and checks that this is the right program. So
  pkeys starts that very program and stops it before its first instruction. It takes 48 KB, ignores the signals, and
  goes when pkeys goes.
- If the desktop starts the real one anyway, pkeys sees the new process number, ends it and puts the stand-in back.

The layer is called `wvkbd-pkeys`: labwc knows a keyboard by the first five letters, and then keeps it with its window
in the overview.

One thing remains: `omarchy-keyboard restart`, which runs with each new theme, waits 2 s for the stand-in to end and
then says `Prior keyboard did not stop`. This is harmless.

`pkeys enable` runs `src/desktop.sh`, which is part of the program. Its `session` part is what the autostart runs: it
starts pkeys again if it dies, and after five quick failures brings the stock keyboard back.

## Checking

    ./build.sh test          the unit tests
    bench/run.sh [APP...]    types into foot, xterm, GTK 3, Qt 6 and Firefox in a labwc without a screen
    bench/run.sh words [APP...]   swipes and takes offers there; with SECRET=1 and gtk, in a password field
    bench/turn.sh            rotation, other scales, quick hiding and showing
    bench/themes.sh          every theme, and changing it while the keyboard is up
    bench/shots.sh           the pictures of words and swiping in the README
    bench/dictation.sh       the light on the microphone, in each theme
    bench/desktop.sh BINARY  on the phone: opening, closing and the commands of the desktop
    bench/flash.sh BINARY    on the phone: records the change from one window to another and back
    bench/enable.sh BINARY   on the phone: enabling, removing the program, disabling
    bench/swipes.sh BINARY   on the phone: reading swipes, processor time, memory, and whether it sleeps
    bench/phone.sh BINARY    on the phone: times and memory, beside the stock keyboard

The last five run in a labwc of their own and don't touch the desktop. `bench/run.sh` and its neighbours need the image
`pkeys-bench` (`docker build -t pkeys-bench bench`).
