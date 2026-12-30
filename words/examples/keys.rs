// SPDX-License-Identifier: AGPL-3.0-or-later
//! keys LIST TEXT: how many keys the three offers over the keyboard save on a text, and how long they take to find.
use pkeys_words::{Words, in_word};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut w = Words::open(a[1].as_ref(), None).unwrap();
    let learn = std::env::var_os("LEARN").is_some();
    if learn {
        w = Words::open(a[1].as_ref(), Some("/nonexistent/own".into())).unwrap();
    }
    let text = std::fs::read_to_string(&a[2]).unwrap();
    let (mut n, mut known, mut offered, mut typed, mut plain, mut one, mut three, mut at3) = (0, 0, 0, 0, 0, 0, 0, 0);
    let mut times = vec![];
    for word in text.split(|c| !in_word(c)).filter(|w| w.chars().count() > 1 && w.starts_with(char::is_alphabetic)) {
        let word = word.replace('’', "'");
        let small = word.to_lowercase();
        let long = small.chars().count();
        n += 1;
        plain += long + 1;
        known += (w.list().find(&word).or(w.list().find(&small)).is_some()) as usize;
        let mut done = None;
        for (i, (end, c)) in small.char_indices().enumerate() {
            let start = std::time::Instant::now();
            let got = w.complete(&small[..end + c.len_utf8()], 3);
            times.push(start.elapsed().as_secs_f64() * 1e3);
            let at = got.iter().position(|g| g.to_lowercase() == small);
            if i == 2 && long > 4 {
                at3 += 1;
                one += (at == Some(0)) as usize;
                three += at.is_some() as usize;
            }
            // With the offer comes the space.
            if at.is_some() && done.is_none() && i + 1 < long {
                done = Some(i + 2);
            }
        }
        offered += done.is_some() as usize;
        typed += done.unwrap_or(long + 1);
        if learn {
            w.learn(&word);
        }
    }
    times.sort_by(f64::total_cmp);
    let pc = |v: usize, of: usize| v as f64 * 100.0 / of as f64;
    let t = |p: f64| times[((times.len() - 1) as f64 * p) as usize];
    println!(
        "{n} words, {:.1} % in the list, {:.1} % offered before their end; keys saved {:.1} %; after three letters of five or more first {:.1} %, among three {:.1} %; ms p50 {:.3} p95 {:.3} p99 {:.3} worst {:.3}",
        pc(known, n),
        pc(offered, n),
        100.0 - pc(typed, plain),
        pc(one, at3),
        pc(three, at3),
        t(0.5),
        t(0.95),
        t(0.99),
        t(1.0)
    );
}
