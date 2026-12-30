// SPDX-License-Identifier: AGPL-3.0-or-later
//! The words that the person writes. Whoever calls this has made sure that the text is no secret; here is only made
//! sure that a word that no list has isn't kept on disk before it was written twice.

use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

/// How much of what someone writes is taken to be from here, and not from the list.
const SHARE: f32 = 0.3;
/// As if so many other words had been written already: the first few say little.
const OTHERS: f32 = 5000.0;
/// After so many days a use counts half.
const HALF: f32 = 60.0;
const MOST: usize = 3000;

struct Entry {
    word: String,
    key: Vec<u8>,
    /// Uses, older ones counting less.
    uses: f32,
    /// The day of the last one.
    day: u32,
    /// What it costs by the list, if that has it too.
    listed: Option<f32>,
}

impl Entry {
    fn now(&self, day: u32) -> f32 {
        self.uses * 0.5f32.powf(day.saturating_sub(self.day) as f32 / HALF)
    }
    /// Good enough to be offered, and to be kept.
    fn counts(&self) -> bool {
        self.listed.is_some() || self.uses > 1.5
    }
}

/// Days since 1970.
pub fn today() -> u32 {
    std::time::UNIX_EPOCH.elapsed().map_or(0, |t| (t.as_secs() / 86400) as u32)
}

#[derive(Default)]
pub struct Own {
    file: Option<PathBuf>,
    all: Vec<Entry>,
    /// Sum of all uses, as of when it was read or cleaned.
    sum: f32,
    changed: bool,
}

impl Own {
    /// `key` says how a word is written with the keys, and what it costs by the list.
    pub fn open(file: PathBuf, key: impl Fn(&str) -> Option<(Vec<u8>, Option<f32>)>) -> Own {
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        let entry = |l: &str| {
            let mut parts = l.split('\t');
            let word = parts.next()?.to_string();
            let (uses, day) = (parts.next()?.parse::<f32>().ok()?, parts.next()?.parse().ok()?);
            let (key, listed) = key(&word)?;
            uses.is_finite().then_some(Entry { word, key, uses, day, listed })
        };
        let all: Vec<Entry> = text.lines().filter_map(entry).collect();
        let day = today();
        let sum = all.iter().map(|e| e.now(day)).sum();
        Own { file: Some(file), all, sum, changed: false }
    }

    /// It was written once more.
    pub fn learn(&mut self, word: &str, key: Vec<u8>, listed: Option<f32>, day: u32) {
        if self.file.is_none() {
            return;
        }
        let small = word.to_lowercase();
        self.sum += 1.0;
        self.changed = true;
        if let Some(e) = self.all.iter_mut().find(|e| e.key == key && e.word.to_lowercase() == small) {
            (e.uses, e.day) = (e.now(day) + 1.0, day);
            // A capital may only have come from the start of a sentence.
            if word == small && e.listed.is_none() {
                e.word = small;
            }
            return;
        }
        self.all.push(Entry { word: word.into(), key, uses: 1.0, day, listed });
        if self.all.len() > MOST {
            self.all.sort_by(|a, b| b.now(day).total_cmp(&a.now(day)));
            self.all.truncate(MOST * 9 / 10);
            self.sum = self.all.iter().map(|e| e.now(day)).sum();
        }
    }

    /// The words that can be meant, with their keys and costs.
    pub fn words(&self, day: u32) -> impl Iterator<Item = (&str, &[u8], f32)> {
        let all = self.sum + OTHERS;
        self.all
            .iter()
            .filter(|e| e.counts())
            .map(move |e| (e.word.as_str(), &e.key[..], Own::cost(e.listed, e.now(day) / all)))
    }

    /// The cost of a word that has this one by its list, if any, and that share here.
    pub fn cost(listed: Option<f32>, share: f32) -> f32 {
        -(listed.map_or(0.0, |c| (1.0 - SHARE) * (-c).exp()) + SHARE * share).max(1e-30).ln()
    }

    /// Writes what is new, in one piece. Only the person can read it.
    pub fn save(&mut self) -> std::io::Result<()> {
        let (true, Some(file)) = (std::mem::take(&mut self.changed), &self.file) else { return Ok(()) };
        let line = |e: &Entry| format!("{}\t{:.2}\t{}\n", e.word, e.uses, e.day);
        let text: String = self.all.iter().filter(|e| e.counts()).map(line).collect();
        std::fs::create_dir_all(file.parent().unwrap_or(Path::new("/")))?;
        let new = file.with_extension("new");
        let _ = std::fs::remove_file(&new);
        std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&new)?.write_all(text.as_bytes())?;
        std::fs::rename(new, file)
    }

    /// Forgets one word, or all of them.
    pub fn forget(&mut self, word: Option<&str>) {
        let small = word.map(str::to_lowercase);
        self.all.retain(|e| small.as_ref().is_some_and(|w| e.word.to_lowercase() != *w));
        self.sum = self.all.iter().map(|e| e.uses).sum();
        self.changed = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_word_counts_from_the_second_time_on() {
        let file = std::env::temp_dir().join(format!("pkeys-own-{}", std::process::id()));
        let key = |w: &str| Some((w.to_lowercase().into_bytes(), (w == "known").then_some(9.0)));
        let mut o = Own::open(file.clone(), key);
        let all = |o: &Own| o.words(100).map(|w| w.0.to_string()).collect::<Vec<_>>();
        for w in ["Newish", "known", "once"] {
            o.learn(w, key(w).unwrap().0, key(w).unwrap().1, 100);
        }
        assert_eq!(all(&o), ["known"]);
        o.save().unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "known\t1.00\t100\n", "nothing written once is on disk");
        o.learn("newish", key("newish").unwrap().0, None, 101);
        assert_eq!(all(&o), ["newish", "known"], "the capital came from the start of a sentence");
        o.save().unwrap();
        let mut o = Own::open(file.clone(), key);
        assert_eq!(all(&o), ["newish", "known"]);
        let cost = |o: &Own, day| o.words(day).next().unwrap().2;
        assert!(cost(&o, 160) > cost(&o, 101) + 0.6, "it fades");
        o.forget(Some("Newish"));
        o.save().unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "known\t1.00\t100\n");
        std::fs::remove_file(file).unwrap();
    }

    #[test]
    fn writing_a_word_makes_it_cheaper() {
        let rare = 14.0;
        let used = Own::cost(Some(rare), 3.0 / 5003.0);
        assert!(used < rare - 3.0 && used > Own::cost(Some(4.0), 0.0));
        assert!((Own::cost(Some(5.0), 0.0) - 5.0).abs() < 0.5);
    }
}
