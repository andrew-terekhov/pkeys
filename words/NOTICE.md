# The word lists

`en.words`, `ru.words` and `nl.words` are data, not part of the program. They are licensed under
[Creative Commons Attribution-ShareAlike 4.0](https://creativecommons.org/licenses/by-sa/4.0/), because what they are
made of is. The program that reads them stays under AGPL-3.0-or-later.

They were made by `make.py`, which has the exact version of each source. What was changed: words were left out that no
spelling dictionary knows and that are rare, or rude; capitals were restored; Russian words written with е for ё were
counted as those with ё; words with a hyphen were added; and all was put into one binary file for each language.

| What | From | Licence |
|---|---|---|
| Words and how often they are used | [wordfreq](https://github.com/rspeer/wordfreq) 3.1.1, © 2022 Robyn Speer | data CC BY-SA 4.0 |
| Words with a hyphen, and how often | [FrequencyWords](https://github.com/hermitdave/FrequencyWords) by Hermit Dave, from [OpenSubtitles](http://www.opensubtitles.org/) 2018 | CC BY-SA 4.0 |
| Which English words exist, their capitals | en_US of [LibreOffice](https://github.com/LibreOffice/dictionaries), from [SCOWL](http://wordlist.aspell.net) | see below |
| Which Russian words exist, their capitals | ru_RU of LibreOffice, by Alexander I. Lebedev | see below |
| Which Dutch words exist, their capitals | nl_NL of LibreOffice, by [OpenTaal](https://opentaal.org) | see below |
| Which words have ё, which are names | [OpenCorpora](http://opencorpora.org), in pymorphy3-dicts-ru | CC BY-SA 3.0 |

wordfreq contains data from [Google Books Ngrams](http://books.google.com/ngrams), the
[Leeds Internet Corpus](http://corpus.leeds.ac.uk/list.html), [Wikipedia](http://www.wikipedia.org),
[ParaCrawl](https://paracrawl.eu), [OPUS OpenSubtitles 2018](http://opus.nlpl.eu/OpenSubtitles.php), and the
[SUBTLEX](http://crr.ugent.be/programs-data/subtitle-frequencies) word lists by Marc Brysbaert et al., which are freely
available data.

## SCOWL

The collective work is Copyright 2000-2018 by Kevin Atkinson.

> Permission to use, copy, modify, distribute and sell these word lists, the associated scripts, the output created from
> the scripts, and its documentation for any purpose is hereby granted without fee, provided that the above copyright
> notice appears in all copies and that both that copyright notice and this permission notice appear in supporting
> documentation. Kevin Atkinson makes no representations about the suitability of this array for any purpose. It is
> provided "as is" without express or implied warranty.

Its affix file is based on that of Ispell, by Geoff Kuenning. Only the resulting forms were used, to choose words.

## The Russian dictionary

> Copyright (c) 1997-2008, Alexander I. Lebedev. All rights reserved.
>
> Redistribution and use in source and binary forms, with or without modification, are permitted provided that the
> following conditions are met:
>
> - Redistributions of source code must retain the above copyright notice, this list of conditions and the following
>   disclaimer.
> - Redistributions in binary form must reproduce the above copyright notice, this list of conditions and the following
>   disclaimer in the documentation and/or other materials provided with the distribution.
> - Modified versions must be clearly marked as such.
> - The name of Alexander I. Lebedev may not be used to endorse or promote products derived from this software without
>   specific prior written permission.
>
> THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES,
> INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
> DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
> SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
> SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY,
> WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF
> THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

## The Dutch dictionary

By OpenTaal, under the Revised BSD License or CC BY 3.0, as one chooses; here it is the first. Only the forms it gives
were used, to choose words.

> © 2020 OpenTaal (Simon Brouwer, Sander van Geloven)
> © 2006 - 2011 OpenTaal (Ruud Baars, Simon Brouwer)
> © 2001 - 2005 Simon Brouwer and others
> © 1996 Nederlandstalige TeX Gebruikersgroep
>
> Copyright (c) 2020, OpenTaal. All rights reserved.
>
> Redistribution and use in source and binary forms, with or without modification, are permitted provided that the
> following conditions are met:
>
> - Redistributions of source code must retain the above copyright notice, this list of conditions and the following
>   disclaimer.
> - Redistributions in binary form must reproduce the above copyright notice, this list of conditions and the following
>   disclaimer in the documentation and/or other materials provided with the distribution.
> - Neither the name of the copyright holder nor the names of its contributors may be used to endorse or promote
>   products derived from this software without specific prior written permission.
>
> THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES,
> INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
> DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
> SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
> SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY,
> WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF
> THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
