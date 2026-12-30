// SPDX-License-Identifier: AGPL-3.0-or-later
//! From the way of a finger to words.
//!
//! The idea is that of SHARK² (Kristensson and Zhai, UIST 2004): each word has an ideal way, straight from key to key,
//! and the word is meant whose way is most like that of the finger. Here the ideal ways aren't stored. First words are
//! left out by where they start and end and by how long their way is, then by a coarse comparison, and only what is
//! left is looked at closely.

use crate::List;

/// Where the finger was, and when, in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
    pub t: f32,
}

/// Points at equal distances along a way.
pub const N: usize = 32;
type Way<const M: usize = N> = ([f32; M], [f32; M]);
/// The same for the coarse comparison.
const FEW: usize = 12;

/// How a word fits. All are costs, or become some: less is better. Lengths are in widths of a key.
pub const FEATURES: usize = 9;
pub type Features = [f32; FEATURES];

/// What a word costs more that is short for something. The weights measure how the finger went, and not this.
const SHORT: f32 = 3.0;
/// How much each counts, against one of `cost` of the word. Fitted by bench/fit.py on 11 000 swipes of people.
const WEIGHTS: Features = [2.350, 7.816, 3.195, 3.232, 1.836, 0.363, 0.956, 0.286, 0.314];

/// So far from the key a way may start and end, and still be of that word.
const REACH: f32 = 1.9;
/// How many get past the coarse comparison.
const CLOSE: usize = 120;
/// What the distance and the cost of a word count in that comparison: about as much as in the end.
const COARSE: (f32, f32) = (8.0, 1.0);
/// How far the finger may be ahead or behind, in points.
const SLACK: usize = 5;

#[derive(Default)]
pub struct Swipe {
    /// Used again for each word.
    path: Vec<(f32, f32)>,
    coarse: Vec<(f32, u32)>,
}

fn resample<const M: usize>(p: &[(f32, f32)], out: &mut Way<M>) -> f32 {
    let step = |a: &(f32, f32), b: &(f32, f32)| (b.0 - a.0).hypot(b.1 - a.1);
    let all: f32 = p.windows(2).map(|w| step(&w[0], &w[1])).sum();
    let (mut i, mut done) = (0, 0.0);
    for n in 0..M {
        let want = all * n as f32 / (M - 1) as f32;
        while i + 2 < p.len() && done + step(&p[i], &p[i + 1]) < want {
            done += step(&p[i], &p[i + 1]);
            i += 1;
        }
        let (a, b) = (p[i], p[(i + 1).min(p.len() - 1)]);
        let part = ((want - done) / step(&a, &b).max(1e-6)).clamp(0.0, 1.0);
        out.0[n] = a.0 + (b.0 - a.0) * part;
        out.1[n] = a.1 + (b.1 - a.1) * part;
    }
    all
}

/// How much slower than usual the finger was around each point.
fn slowness(finger: &[(f32, f32)], points: &[Point], long: f32) -> [f32; N] {
    let mut time = [0.0; N + 1];
    let mut done = 0.0;
    for (f, p) in finger.windows(2).zip(points.windows(2)) {
        let step = (f[1].0 - f[0].0).hypot(f[1].1 - f[0].1);
        // The time of a step belongs to where most of it was.
        let at = ((done + step / 2.0) / long.max(1e-6) * (N - 1) as f32).round() as usize;
        time[at.min(N - 1)] += p[1].t - p[0].t;
        done += step;
    }
    let mean = (time.iter().sum::<f32>() / N as f32).max(1e-6);
    let mut out = [0.0; N];
    for i in 1..N - 1 {
        out[i] = ((time[i - 1] + time[i] + time[i + 1]) / 3.0 / mean - 1.0).clamp(0.0, 3.0);
    }
    out
}

