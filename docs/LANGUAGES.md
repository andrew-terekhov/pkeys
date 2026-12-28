# Languages

## Removing one, or changing the order

No need to build anything. In `~/.config/pkeys/config`:

    languages = en

Only these are there, and the first is the one it starts with: `languages = ru, en` starts with Russian. With a single
language the globe goes away. Without this line all languages are there. It is read each time the keyboard comes up, so
hide it and show it again.

The codes are those in `src/board.rs`; at present `en` and `ru`. Unknown ones are passed over, and if none is known all
languages are there.

## Adding one

Three places, and the tests say if one was forgotten. The example is Mongolian.

### 1. The keys: `LANGUAGES` in `src/board.rs`

```rust
Language {
    code: "mn",    // in the settings
    name: "МО",    // in the corner of the space bar
    abc: "АБВ",    // on the key that goes back to the letters
    pages: [
        ["фцужэнгшүзк", "йыбөахролдп", "ячёсмитьв"],
        ["1234567890", "-/:;()₮&@\"", ".,?!'"],
        ["[]{}#%^*+=", "_\\|~<>$€£•", ".,?!'"],
    ],
},
```

The pages are the letters, `123` and `#+=`, three rows each. Write small letters; capitals come by themselves. The
longest row sets the width of a key: up to 12 fit on a phone. The third row shares its line with Shift and Back, so
it should have at least two keys fewer than the longest.

### 2. Behind held keys: `others` in `src/board.rs`

Letters without a key of their own, the likeliest first:

```rust
'ш' => "щ",
'ё' => "е",
'в' => "ю",
```

This holds for every language that has the letter, so Russian gets `щ` and `ю` there as well. `ъ` needs nothing: it is
behind `ь` already, for Russian. A letter with something behind it is sent when the finger leaves and not when it lands,
so add only what is needed.

### 3. Characters that are new: `EXTRA` in `src/keymap.rs`

Everything typed needs a place in the keymap. American and Russian letters have one. Add the others at the end of
`EXTRA`, the small letter and then the capital. Two share a key; where the list ends with one alone, as here, a sign
such as `₮` goes first and joins it:

```rust
…„“”’‘₮өӨүҮ
```

Now build and look:

    ./build.sh test

`every_key_writes_something_real` names the first character that has no place yet. Then `./build.sh amd64` or `arm64`.

### Limits

- `EXTRA` has room for 182 characters, and 115 are used. The test `spare_keys_are_enough` fails when it is full.
- Letters from `EXTRA` can't be used with ctrl, alt or Super: apps don't know those keys. Russian can, because its
  letters are on the keys where they really are. The keymap has room for only one such alphabet beside the American
  one, as emoji take the last two of xkb's four layouts. To give another one that place, put its rows in `RU` and its
  xkb name for `ru` in `text()`, both in `src/keymap.rs`; Russian letters then need places in `EXTRA`.
- Writing from right to left, and letters that are put together from several keys (Chinese, Japanese, Korean), need
  more than this.
- The font must have the letters. Inter and Noto Sans have Latin, Greek and Cyrillic.

## Taking one out of the program

Rarely worth it: a language costs a few hundred kilobytes for its letters, and none once the settings leave it out.
Delete its block from `LANGUAGES`. Tests that type in that language then fail, and if only one is left also the one
that presses the globe: delete those too. `RU` in `src/keymap.rs` can stay.
