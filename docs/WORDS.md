# Words

How pkeys knows which word is meant, how well that works, and where the words come from. The code is the crate `words/`,
which knows nothing of the screen or of Wayland and can be tried on its own, and `src/compose.rs`, which writes.

## The lists

`words/en.words` has 96 000 words and `words/ru.words` 250 000, in all their forms. A list is one file that is mapped and
never copied. The kernel brings in what is looked at and can drop it again.

| Part | What it has |
|---|---|
| head | `pkwords1`; how many words, letters, odd words; bytes of keys and of text |
| letters | the characters that have a key, as Unicode numbers. All else counts keys by their place here |
| starts | where the keys of each word begin |
| ends, by ends | for each first and last letter, the words between them, the most used first |
| odd, starts | which words look different from their keys (ё, capitals, apostrophes), and where their text begins |
| costs | how rare each word is: 2048 times the natural logarithm, in 16 bits |
| keys | the words, sorted, one byte for each key |
| text | the odd words as they are written |

All numbers are little-endian with 32 bits, except the costs, and each part starts at a multiple of four.

Words are kept by the keys that write them. So `еще` finds `ещё`, `dont` finds `don't`, and both `все` and `всё` are
found by the same keys.

There is no trie: the words that start with something are next to each other in a sorted list, and looking through their
costs is quick enough (see [MEASUREMENTS.md](MEASUREMENTS.md)).

## Offers

`Words::complete` takes the most used words that start with what was typed. A word that is only one letter longer isn't
offered, since typing that letter is as quick. One that is the same but for ё, an apostrophe or a capital is preferred.

On 5000 sentences each from Tatoeba, by `words/examples/keys.rs`:

| | Russian | English | Dutch |
|---|---|---|---|
| Words of the text that the list has | 98.7 % | 98.8 % | 99.1 % |
| Offered before the last letter | 60.9 % | 64.2 % | 62.6 % |
| Keys saved, counting the space and the tap on the offer | 31.0 % | 35.2 % | 35.2 % |
| The same when it learns from the text as it goes | 32.5 % | 36.7 % | 36.5 % |
| Right after three letters, in words of five or more: first | 27.2 % | 42.9 % | 38.3 % |
| among the three | 45.6 % | 66.6 % | 58.6 % |

How much of a text the list has, by its size: Russian 94.2 % with 50 000 words, 96.9 % with 100 000, 98.7 % with
200 000. English 98.3 % with 50 000 and 98.7 % with all.

They stand in the row of esc, ctrl and the arrows, so that no height is lost, and only while there are any. In the 0.2 s
after the row has changed a touch on it does nothing: the finger was on its way to what was there before.

## Swiping

