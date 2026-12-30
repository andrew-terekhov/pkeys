// SPDX-License-Identifier: AGPL-3.0-or-later
//! `pkeys practice`: asks for words, one after the other, and has the running keyboard write down how the finger went.
//! The file is what examples/score.rs of pkeys-words reads. Nothing else ever writes down where fingers were.

use crate::config;
use pkeys_words::{List, Point};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;

/// One swipe, as a line: the word, the width of a key, the middles of the keys, and the way.
pub fn line(word: &str, letters: &[char], places: &[(f32, f32)], width: f32, way: &[Point]) -> String {
    let keys: Vec<String> = letters.iter().zip(places).map(|(c, p)| format!("{c},{:.1},{:.1}", p.0, p.1)).collect();
    let way: Vec<String> = way.iter().map(|p| format!("{:.1},{:.1},{:.3}", p.x, p.y, p.t)).collect();
    format!("{word}\t{width:.2}\t{}\t{}\n", keys.join(";"), way.join(";"))
}

pub fn write(file: &str, line: &str) -> std::io::Result<()> {
    std::fs::OpenOptions::new().append(true).open(file)?.write_all(line.as_bytes())
}

/// Often used words of a language, other ones each time.
fn words(language: &str, count: usize) -> Result<Vec<String>, String> {
    let path = config::list(language).ok_or(format!("there is no word list for {language:?}"))?;
    let list = List::open(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let two = |k: &[u8]| k.len() > 1 && k.iter().any(|c| *c != k[0]);
    let mut all: Vec<usize> = list.best(0..list.len(), 3000).into_iter().map(|w| w.0).collect();
    all.retain(|w| two(list.key(*w)));
    let mut n = std::time::UNIX_EPOCH.elapsed().map_or(1, |t| t.as_nanos() as u64) | 1;
    let mut any = || {
        // Xorshift: random enough for this.
        (n ^= n << 13, n ^= n >> 7, n ^= n << 17);
        n as usize
    };
    Ok((0..count.min(all.len())).map(|_| list.word(all.swap_remove(any() % all.len()))).collect())
}

pub fn run(args: &[String], tell: impl Fn(&str) -> bool) -> Result<(), String> {
    let [language, count, file] = args else {
        return Err("usage: pkeys practice LANGUAGE HOW-MANY FILE".into());
    };
    let words = words(language, count.parse().map_err(|_| "how many words?")?)?;
    let file = std::path::absolute(file).map_err(|e| e.to_string())?;
    let made = std::fs::OpenOptions::new().create(true).append(true).mode(0o600).open(&file);
    made.map_err(|e| format!("{}: {e}", file.display()))?;
    println!("Swipe each word on the keyboard, in the language {language}. Ctrl+C ends it.\n");
    let long = || std::fs::metadata(&file).map_or(0, |m| m.len());
    for (i, w) in words.iter().enumerate() {
        println!("\r{}/{}  {w}", i + 1, words.len());
        let before = long();
        if !tell(&format!("practice {w}\t{}", file.display())) {
            return Err("it isn't running".into());
        }
        while long() == before {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    }
    println!("\nWritten to {}", file.display());
    Ok(())
}
