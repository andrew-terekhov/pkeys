# pkeys

![The dark and the light theme, two of Omarchy, and emoji](docs/themes.jpg)

An on-screen keyboard for wlroots desktops (labwc, sway) on phones. English, and in the settings Russian, French
(AZERTY), German (QWERTZ) and Dutch, laid out as on an iPhone, with emoji and a row with esc, ctrl and the arrows. It has keys
for Super (twice for Super alone), for putting it away and for starting dictation, and buzzes for each key where
feedbackd runs. In English, Russian and Dutch it offers words as you type, and writes a word when a finger slides over its
letters. It needs few megabytes: the processor draws only the keys that changed.

    pkeys                starts it and shows it; when it already runs, only shows it
    pkeys --hidden       starts it without showing it
    pkeys show|hide|toggle|quit
    pkeys theme [NAME]   says which theme is on, or chooses another
    pkeys forget [WORD]  forgets the words it learned from you, or one of them
    pkeys enable         on Orchard: makes it the keyboard of the desktop, now and from each login on
    pkeys disable        brings the stock keyboard back

## On Orchard

`pkeys enable` puts pkeys in the place of the stock keyboard, and `pkeys disable` undoes it. It opens after a tap on a
field, never by itself; put away, it stays away until the field is tapped again. The tile and the panels of the desktop
work as before.

`enable` changes one line of `~/.config/labwc/rc.xml` and adds one to `~/.config/labwc/autostart`, with a copy of each
beside it (`.before-pkeys`). Both lines look for the program first: if it is ever removed without `disable`, the stock
keyboard is back at the next login. After an update, `pkeys enable` starts the new version right away; otherwise the
next login does.

## Settings

`~/.config/pkeys/config`, read each time the keyboard comes up:

    theme = dark
    dictation = omarchy-dictation toggle
    sounds = on
    languages = en, ru
    suggestions = on
    swipe = on
    learn = on
    capitals = on

Themes are `dark`, `light` and `system`, which takes the colours of the theme of Omarchy and follows it when it
changes.
`dictation` is what the microphone runs, in a shell.
`sounds` are two soft notes when dictation starts and two lower ones when it stops; `off` silences them.
`languages` are the ones the globe goes through, the first one first: `en`, `ru`, `fr` (AZERTY), `de` (QWERTZ),
`nl` and `nl-be` (Dutch on AZERTY, as in Belgium).
Without this line there is only English, and no globe.
`suggestions`, `swipe`, `learn` and `capitals` are described below; `off` turns each of them off.
Another input method, such as Fcitx, needs both `suggestions` and `swipe` off, and may still have to be started again
after the emoji were open.

Touch `123` and slide to a sign without lifting the finger: it is written when you lift it, and the letters are back.

## Words

![Words offered while typing, a finger halfway through swiping "morning", and what else the swipe could have been](docs/words.jpg)

While you type a word, the three likeliest stand above the letters, in the place of esc, ctrl and the arrows; a tap
writes one. Nothing is ever corrected by itself. The keys are back when the word is finished, or after × at the right,
which sends the words away until the next one. In a terminal the keys always stay.

Slide from letter to letter without lifting the finger, and the word is there when you lift it. What else it could have
been stands above the letters: a tap puts it in its place, and Back takes the whole word away. The space comes by itself
before the next word, but not before a comma. Double letters need nothing special. ъ is written over ь, ё over е.

`capitals` turns Shift on where a sentence starts: in an empty field, on a new line and after `.`, `!` or `?` and a space.
Press Shift to have a small letter. It does so only in fields for plain text, so not in terminals, addresses and
passwords, or where the app doesn't say what a field is for.

`learn` remembers the words you write, so that they come sooner, and new ones from the second time on. They stay on
the phone, in `~/.local/share/pkeys`, one file for each language, which you can read and change. Nothing is learned in a
terminal, in fields for passwords, numbers and addresses, or where the app doesn't say what a field is for.
In password fields no words are offered or swiped either.

All of it works without a network. For French and German there are no words yet. [How it works](docs/WORDS.md), with
where the words come from.

## Dictation

The microphone runs `omarchy-dictation toggle`, and so the dictation engine chosen in Omarchy, unless `dictation` in the
settings names something else. A good match is [tinyasr-dictate](https://github.com/andrew-terekhov/tinyasr-dictate): it
works offline, on the phone itself, and types each sentence as soon as you pause.
[Install it](https://github.com/andrew-terekhov/tinyasr-dictate#on-orchard), then choose it with
`omarchy-dictation-use tinyasr`.

Checked with pkeys: English and Russian, which are on from the start. tinyasr-dictate itself adds other languages, and
downloads the models they need. For German:

    tinyasr-dictate languages add de

[Its list of languages](https://github.com/andrew-terekhov/tinyasr-dictate/blob/main/docs/LANGUAGES.md) has all the
codes. The languages of the keyboard are set separately, with `languages` in the settings of pkeys.

While tinyasr-dictate or voxtype listens, the microphone is lit: white on the dark theme, black on the light one, in the
accent with `system`. After you stop it is grey until the rest of the text is there. Other programs work too, but
nothing shows that they listen.

## Notes

Held keys have more: е has ё, ь has ъ, `'` has a backtick, `-` has dashes, and so on. After a sign and a space the
letters come back.

`PKEYS_PROF=1` writes how long each press took: from the finger to the key sent, to the frame drawn, and to
the frame on the screen, and how long it took to read a swipe. It never writes which key or word it was.

The words are in `en.words`, `ru.words` and `nl.words`, in a folder `words` beside the program, in `/usr/share/pkeys`, or in the one
that `PKEYS_WORDS` names. Without them everything else works as before.

Needs `wlr-layer-shell-v1`, `virtual-keyboard-v1`, and Inter, Noto Sans or DejaVu Sans; for emoji Noto Color Emoji.
Inter looks best (`inter-font` on Arch). `PSHELL_FONTS` can name a folder with fonts that aren't installed; `enable`
looks for a folder `fonts` beside the program.

## Building

`./build.sh amd64` or `arm64` puts the program and its words in `out/`; it needs only Docker. For `arm64`
name an image with Rust, the target `aarch64-unknown-linux-gnu` and `cargo-zigbuild` in `PKEYS_CROSS`. With Rust
installed, `cargo build --release` does as well.

## More

- [How it works](docs/ARCHITECTURE.md)
- [Words: offers, swiping, and where they come from](docs/WORDS.md)
- [Measurements](docs/MEASUREMENTS.md)
- [Adding and removing languages](docs/LANGUAGES.md)

## Origin

The sign on Super is from the font of [Omarchy](https://github.com/basecamp/omarchy) (MIT). The way
keys are drawn and how they answer to fingers come from [pShell](https://github.com/apexsur/pShell)
(`src/launcher/keys.rs`); text and shapes from [pshell-kit](https://github.com/apexsur/pshell-kit). AGPL-3.0-or-later, as they are.

The word lists `words/*.words` are data with a licence of their own, CC BY-SA 4.0: see [words/NOTICE.md](words/NOTICE.md).
