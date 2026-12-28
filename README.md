# pkeys

![The dark and the light theme, two of Omarchy, and emoji](docs/themes.jpg)

An on-screen keyboard for wlroots desktops (labwc, sway) on phones. English and Russian, laid out as on an iPhone,
with emoji and a row with esc, ctrl and the arrows. It has keys for Super (twice for Super alone), for putting it away
and for starting dictation, and buzzes for each key where feedbackd runs. It needs few megabytes: the processor draws
only the keys that changed.

    pkeys                starts it and shows it; when it already runs, only shows it
    pkeys --hidden       starts it without showing it
    pkeys show|hide|toggle|quit
    pkeys theme [NAME]   says which theme is on, or chooses another

## On Orchard

`pkeys --desktop` takes the place of the keyboard of Omarchy, and `pkeys listen` reads what labwc tells about text
fields (`<onScreenKeyboard listener="…" />`). It opens after a tap on a field, never by itself; put away, it stays
away until the field is tapped again. The tile and the panels of the desktop work as before. `phone/replace.sh`
sets this up from a folder with the program, and `phone/stock.sh` undoes it.

## Settings

`~/.config/pkeys/config`, read each time the keyboard comes up:

    theme = dark
    dictation = omarchy-dictation toggle
    languages = en, ru

Themes are `dark`, `light` and `system`, which takes the colours of the theme of Omarchy and follows it when it
changes. `dictation` is what the microphone runs, in a shell.
`languages` are the ones the globe goes through; leave one out and it is gone.

## Notes

Held keys have more: е has ё, ь has ъ, `'` has a backtick, `-` has dashes, and so on. After a sign and a space the
letters come back.

`PKEYS_PROF=1` writes how long each press took: from the finger to the key sent, to the frame drawn, and to
the frame on the screen. It never writes which key it was.

Needs `wlr-layer-shell-v1`, `virtual-keyboard-v1`, and Inter, Noto Sans or DejaVu Sans; for emoji Noto Color Emoji.
Inter looks best. `PSHELL_FONTS` can name a folder with fonts that aren't installed.

## Building

`./build.sh amd64` or `arm64` puts the program in `out/`; it needs only Docker. For `arm64` it uses an image called
`gputube-cross`, which is any image with Rust, the target `aarch64-unknown-linux-gnu` and `cargo-zigbuild`. With Rust
installed, `cargo build --release` does as well.

## More

- [How it works](docs/ARCHITECTURE.md)
- [Measurements](docs/MEASUREMENTS.md)
- [Adding and removing languages](docs/LANGUAGES.md)

## Origin

The sign on Super is from the font of [Omarchy](https://github.com/basecamp/omarchy) (MIT). The way
keys are drawn and how they answer to fingers come from [pShell](https://github.com/apexsur/pShell)
(`src/launcher/keys.rs`); text and shapes from [pshell-kit](https://github.com/apexsur/pshell-kit). AGPL-3.0-or-later, as they are.
