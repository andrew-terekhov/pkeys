# Languages

## Turning them on

At first there is only English. In `~/.config/pkeys/config`:

    languages = en, fr

| Code | Language |
|---|---|
| `en` | English |
| `ru` | Russian |
| `fr` | French, AZERTY |
| `de` | German, QWERTZ |
| `nl` | Dutch |
| `nl-be` | Dutch as in Belgium, AZERTY |

French and German letters are where the iPhone has them, and held ones have what they have there and a little more, the
likeliest first. One key differs: after `n` the French iPhone has a key that writes an apostrophe after a letter and a
lone `´` anywhere else. Here it is always the apostrophe, as pkeys doesn't know what stands before the cursor. `´`
never joins a letter on the iPhone either; é, è and ê are behind `e`.

Dutch has the keys of English, and `nl-be` those of French, as in Belgium. Behind their vowels ë, ï, ö and ü come
right after the acute ones. Both write the same words.

Only those named are there, and the first is the one it starts with: `languages = ru, en` starts with Russian. The
globe goes from one to the next; with a single language there is no globe. The line is read each time the keyboard comes
up, so hide it and show it again. No need to build anything.

Unknown codes are passed over. If none is known, or without this line, there is only English.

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
    first: &[('ш', "щ"), ('в', "ю")],    // see 2
},
```

The pages are the letters, `123` and `#+=`, three rows each. Write small letters; capitals come by themselves. The
longest row sets the width of a key: up to 12 fit on a phone. The third row shares its line with Shift and Back, so
it should have at least two keys fewer than the longest.

### 2. Behind held keys: `others` in `src/board.rs`

Letters without a key of their own, the likeliest first:

```rust
'ё' => "е",
```

This holds for every language that has the key. `ъ` needs nothing: it is behind `ь` already, for Russian. A letter with
something behind it is sent when the finger leaves and not when it lands, so add only what is needed.

What only one language should have goes into its `first`: Mongolian has `щ` behind `ш` and `ю` behind `в`, but Russian
has keys for them. Holding a key alone gives the first one, and `first` comes before `others`, so it also changes the
order. French has `à` before `á`:

```rust
first: &[('a', "àâæ")],
```

### 3. Characters that are new: `EXTRA` in `src/keymap.rs`

Everything typed needs a place in the keymap. American and Russian letters have one. Add the others at the end of
`EXTRA`, the small letter and then the capital. Two share a key, so a sign such as `₮`, which has no capital, goes last:

```rust
…₩·ōŌөӨүҮ₮
```

Now add its code to the table above, build and look:

    ./build.sh test

`every_key_writes_something_real` names the first character that has no place yet. Then `./build.sh amd64` or `arm64`.

### 4. Words, if there are to be any

Without a word list a language has no offers and can't be swiped; all else works. To make one, add the language to
`LANGUAGES` in `words/make.py`: its letters that have a key of their own, a spelling dictionary, and how many words to
keep. wordfreq has some 40 languages. Mind the licence of the spelling dictionary. Then:

    words/make.sh mn

This writes `words/mn.words`, and pkeys finds it by its name. A code with a hyphen is the same language on other keys
and has the same words: `nl-be` reads `nl.words`, and learns into the same file as `nl`. A letter behind a held key is swiped over that key:
`fold` in `words/src/lib.rs` must know which one, if it is more than an accent that the table there has.

### Limits

- `EXTRA` has room for 182 characters, and 130 are used. The test `spare_keys_are_enough` fails when it is full.
- With ctrl, alt or Super, Latin letters are what they say, wherever they are: ctrl with A on AZERTY is ctrl+A.
  Letters from `EXTRA` do nothing useful with them: apps don't know those keys. Russian can, because its
  letters are on the keys where they really are. The keymap has room for only one such alphabet beside the American
  one, as emoji take the last two of xkb's four layouts. To give another one that place, put its rows in `RU` and its
  xkb name for `ru` in `text()`, both in `src/keymap.rs`; Russian letters then need places in `EXTRA`.
- Writing from right to left, and letters that are put together from several keys (Chinese, Japanese, Korean), need
  more than this.
- The font must have the letters. Inter and Noto Sans have Latin, Greek and Cyrillic.

## Taking one out of the program

Rarely worth it: a language costs a few hundred kilobytes for its letters, and none once the settings leave it out.
Delete its block from `LANGUAGES`. Tests that choose that language then fail: delete those too. Keep `en`
first: the first is the one that is there without settings. `RU` in `src/keymap.rs` can stay.
