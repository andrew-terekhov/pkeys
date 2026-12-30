// SPDX-License-Identifier: AGPL-3.0-or-later
//! Which word is meant: from its first letters, or from the way of a finger over the keys. It knows nothing of the
//! screen, of Wayland or of the app that is typed into.

mod list;
mod own;
mod swipe;

pub use list::List;
use own::Own;
pub use swipe::{Features, Point, Swipe};

use std::path::{Path, PathBuf};

/// A word that is all there but for its accents or capitals is likelier meant than one that goes on, by this much.
const WHOLE: f32 = 3.0;

/// The words of one language: those of its list, and the person's own.
pub struct Words {
    list: List,
    own: Own,
    swipe: Swipe,
}

impl Words {
    /// `own` is the file with the person's words, if there is to be one.
    pub fn open(list: &Path, own: Option<PathBuf>) -> std::io::Result<Words> {
        let list = List::open(list)?;
        let own = own.map(|o| Own::open(o, |w| Some((fold(w, list.letters())?, list.find(w).map(|i| list.cost(i))))));
        Ok(Words { list, own: own.unwrap_or_default(), swipe: Swipe::default() })
    }

    pub fn list(&self) -> &List {
        &self.list
    }

    pub fn own(&mut self) -> &mut Own {
        &mut self.own
    }

    /// What a word that starts like this may become, the likeliest first. Not what is there already, but the same with
    /// its accents, capitals or apostrophe.
    pub fn complete(&self, typed: &str, most: usize) -> Vec<String> {
        let Some(key) = fold(typed, self.list.letters()).filter(|k| !k.is_empty()) else { return vec![] };
        let day = own::today();
        let small = typed.to_lowercase();
        let long = small.chars().count();
        // A hyphen that was typed stays.
        let marks = small.contains(['-', '\'']);
        let fits = |shown: &str| {
            let w = shown.to_lowercase();
            // One letter more is as quick to type as to choose.
            let more = w.chars().count() > long + 1;
            let other = w != small || typed == small && shown != w;
            (more || other && fold(&w, self.list.letters()).as_ref() == Some(&key))
                && (!marks || plain_start(&w, &small))
        };
        let mut all: Vec<(String, f32)> = (self.own.words(day))
            .filter(|w| w.1.starts_with(&key) && fits(w.0))
            .map(|w| (w.0.to_string(), w.2))
            .collect();
        let need = most + all.len();
        // ponytail: some of the best are left out below; so many more are always enough but for words with a hyphen.
        let best = self.list.best(self.list.starting(&key), if marks { 200 } else { need + 6 });
        let best = best.into_iter().map(|(i, c)| (i, if self.list.key(i) == key { c - WHOLE } else { c }));
        all.extend(best.map(|(i, c)| (self.list.word(i), Own::cost(Some(c), 0.0))).filter(|w| fits(&w.0)));
        rank(all, most)
    }

    /// The likeliest words for the way of a finger. `places` are the middles of the keys of `list().letters()`.
    pub fn read(&mut self, places: &[(f32, f32)], width: f32, points: &[Point], most: usize) -> Vec<String> {
        let day = own::today();
        let list = &self.list;
        let own: Vec<(&str, &[u8], f32)> = self.own.words(day).collect();
        let extra: Vec<(&[u8], f32)> = own.iter().map(|w| (w.1, w.2)).collect();
        // Those of its own may be there twice.
        let found = self.swipe.read(list, &extra, places, width, points, 2 * most, |_, _| {});
        let word = |i: usize| own.get(i.wrapping_sub(list.len())).map_or_else(|| list.word(i), |o| o.0.to_string());
        rank(found.into_iter().map(|(i, c)| (word(i), c)).collect(), most)
    }

    /// The person wrote this word, where it is no secret.
    pub fn learn(&mut self, word: &str) {
        let long = word.chars().count();
        if !(2..=24).contains(&long) || !word.starts_with(char::is_alphabetic) || !word.ends_with(char::is_alphabetic) {
            return;
        }
        let Some(key) = fold(word, self.list.letters()) else { return };
        // As the list has it: its capital may come from the start of a sentence.
        let small = word.to_lowercase();
        let mut same = self
            .list
            .starting(&key)
            .take_while(|i| self.list.key(*i) == key)
            .map(|i| (self.list.word(i), self.list.cost(i)));
        let (word, listed) =
            same.find(|w| w.0.to_lowercase() == small).map_or((word.into(), None), |w| (w.0, Some(w.1)));
        self.own.learn(&word, key, listed, own::today());
    }
}

