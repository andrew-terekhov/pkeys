# pkeys

An on-screen keyboard for wlroots desktops (labwc, sway) on phones: English and Russian, a row with Esc, Ctrl
and the arrows, a key that puts it away, and a buzz for each key where feedbackd runs. It needs few megabytes:
the processor draws only the keys that changed.

    pkeys                starts it and shows it; when it already runs, only shows it
    pkeys --hidden       starts it without showing it
    pkeys show|hide|toggle|quit

`PKEYS_PROF=1` writes how long each press took: from the finger to the key sent, to the frame drawn, and to
the frame on the screen. It never writes which key it was.

Needs `wlr-layer-shell-v1`, `virtual-keyboard-v1`, and Inter, Noto Sans or DejaVu Sans.

## Origin

The look, the layout of the keys and how they answer to fingers come from
[pShell](https://github.com/apexsur/pShell) (`src/launcher/keys.rs`);
text, icons and colours from [pshell-kit](https://github.com/apexsur/pshell-kit). AGPL-3.0-or-later, as they are.