The idea is that of SHARK² (Kristensson and Zhai,
[UIST 2004](https://www.pokristensson.com/pubs/KristenssonZhaiUIST2004.pdf)): each word has an ideal way over the keys,
straight from one to the next, and the word is meant whose way is most like that of the finger. The code is our own.

1. Only words whose first and last key are within 1.9 key widths of where the finger started and ended.
2. Only those whose way is 0.55 to 1.9 times as long.
3. Twelve points of both ways are compared, and with the cost of the word that gives the 120 likeliest. The most used
   words come first, so many others are left out without looking at them.
4. For those, 32 points at equal distances give nine numbers: how far apart the ways are when one may be ahead of the
   other (time warping), how different their shapes are wherever they are, their directions, the first and the last
   point, the lengths, the cost of the word, and how far from any letter the finger turned or slowed down.
5. Their weighted sum decides. The weights make the right words likeliest on 10 500 swipes of people: `words/fit.py`.

6. What is short for something, like MDT or NY, costs 3 more. On the swipes below that changes nothing; it keeps them
   out of the offers.

The ideal ways aren't stored but made from the keys as they are on the screen. So a list works with any layout, size and
side of the screen, and double letters are nothing special.

### How well

English is measured on swipes of people from [swipe.futo.org](https://huggingface.co/datasets/futo-org/swipe.futo.org)
(MIT): sentences from Wikipedia, on their own phones. The weights come from the first part, and no session in it is in
the others. The last part was only looked at when the reading was finished.

| | swipes | first | among the first three |
|---|---|---|---|
| Used to choose between ways of doing it: words in the list | 7318 | 88.7 % | 95.6 % |
| all words | | 85.6 % | 92.2 % |
| Kept for the end: words in the list | 8383 | 87.7 % | 95.4 % |
| all words | | 84.6 % | 92.0 % |

For Russian we had no such swipes, so these are made up by `words/invent.py`, for words in the list. The same
carelessness in English shows how much that says:

| Made up swipes: first, among three | Russian | English |
|---|---|---|
| careful | 97.8 %, 99.8 % | 96.6 %, 99.7 % |
| usual | 94.2 %, 99.1 % | 91.6 %, 98.7 % |
| careless | 84.6 %, 94.7 % | 82.6 %, 94.6 % |

Dutch, made up as the usual ones, for words in the list: 90.3 %, 98.2 % on the keys of `nl` and 90.6 %, 98.3 % on those
of `nl-be`.

In English, people are between the last two. Russian and Dutch thumbs weren't measured. To do that, on the phone:

    pkeys practice ru 100 ru.tsv

asks for a hundred words and writes down how the finger went. Then, where the source is:

    cargo run --release -p pkeys-words --example score words/ru.words ru.tsv

### What was tried and left out

- **The word before.** With pairs of words from two million sentences of Tatoeba, the first word was right 1 % more
  often, and the first three 0.2 to 0.3 %. It would need another table for each language.
- **Rare names further down**: no better, and in some cases 0.1 to 0.2 % worse.
- **How near the finger came to each letter**, and the plain distance between the ways: next to the others they got
  weights near nothing.
- **32 points in the first comparison**: 1.7 times slower than 12, and no better.

## Writing

Apps get keys, as from a real keyboard, so words work in terminals and in XWayland too. A word is replaced by as many
Backs as it takes, but only as far as the two differ.

pkeys is also an input method (`zwp_input_method_v2`). For words it only listens: it learns what the field is for and what
stands around the cursor. If the app doesn't say, it goes by what it sent itself, and after a touch in the app it offers
nothing until the next word begins. Where another input method runs, it does the same.

After a word that was swiped or chosen, a space is owed. It is written when a word follows, and not when a comma does.

| Field | Offers | Swipes | Learns | Capitals |
|---|---|---|---|---|
| Text, names | yes | yes | yes | yes, unless it asks for small letters |
| Terminal | no | yes | no | no |
| Web and mail addresses | yes | yes, without spaces | no | no |
| Passwords, numbers, dates, or marked as secret | no | no | no | no |
| The app doesn't say | yes | yes | no | no |

A sentence starts where nothing is before the cursor, on a new line, and after `.`, `!` or `?` with a space. Not after a
single letter with a dot (`т. д.`, `e.g.`) or three dots. Shift then comes on by itself, once; it doesn't count for the
arrows, Tab, or with Ctrl.

## The person's own words

They count for up to three tenths of what is likely, less the longer ago they were used: half after 60 days. A word that
no list has is only kept in memory until it was written a second time, so what was written once is never on disk. Words
with digits are never learned. The file is written when the keyboard goes away, not while typing.

## Known limits

- It doesn't correct what was typed wrong; it only completes.
- Some names that the spelling dictionaries lack are offered in small letters.
- Many fields for names of users and for searching say that they are for plain text, and get a capital.
- Where the app never tells what is in its field, a field that has just got the focus is taken for empty.
- Terminals in XWayland don't say that they are, so words take the place of Tab there while one is typed.

## Making the lists

`words/make.sh` makes them again, with [uv](https://docs.astral.sh/uv/). All sources are at fixed versions. Where they
come from and their licences are in [words/NOTICE.md](../words/NOTICE.md).
