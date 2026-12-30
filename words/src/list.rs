// SPDX-License-Identifier: AGPL-3.0-or-later
//! The words of a language and how often each is used, in a file that is mapped and never copied: the kernel reads
//! what is touched, and can drop it again. `make.py` writes it; docs/WORDS.md describes it.

use std::fs::File;
use std::io::{Error, ErrorKind, Result};
use std::ops::Range;
use std::os::fd::AsRawFd;
use std::path::Path;

struct Map(*const u8, usize);

// SAFETY: it is only ever read.
unsafe impl Send for Map {}

impl Drop for Map {
    fn drop(&mut self) {
        // SAFETY: exactly what mmap gave.
        unsafe { libc::munmap(self.0 as *mut _, self.1) };
    }
}

pub struct List {
    map: Map,
    letters: Vec<char>,
    count: usize,
    starts: Range<usize>,
    /// For each first and last letter, where its words begin in `by_ends`.
    ends: Range<usize>,
    by_ends: Range<usize>,
    /// The words that look different from their keys, and where the text of each begins.
    odd: Range<usize>,
    odd_starts: Range<usize>,
    costs: Range<usize>,
    keys: Range<usize>,
    text: Range<usize>,
}

/// Natural logarithm of how rare a word is, in the file.
const STEPS: f32 = 2048.0;

impl List {
    pub fn open(path: &Path) -> Result<List> {
        let bad = || Error::new(ErrorKind::InvalidData, "not a word list");
        let file = File::open(path)?;
        let len = file.metadata()?.len() as usize;
        if len < 28 {
            return Err(bad());
        }
        // SAFETY: a new mapping, only for reading. Files of a package are replaced, not written to.
        let at =
            unsafe { libc::mmap(std::ptr::null_mut(), len, libc::PROT_READ, libc::MAP_PRIVATE, file.as_raw_fd(), 0) };
        if at == libc::MAP_FAILED {
            return Err(Error::last_os_error());
        }
        let map = Map(at.cast(), len);
        // SAFETY: as long as the mapping, which starts at a page.
        let all = unsafe { std::slice::from_raw_parts(map.0, len) };
        let head = |i: usize| u32::from_le_bytes(all[8 + 4 * i..12 + 4 * i].try_into().unwrap_or_default()) as usize;
        let [count, letters, odd, keys, text] = [0, 1, 2, 3, 4].map(head);
        if &all[..8] != b"pkwords1" || letters > 64 || [count, odd, keys, text].iter().any(|n| *n > len) {
            return Err(bad());
        }
        let mut at = 28;
        let mut part = |bytes: usize| {
            let r = at..at + bytes;
            at = r.end.next_multiple_of(4);
            r
        };
        let alphabet = part(4 * letters);
        let mut list = List {
            letters: vec![],
            count,
            starts: part(4 * (count + 1)),
            ends: part(4 * (letters * letters + 1)),
            by_ends: part(4 * count),
            odd: part(4 * odd),
            odd_starts: part(4 * (odd + 1)),
            costs: part(2 * count),
            keys: part(keys),
            text: part(text),
            map,
        };
        if at != len {
            return Err(bad());
        }
        list.letters = list.numbers(&alphabet).iter().filter_map(|c| char::from_u32(*c)).collect();
        if list.letters.len() != letters {
            return Err(bad());
        }
        Ok(list)
    }

    fn bytes(&self, r: &Range<usize>) -> &[u8] {
        // SAFETY: as long as the mapping, which lives as long as this.
        let all = unsafe { std::slice::from_raw_parts(self.map.0, self.map.1) };
        &all[r.clone()]
    }

    fn numbers(&self, r: &Range<usize>) -> &[u32] {
        let b = self.bytes(r);
        // SAFETY: every part starts at a multiple of four, as `open` has laid them out, and any bits are a number.
        unsafe { std::slice::from_raw_parts(b.as_ptr().cast(), b.len() / 4) }
    }

    fn costs(&self) -> &[u16] {
        let b = self.bytes(&self.costs);
        // SAFETY: the same.
        unsafe { std::slice::from_raw_parts(b.as_ptr().cast(), b.len() / 2) }
    }

    pub fn letters(&self) -> &[char] {
        &self.letters
    }

    pub fn len(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// The keys that write a word, as numbers of `letters`.
    pub fn key(&self, i: usize) -> &[u8] {
        let s = self.numbers(&self.starts);
        self.bytes(&self.keys).get(s[i] as usize..s[i + 1] as usize).unwrap_or_default()
    }

    /// How rare it is: the natural logarithm of one in so many words.
    pub fn cost(&self, i: usize) -> f32 {
        self.costs()[i] as f32 / STEPS
    }

    /// How it is written.
    pub fn word(&self, i: usize) -> String {
        if let Ok(n) = self.numbers(&self.odd).binary_search(&(i as u32)) {
            let s = self.numbers(&self.odd_starts);
            let text = self.bytes(&self.text).get(s[n] as usize..s[n + 1] as usize).unwrap_or_default();
            return String::from_utf8_lossy(text).into_owned();
        }
        self.key(i).iter().filter_map(|k| self.letters.get(*k as usize)).collect()
    }

    /// Whether it is short for something, or a tiny name: MDT, NY, Mr. People rarely swipe those.
    pub fn short(&self, i: usize) -> bool {
        let long = self.key(i).len();
        // Most words are written like their keys, and need no other look.
        if long < 2 || self.numbers(&self.odd).binary_search(&(i as u32)).is_err() {
            return false;
        }
        let word = self.word(i);
        let large = word.chars().filter(|c| c.is_uppercase()).count();
        !word.contains('\'') && (large > 1 && !word.contains('-') || large == 1 && long < 3)
    }

    /// The words that start with these keys. They are next to each other.
    pub fn starting(&self, key: &[u8]) -> Range<usize> {
        let first = |past: &dyn Fn(&[u8]) -> bool| {
            let (mut low, mut high) = (0, self.count);
            while low < high {
                let mid = (low + high) / 2;
                if past(self.key(mid)) { high = mid } else { low = mid + 1 }
            }
            low
        };
        first(&|k| k >= key)..first(&|k| k > key && !k.starts_with(key))
    }

    /// The most used words of a range, the most used first.
    pub fn best(&self, among: Range<usize>, most: usize) -> Vec<(usize, f32)> {
        let mut out: Vec<(usize, u16)> = Vec::with_capacity(most + 1);
        for (i, &c) in among.clone().zip(&self.costs()[among]) {
            if out.len() == most && c >= out[most - 1].1 {
                continue;
            }
            out.insert(out.partition_point(|o| o.1 <= c), (i, c));
            out.truncate(most);
        }
        out.into_iter().map(|(i, c)| (i, c as f32 / STEPS)).collect()
    }

    /// The words from one letter to another, the most used first.
    pub fn between(&self, first: usize, last: usize) -> &[u32] {
        let e = self.numbers(&self.ends);
        let n = first * self.letters.len() + last;
        self.numbers(&self.by_ends).get(e[n] as usize..e[n + 1] as usize).unwrap_or_default()
    }

    /// The entry that is written just like this.
    pub fn find(&self, word: &str) -> Option<usize> {
        let key = crate::fold(word, &self.letters)?;
        self.starting(&key).take_while(|i| self.key(*i) == key).find(|i| self.word(*i) == word)
    }

    /// Asks the kernel to read it now, so that the first word needn't wait for the disk.
    pub fn soon(&self) {
        // SAFETY: only advice about our own mapping.
        unsafe { libc::madvise(self.map.0 as *mut _, self.map.1, libc::MADV_WILLNEED) };
    }
}
