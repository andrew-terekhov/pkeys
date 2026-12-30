// SPDX-License-Identifier: AGPL-3.0-or-later
//! score LIST SWIPES [FEATURES]: how many swipes are read right, and how long that takes. SWIPES has a line for each:
//! the word, the width of a key, the middles of the keys as `a,x,y;…` and the way as `x,y,t;…`, with tabs between.
use pkeys_words::{List, Point, Swipe};
use std::io::Write;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    // With DUMP=1 the ten best of each are printed with their costs.
    let dump = std::env::var_os("DUMP").is_some();
    let most = if dump { 10 } else { 3 };
    let list = List::open(a[1].as_ref()).unwrap();
    let mut out = a.get(3).map(|f| std::io::BufWriter::new(std::fs::File::create(f).unwrap()));
    let (mut s, mut n, mut top, mut three, mut unknown, mut seen) = (Swipe::default(), 0, 0, 0, 0, 0);
    let (mut times, mut wrong) = (vec![], vec![]);
    for l in std::fs::read_to_string(&a[2]).unwrap().lines() {
        let f: Vec<&str> = l.split('\t').collect();
        let three_of =
            |s: &str| -> Vec<Vec<String>> { s.split(';').map(|p| p.split(',').map(String::from).collect()).collect() };
        let num = |s: &String| s.parse::<f32>().unwrap();
        let mut keys = vec![(-9e3, -9e3); list.letters().len()];
        for k in three_of(f[2]) {
            if let Some(i) = list.letters().iter().position(|c| k[0].starts_with(*c)) {
                keys[i] = (num(&k[1]), num(&k[2]));
            }
        }
        let points: Vec<Point> =
            three_of(f[3]).iter().map(|p| Point { x: num(&p[0]), y: num(&p[1]), t: num(&p[2]) }).collect();
        n += 1;
        let Some(want) = pkeys_words::fold(f[0], list.letters()) else { continue };
        let known = {
            let r = list.starting(&want);
            !r.is_empty() && list.key(r.start) == want
        };
        unknown += !known as usize;
        if let Some(o) = &mut out {
            writeln!(o, "#").unwrap();
        }
        let before = seen;
        let start = std::time::Instant::now();
        let got = s.read(&list, &[], &keys, num(&f[1].to_string()), &points, most, |i, f| {
            let right = list.key(i) == want;
            seen += right as usize;
            if let Some(o) = &mut out {
                let f: Vec<String> = f.iter().map(|v| format!("{v:.4}")).collect();
                writeln!(o, "{} {}", right as u8, f.join(" ")).unwrap();
            }
        });
        times.push(start.elapsed().as_secs_f64() * 1e3);
        seen = seen.min(before + 1);
        let at = got.iter().position(|g| list.key(g.0) == want);
        if dump {
            println!(
                "= {}\t{}",
                f[0],
                got.iter().map(|g| format!("{}\t{:.3}", list.word(g.0), g.1)).collect::<Vec<_>>().join("\t")
            );
        }
        let at = at.filter(|a| *a < 3);
        top += (at == Some(0)) as usize;
        three += at.is_some() as usize;
        if at != Some(0) && known {
            wrong.push(format!("{}:{}", f[0], got.iter().map(|g| list.word(g.0)).collect::<Vec<_>>().join("/")));
        }
    }
    times.sort_by(f64::total_cmp);
    let pc = |v: usize, of: usize| v as f64 * 100.0 / of as f64;
    let t = |p: f64| times[((times.len() - 1) as f64 * p) as usize];
    println!(
        "{n} swipes: first {:.1} %, among three {:.1} %; of words in the list {:.1} %, {:.1} %, looked at {:.1} %; not in it {:.1} %; ms p50 {:.2} p95 {:.2} p99 {:.2} worst {:.2}",
        pc(top, n),
        pc(three, n),
        pc(top, n - unknown),
        pc(three, n - unknown),
        pc(seen, n - unknown),
        pc(unknown, n),
        t(0.5),
        t(0.95),
        t(0.99),
        t(1.0)
    );
    if std::env::var_os("WRONG").is_some() {
        println!("{}", wrong.iter().step_by((wrong.len() / 60).max(1)).cloned().collect::<Vec<_>>().join("  "));
    }
}