/// Whether a word starts like that, whatever accents it has.
fn plain_start(word: &str, start: &str) -> bool {
    let mut w = word.chars();
    start.chars().all(|c| w.next().is_some_and(|w| w == c || plain(w) == c))
}

fn rank(mut all: Vec<(String, f32)>, most: usize) -> Vec<String> {
    all.sort_by(|a, b| a.1.total_cmp(&b.1));
    let mut out: Vec<String> = vec![];
    for (w, _) in all {
        if out.len() < most && !out.contains(&w) {
            out.push(w);
        }
    }
    out
}

/// The part of a word that is written with keys of their own, in small letters: none of its accents, hyphens and
/// apostrophes, unless `letters` has them.
pub fn fold(word: &str, letters: &[char]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(word.len());
    for c in word.chars().flat_map(char::to_lowercase) {
        if let Some(i) = letters.iter().position(|l| *l == c) {
            out.push(i as u8);
        } else if !matches!(c, '\'' | '’' | '-') {
            out.push(letters.iter().position(|l| *l == plain(c))? as u8);
        }
    }
    Some(out)
}

/// A letter without its accent.
fn plain(c: char) -> char {
    const ALL: [(char, &str); 10] = [
        ('е', "ё"),
        ('a', "àáâãäåā"),
        ('c', "çćč"),
        ('e', "èéêëēęė"),
        ('i', "ìíîïī"),
        ('n', "ñń"),
        ('o', "òóôõöō"),
        ('s', "śš"),
        ('u', "ùúûüū"),
        ('y', "ýÿ"),
    ];
    ALL.iter().find(|a| a.1.contains(c)).map_or(c, |a| a.0)
}

/// Whether a character belongs to a word, and doesn't end it.
pub fn in_word(c: char) -> bool {
    c.is_alphabetic() || matches!(c, '\'' | '’' | '-')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(language: &str) -> Words {
        let list = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("{language}.words"));
        Words::open(&list, Some(std::env::temp_dir().join("pkeys-no-such-file"))).unwrap()
    }

    #[test]
    fn completes_what_is_typed() {
        let ru = words("ru");
        for (typed, want) in
            [("прив", "привет"), ("еще", "ещё"), ("из-", "из-за"), ("моск", "Москва"), ("ПРИВ", "привет")]
        {
            let got = ru.complete(typed, 3);
            assert!(got.contains(&want.to_string()), "{typed}: {got:?}");
        }
        let en = words("en");
        for (typed, want) in
            [("dont", "don't"), ("i", "I"), ("lond", "London"), ("they'", "they'll"), ("keyb", "keyboard")]
        {
            let got = en.complete(typed, 3);
            assert!(got.contains(&want.to_string()), "{typed}: {got:?}");
        }
        assert!(en.complete("the", 3).iter().all(|w| w != "the"));
        assert!(en.complete("", 3).is_empty() && en.complete("при", 3).is_empty() && en.complete("qxzj", 3).is_empty());
    }

    #[test]
    fn what_is_short_for_something() {
        let en = words("en");
        let short = |w| en.list.short(en.list.find(w).unwrap());
        assert!(["MDT", "NY", "Mr"].into_iter().all(short));
        assert!(!["met", "I'm", "London", "it's", "I"].into_iter().any(short));
    }

    #[test]
    fn learns_a_word() {
        let mut en = words("en");
        assert!(en.complete("orchardl", 3).is_empty());
        en.learn("Orchardlinux");
        assert!(en.complete("orchardl", 3).is_empty(), "once is too little");
        en.learn("orchardlinux");
        assert_eq!(en.complete("orchardl", 3), ["orchardlinux"]);
        for w in ["a", "-ab", "pass1word", "x\u{301}"] {
            en.learn(w);
            en.learn(w);
        }
        assert!(en.own.words(own::today()).count() == 1);
    }

    #[test]
    fn a_list_that_is_none_is_refused() {
        let file = std::env::temp_dir().join(format!("pkeys-bad-{}", std::process::id()));
        for bad in [&b"pkwords1"[..], b"", b"pkwords1\x01\0\0\0\xff\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0", &[0; 100]] {
            std::fs::write(&file, bad).unwrap();
            assert!(List::open(&file).is_err());
        }
        std::fs::remove_file(file).unwrap();
    }
}