impl Swipe {
    /// The likeliest words for this way over the keys, the best first, with their costs. `keys` are the middles of the
    /// keys of `list.letters()`, and `width` is how wide one is. `own` are more words, by their keys and costs; their
    /// numbers come after those of the list.
    pub fn read(
        &mut self,
        list: &List,
        own: &[(&[u8], f32)],
        keys: &[(f32, f32)],
        width: f32,
        points: &[Point],
        most: usize,
        mut see: impl FnMut(usize, &Features),
    ) -> Vec<(usize, f32)> {
        let mut keys: Vec<(f32, f32)> = keys.iter().map(|k| (k.0 / width, k.1 / width)).collect();
        // Whatever a file says, there is a key for it.
        keys.resize(64, (-1e6, -1e6));
        let finger: Vec<(f32, f32)> = points.iter().map(|p| (p.x / width, p.y / width)).collect();
        let (Some(&start), Some(&end), true) = (finger.first(), finger.last(), finger.len() > 1) else { return vec![] };
        let mut way: Way = ([0.0; N], [0.0; N]);
        let long = resample(&finger, &mut way);
        let slow = slowness(&finger, points, long);
        let near = |at: (f32, f32)| {
            let far = |k: &(f32, f32)| (k.0 - at.0).hypot(k.1 - at.1);
            keys.iter().map(far).enumerate().filter(|k| k.1 < REACH).collect::<Vec<(usize, f32)>>()
        };
        let mut coarse = std::mem::take(&mut self.coarse);
        coarse.clear();
        let mut ideal: Way = ([0.0; N], [0.0; N]);
        let mut few: Way<FEW> = Default::default();
        resample(&finger, &mut few);
        // From each key to each other. A list has no more than 64 letters.
        let mut far = [[0f32; 64]; 64];
        for (i, a) in keys.iter().enumerate() {
            for (j, b) in keys.iter().enumerate() {
                far[i][j] = (a.0 - b.0).hypot(a.1 - b.1);
            }
        }
        let of = |w: usize| match own.get(w.wrapping_sub(list.len())) {
            Some(o) => *o,
            None => (list.key(w), list.cost(w)),
        };
        // False when no word that is used less can be among the closest any more. `least` is what start and end cost.
        let mut worst = f32::MAX;
        let mut look = |w: usize, least: f32| {
            let (key, cost) = of(w);
            let cost = cost * COARSE.1;
            if least + cost > worst {
                return false;
            }
            // How long its way is comes from a table, and leaves out most.
            let l: f32 = key.windows(2).map(|k| far[k[0] as usize & 63][k[1] as usize & 63]).sum();
            let ratio = (long + 0.5) / (l + 0.5);
            if l == 0.0 || !(0.55..1.9).contains(&ratio) {
                return true;
            }
            // The points of its way, one after the other, until they are too far from those of the finger.
            let enough = (worst - cost) * FEW as f32 / COARSE.0;
            let (mut sum, mut i, mut done) = (0.0, 0, 0.0);
            for n in 0..FEW {
                let want = l * n as f32 / (FEW - 1) as f32;
                let mut step = far[key[i] as usize & 63][key[i + 1] as usize & 63];
                while i + 2 < key.len() && done + step < want {
                    done += step;
                    i += 1;
                    step = far[key[i] as usize & 63][key[i + 1] as usize & 63];
                }
                let (a, b) = (keys[key[i] as usize & 63], keys[key[i + 1] as usize & 63]);
                let part = ((want - done) / step.max(1e-6)).clamp(0.0, 1.0);
                let (dx, dy) = (a.0 + (b.0 - a.0) * part - few.0[n], a.1 + (b.1 - a.1) * part - few.1[n]);
                sum += dx * dx + dy * dy;
                if sum > enough {
                    return true;
                }
            }
            coarse.push((sum / FEW as f32 * COARSE.0 + cost, w as u32));
            if coarse.len() >= 2 * CLOSE {
                coarse.select_nth_unstable_by(CLOSE, |a, b| a.0.total_cmp(&b.0));
                coarse.truncate(CLOSE);
                worst = coarse.iter().map(|c| c.0).fold(0.0, f32::max);
            }
            true
        };
        let (starts, ends) = (near(start), near(end));
        for (i, (key, _)) in own.iter().enumerate() {
            let at = |k: Option<&u8>, near: &[(usize, f32)]| k.is_some_and(|k| near.iter().any(|n| n.0 == *k as usize));
            if at(key.first(), &starts) && at(key.last(), &ends) {
                look(list.len() + i, 0.0);
            }
        }
        // The nearest first: they leave less to look at in the others.
        let mut pairs: Vec<(f32, usize, usize)> = vec![];
        for a in &starts {
            pairs.extend(ends.iter().map(|b| ((a.1 * a.1 + b.1 * b.1) / FEW as f32 * COARSE.0, a.0, b.0)));
        }
        pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (least, a, b) in pairs {
            // They are sorted by cost, so the first that costs too much ends it.
            let _ = list.between(a, b).iter().all(|w| look(*w as usize, least));
        }
        if coarse.len() > CLOSE {
            coarse.select_nth_unstable_by(CLOSE, |a, b| a.0.total_cmp(&b.0));
            coarse.truncate(CLOSE);
        }
        let mut out: Vec<(usize, f32)> = Vec::with_capacity(coarse.len());
        for &(_, w) in &coarse {
            let i = w as usize;
            let (key, cost) = of(i);
            self.path(key, &keys);
            let l = resample(&self.path, &mut ideal);
            let f = self.features(&way, long, &ideal, l, &slow, cost);
            see(i, &f);
            let short = if i < list.len() && list.short(i) { SHORT } else { 0.0 };
            out.push((i, f.iter().zip(&WEIGHTS).map(|(f, w)| f * w).sum::<f32>() + short));
        }
        self.coarse = coarse;
        out.sort_by(|a, b| a.1.total_cmp(&b.1));
        out.truncate(most);
        out
    }

    /// Puts the ideal way of a word into `path`, and says how long it is. None for a word that is one key only.
    fn path(&mut self, key: &[u8], keys: &[(f32, f32)]) -> Option<f32> {
        self.path.clear();
        let (mut long, mut last) = (0.0, 255);
        for &k in key {
            if k == last {
                continue;
            }
            let k2 = *keys.get(k as usize)?;
            if let Some(p) = self.path.last() {
                long += (k2.0 - p.0).hypot(k2.1 - p.1);
            }
            self.path.push(k2);
            last = k;
        }
        (self.path.len() > 1).then_some(long)
    }

    fn features(&self, way: &Way, long: f32, ideal: &Way, l: f32, slow: &[f32; N], cost: f32) -> Features {
        let n = N as f32;
        let d = |i: usize, j: usize| {
            let (x, y) = (way.0[i] - ideal.0[j], way.1[i] - ideal.1[j]);
            x * x + y * y
        };
        let there: f32 = (0..N).map(|i| d(i, i)).sum::<f32>() / n;
        // Without where it is: the same after moving one onto the other.
        let mean = |a: &[f32; N]| a.iter().sum::<f32>() / n;
        let (mx, my) = (mean(&way.0) - mean(&ideal.0), mean(&way.1) - mean(&ideal.1));
        let shape = (there - mx * mx - my * my).max(0.0);
        // Time warping: the finger may be ahead of the ideal or behind it for a while.
        let mut row = [f32::MAX; N + 1];
        row[0] = 0.0;
        for i in 0..N {
            let mut left = f32::MAX;
            let mut corner = row[i.saturating_sub(SLACK)];
            if i > SLACK {
                row[i - SLACK] = f32::MAX;
            }
            for j in i.saturating_sub(SLACK)..(i + SLACK + 1).min(N) {
                let up = row[j + 1];
                let best = corner.min(up + 0.02).min(left + 0.02);
                corner = up;
                left = best + d(i, j);
                row[j + 1] = left;
            }
            row[0] = f32::MAX;
        }
        let warped = row[N] / n;
        // Which way it goes, wherever that is.
        let mut turn = 0.0;
        for i in 0..N - 1 {
            let (ax, ay) = (way.0[i + 1] - way.0[i], way.1[i + 1] - way.1[i]);
            let (bx, by) = (ideal.0[i + 1] - ideal.0[i], ideal.1[i + 1] - ideal.1[i]);
            turn += 1.0 - (ax * bx + ay * by) / ((ax * ax + ay * ay) * (bx * bx + by * by)).sqrt().max(1e-6);
        }
        // Where the finger turned there should be a letter.
        let mut corners = 0.0;
        for i in 2..N - 2 {
            let (ax, ay) = (way.0[i] - way.0[i - 2], way.1[i] - way.1[i - 2]);
            let (bx, by) = (way.0[i + 2] - way.0[i], way.1[i + 2] - way.1[i]);
            let cos = (ax * bx + ay * by) / ((ax * ax + ay * ay) * (bx * bx + by * by)).sqrt().max(1e-6);
            if cos < 0.7 {
                let far = |k: &(f32, f32)| (way.0[i] - k.0).powi(2) + (way.1[i] - k.1).powi(2);
                corners += (0.7 - cos) * self.path.iter().map(far).fold(f32::MAX, f32::min).min(4.0);
            }
        }
        // So should there be where it was slow.
        let mut pauses = 0.0;
        for i in 1..N - 1 {
            if slow[i] > 0.0 {
                let far = |k: &(f32, f32)| (way.0[i] - k.0).powi(2) + (way.1[i] - k.1).powi(2);
                pauses += slow[i] * self.path.iter().map(far).fold(f32::MAX, f32::min).min(4.0);
            }
        }
        let ratio = ((long + 0.5) / (l + 0.5)).ln();
        [shape, warped, turn / n, d(0, 0), d(N - 1, N - 1), ratio * ratio, cost, corners, pauses]
    }
}
