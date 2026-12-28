// SPDX-License-Identifier: AGPL-3.0-or-later
//! The keys: where they are, and what fingers do to them. From `src/launcher/keys.rs` of pShell, with a Russian
//! layout. It knows nothing of the screen or of who gets what is typed.

use crate::keymap;
use pshell_kit::draw::surface::Rect;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Key {
    Char(char),
    Back,
    Enter,
    Shift,
    Symbols,
    Hide,
    /// To the next language.
    Globe,
    Esc,
    Tab,
    Ctrl,
    Alt,
    Left,
    Down,
    Up,
    Right,
}

impl Key {
    /// The kernel's code, of a key that is the same in every language.
    fn code(self) -> Option<u32> {
        Some(match self {
            Key::Back => keymap::BACK,
            Key::Enter => keymap::ENTER,
            Key::Esc => keymap::ESC,
            Key::Tab => keymap::TAB,
            Key::Left => keymap::LEFT,
            Key::Down => keymap::DOWN,
            Key::Up => keymap::UP,
            Key::Right => keymap::RIGHT,
            _ => return None,
        })
    }
    fn repeats(self) -> bool {
        matches!(self, Key::Back | Key::Left | Key::Down | Key::Up | Key::Right)
    }
}

/// What came of a touch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Typed {
    /// A character, and what is held with it.
    Char(char, u32),
    /// Another key by its code, and what is held with it.
    Key(u32, u32),
    Hide,
}

/// Shift, Ctrl or Alt: pressed once it is for one key, twice until it is pressed again.
#[derive(Clone, Copy, Default)]
pub struct Latch {
    pub on: u8,
    at: f64,
}

impl Latch {
    fn press(&mut self, now: f64) {
        self.on = match self.on {
            0 => 1,
            1 if now - self.at < 0.35 => 2,
            _ => 0,
        };
        self.at = now;
    }
    /// Whether it counts for the key that is written now.
    fn take(&mut self) -> bool {
        let on = self.on > 0;
        if self.on == 1 {
            self.on = 0;
        }
        on
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Touch {
    Down,
    Move,
    Up,
}

/// Seconds until a held key shows what is behind it, or repeats, and between repeats.
const HOLD: f64 = 0.4;
const AGAIN: f64 = 0.05;

pub struct Language {
    pub name: &'static str,
    rows: [&'static str; 3],
}
pub const LANGUAGES: [Language; 2] = [
    Language { name: "English", rows: ["qwertyuiop", "asdfghjkl", "zxcvbnm"] },
    Language {
        name: "Русский", rows: ["йцукенгшщзх", "фывапролджэ", "ячсмитьбю"]
    },
];
const PAGES: [[&str; 3]; 2] = [["1234567890", "@#$%&-+()", "*\"':;!?"], ["~`|<>[]{}^", "€£¥°§_=/\\", "«»—¡…№•"]];

/// The letters behind a letter that is held.
fn others(c: char) -> &'static str {
    match c {
        'e' => "éèêëē",
        'y' => "ýÿ",
        'u' => "úùûüū",
        'i' => "íìîïī",
        'o' => "óòôöõøœ",
        'a' => "áàâäãåæā",
        's' => "ßśš",
        'd' => "ð",
        'g' => "ğ",
        'l' => "ł",
        'z' => "žźż",
        'c' => "çćč",
        'n' => "ñń",
        'е' => "ё",
        'ь' => "ъ",
        _ => "",
    }
}

/// The letters behind a held one, showing.
#[derive(Clone, Debug)]
pub struct Alts {
    pub key: usize,
    pub list: Vec<char>,
    pub boxes: Vec<Rect>,
    pub pick: usize,
}

struct Finger {
    id: i32,
    key: usize,
    /// It has already done its thing.
    done: bool,
    /// When it does it again, and what that was.
    again: f64,
    what: Option<Typed>,
}

#[derive(Default)]
pub struct Board {
    pub keys: Vec<(Rect, Key)>,
    pub language: usize,
    pub shift: Latch,
    pub ctrl: Latch,
    pub alt: Latch,
    pub page: usize,
    down: Vec<Finger>,
    held: Option<(i32, usize, f64)>,
    pub alts: Option<Alts>,
    /// Pixels for one dp, and the size of all of it.
    pub k: f32,
    size: (i32, i32),
    row: i32,
    /// The height of the row of Esc, Ctrl and the arrows, above the others.
    extra: i32,
    side: i32,
    /// It looks different from when this was last taken away.
    pub changed: bool,
}

impl Board {
    fn px(&self, v: f32) -> i32 {
        (v * self.k).round() as i32
    }

    /// `extra` is the height of the row above the letters, `side` what stays free at the left and the right, `foot`
    /// below the last row.
    pub fn fit(&mut self, size: (i32, i32), k: f32, (extra, side, foot): (f32, f32, f32)) {
        (self.size, self.k) = (size, k);
        self.side = self.px(side);
        self.extra = self.px(extra);
        self.row = (size.1 - self.px(6.0) - self.extra - self.px(foot)) / 4;
        self.let_all_go();
        self.lay();
    }

    /// Forgets the fingers: it goes away, or the keys move below them.
    pub fn let_all_go(&mut self) {
        self.down.clear();
        self.held = None;
        self.alts = None;
        (self.ctrl, self.alt) = Default::default();
        self.changed = true;
    }

    fn letters(&self) -> [&'static str; 3] {
        match self.page {
            0 => LANGUAGES[self.language].rows,
            n => PAGES[n - 1],
        }
    }

    fn lay(&mut self) {
        let (side, row, extra, top) = (self.side, self.row, self.extra, self.px(6.0));
        let wide = (self.size.0 - 2 * side) as f32;
        let mut keys = vec![];
        // `of` is how many letters fill a row.
        let mut put = |line: i32, at: &mut f32, w: f32, of: f32, k: Key| {
            let x = side + (*at * wide / of) as i32;
            *at += w;
            let end = side + (*at * wide / of) as i32;
            let (y, h) = if line < 0 { (top, extra) } else { (top + extra + line * row, row) };
            keys.push((Rect::new(x, y, end - x, h), k));
        };
        let mut at = 0.0;
        for k in [Key::Esc, Key::Tab, Key::Ctrl, Key::Alt, Key::Left, Key::Down, Key::Up, Key::Right] {
            put(-1, &mut at, 1.0, 8.0, k);
        }
        let rows = self.letters();
        let of = rows.map(|l| l.chars().count()).into_iter().max().unwrap_or(10) as f32;
        for (i, l) in rows.iter().enumerate() {
            // The longest rows fill the width; shorter ones sit in the middle, the last between Shift and Back.
            let n = l.chars().count() as f32;
            let mut at = (of - n) / 2.0;
            let edge = if n + 3.0 <= of { 1.5 } else { (of - n) / 2.0 };
            if i == 2 {
                put(2, &mut 0.0, edge, of, Key::Shift);
            }
            for c in l.chars() {
                put(i as i32, &mut at, 1.0, of, Key::Char(c));
            }
            if i == 2 {
                put(2, &mut (of - edge), edge, of, Key::Back);
            }
        }
        let mut at = 0.0;
        for (w, k) in [
            (1.5, Key::Symbols),
            (1.0, Key::Hide),
            (1.0, Key::Globe),
            (1.0, Key::Char(',')),
            (3.0, Key::Char(' ')),
            (1.0, Key::Char('.')),
            (1.5, Key::Enter),
        ] {
            put(3, &mut at, w, 10.0, k);
        }
        self.keys = keys;
        self.changed = true;
    }

    pub fn cased(&self, c: char) -> char {
        if self.shift.on == 0 || self.page != 0 {
            return c;
        }
        match c {
            'ß' => 'ẞ', // Its other capital is two letters.
            _ => c.to_uppercase().next().unwrap_or(c),
        }
    }

    /// The number a letter of the top row has behind it.
    fn number(&self, c: char) -> Option<char> {
        let at = (self.page == 0).then(|| self.letters()[0].chars().position(|l| l == c))??;
        "1234567890".chars().nth(at)
    }

    /// What the corner of a key promises: its number, or the Russian letter that has no key of its own.
    pub fn hint(&self, c: char) -> Option<char> {
        if self.language == 1 { self.behind(Key::Char(c)).first().copied() } else { self.number(c) }
    }

    /// What is behind a key; the first is what holding it alone gives.
    pub fn behind(&self, k: Key) -> Vec<char> {
        let Key::Char(c) = k else { return vec![] };
        if self.page != 0 {
            return vec![];
        }
        let (n, l) = (self.number(c), others(c).chars());
        // A Russian letter behind another is needed far more often than the number.
        if self.language == 1 { l.chain(n).collect() } else { n.into_iter().chain(l).collect() }
    }

    /// A finger is on a key.
    pub fn has(&self, id: i32) -> bool {
        self.down.iter().any(|d| d.id == id)
    }

    pub fn pressed(&self, i: usize) -> bool {
        self.down.iter().any(|d| d.key == i)
    }

    pub fn touch(&mut self, what: Touch, id: i32, x: f32, y: f32, now: f64, out: &mut Vec<Typed>) {
        match what {
            Touch::Down => {
                // Between the edge and the first key is still that key.
                let x = x.clamp(self.side as f32, (self.size.0 - self.side - 1) as f32);
                let y = y.max(self.px(6.0) as f32);
                // Shorter rows leave room at their ends: the nearest key of the row.
                let near = |r: &Rect| (r.x as f32 - x).max(x - (r.x + r.w - 1) as f32).max(0.0);
                let row = |r: &Rect| y >= r.y as f32 && y < (r.y + r.h) as f32;
                let Some(i) = (0..self.keys.len())
                    .filter(|i| row(&self.keys[*i].0))
                    .min_by(|a, b| near(&self.keys[*a].0).total_cmp(&near(&self.keys[*b].0)))
                else {
                    return;
                };
                let key = self.keys[i].1;
                // Two thumbs: the first key counts as soon as the second goes down.
                self.alts = None;
                self.held = None;
                for d in std::mem::take(&mut self.down) {
                    if !d.done && self.do_key(d.key, now, out) {
                        // The keys are others now, so this finger is on one of those.
                        self.changed = true;
                        return self.touch(what, id, x, y, now, out);
                    }
                }
                // What has nothing behind it needn't wait for the finger to leave.
                let hold = !self.behind(key).is_empty();
                let done = matches!(key, Key::Esc | Key::Tab) || key.repeats() || matches!(key, Key::Char(_)) && !hold;
                let again = if key.repeats() { now + HOLD } else { f64::MAX };
                self.down.push(Finger { id, key: i, done, again, what: None });
                self.held = hold.then_some((id, i, now + HOLD));
                self.changed = true;
                if done {
                    self.do_key(i, now, out);
                    // Again it is the same, with the Ctrl that was only for one key.
                    if let Some(d) = self.down.last_mut() {
                        d.what = out.last().copied();
                    }
                }
            }
            Touch::Move => {
                let mine = |a: &&mut Alts| self.down.iter().any(|d| d.id == id && d.key == a.key);
                if let Some(a) = self.alts.as_mut().filter(mine) {
                    let far = |r: &Rect| ((r.x + r.w / 2) as f32 - x).abs();
                    let near =
                        (0..a.boxes.len()).min_by(|i, j| far(&a.boxes[*i]).total_cmp(&far(&a.boxes[*j]))).unwrap_or(0);
                    self.changed |= near != a.pick;
                    a.pick = near;
                }
            }
            Touch::Up => {
                let Some(n) = self.down.iter().position(|d| d.id == id) else {
                    return;
                };
                let d = self.down.remove(n);
                self.changed = true;
                if self.held.is_some_and(|h| h.0 == id) {
                    self.held = None;
                }
                if let Some(a) = self.alts.take_if(|a| a.key == d.key) {
                    self.write(a.list[a.pick], out);
                } else if !d.done {
                    self.do_key(d.key, now, out);
                }
            }
        }
    }

    fn write(&mut self, c: char, out: &mut Vec<Typed>) {
        let written = self.cased(c);
        if self.page == 0 && c != ' ' {
            self.shift.take();
        }
        let with = self.with();
        out.push(Typed::Char(written, with));
    }

    /// What is held with the next key, besides Shift.
    fn with(&mut self) -> u32 {
        self.changed = true;
        let ctrl = if self.ctrl.take() { keymap::CTRL } else { 0 };
        ctrl | if self.alt.take() { keymap::ALT } else { 0 }
    }

    /// True when the keys are others afterwards.
    fn do_key(&mut self, i: usize, now: f64, out: &mut Vec<Typed>) -> bool {
        let Some(&(_, key)) = self.keys.get(i) else {
            return false;
        };
        match key {
            Key::Char(c) => self.write(c, out),
            Key::Hide => out.push(Typed::Hide),
            Key::Shift if self.page > 0 => self.page = 3 - self.page,
            Key::Shift => self.shift.press(now),
            Key::Ctrl => self.ctrl.press(now),
            Key::Alt => self.alt.press(now),
            Key::Symbols => self.page = (self.page == 0) as usize,
            Key::Globe => {
                self.language = (self.language + 1) % LANGUAGES.len();
                self.page = 0;
            }
            _ => {
                // Shift is for selecting with the arrows and going back with Tab; the others mean the same with it.
                let shifts = key == Key::Tab || key.repeats() && key != Key::Back;
                let shift = if shifts && self.page == 0 && self.shift.take() { keymap::SHIFT } else { 0 };
                let with = shift | self.with();
                out.extend(key.code().map(|c| Typed::Key(c, with)));
            }
        }
        let other = matches!(key, Key::Symbols | Key::Globe) || key == Key::Shift && self.page > 0;
        if other {
            self.lay();
        }
        other
    }

    /// Shows every state of the keys to `see`, and is then as it was.
    pub fn each(&mut self, mut see: impl FnMut(&Board)) {
        let was = (self.language, self.page, self.shift);
        for language in 0..LANGUAGES.len() {
            for page in 0..=PAGES.len() {
                for on in 0..if page == 0 { 3 } else { 1 } {
                    (self.language, self.page, self.shift.on) = (language, page, on);
                    self.lay();
                    see(self);
                }
            }
        }
        (self.language, self.page, self.shift) = was;
        self.lay();
    }

    /// When something happens without a finger moving.
    pub fn next(&self) -> Option<f64> {
        let held = self.held.map(|h| h.2);
        let again = self.down.iter().map(|d| d.again).filter(|t| *t < f64::MAX);
        again.chain(held).min_by(f64::total_cmp)
    }

    pub fn tick(&mut self, now: f64, out: &mut Vec<Typed>) {
        for d in self.down.iter_mut().filter(|d| now >= d.again) {
            d.again = now + AGAIN;
            out.extend(d.what);
        }
        if let Some((_, i, _)) = self.held.take_if(|h| now >= h.2) {
            self.open_alts(i);
        }
    }

    /// The letters behind a held one, in a strip over the row next to it.
    fn open_alts(&mut self, i: usize) {
        let (r, key) = self.keys[i];
        let list = self.behind(key);
        let y = if r.y >= self.row { r.y - self.row } else { r.y + self.row };
        let n = list.len() as i32;
        let w = r.w.max(self.px(38.0));
        let edge = self.side.max(self.px(4.0));
        let last = (self.size.0 - edge - n * w).max(edge);
        // The first one, which is chosen already, right over the finger where there is room.
        let x = (r.x + (r.w - w) / 2).clamp(edge, last);
        let boxes = (0..n).map(|j| Rect::new(x + j * w, y, w, self.row)).collect();
        self.alts = Some(Alts { key: i, list, boxes, pick: 0 });
        self.changed = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Hand(Board, Vec<Typed>, f64);
    impl Hand {
        fn new() -> Hand {
            let mut b = Board::default();
            b.fit((828, 580), 2.0, (38.0, 4.0, 20.0));
            Hand(b, vec![], 10.0)
        }
        fn at(&self, k: Key) -> (f32, f32) {
            self.0.keys.iter().find(|x| x.1 == k).unwrap().0.middle()
        }
        fn go(&mut self, what: Touch, id: i32, k: Key) {
            let (x, y) = self.at(k);
            self.0.touch(what, id, x, y, self.2, &mut self.1);
        }
        fn tap(&mut self, k: Key) {
            self.go(Touch::Down, 0, k);
            self.2 += 0.05;
            // The finger is where it was, whatever is there now.
            self.0.touch(Touch::Up, 0, 0.0, 0.0, self.2, &mut self.1);
            self.2 += 0.5;
        }
        fn text(&mut self) -> String {
            let c = |t| match t {
                Typed::Char(c, 0) => c,
                Typed::Key(keymap::BACK, 0) => '<',
                Typed::Hide => '_',
                _ => panic!("{t:?}"),
            };
            self.1.drain(..).map(c).collect()
        }
    }

    #[test]
    fn every_key_writes_something_real() {
        let mut h = Hand::new();
        let mut seen = 0;
        h.0.each(|b| {
            seen += 1;
            for &(r, k) in &b.keys {
                assert!(r.x >= 0 && r.x + r.w <= 828 && r.w > 60, "{k:?} {r:?}");
                let Key::Char(c) = k else { continue };
                for c in b.behind(k).into_iter().chain([c]) {
                    let c = b.cased(c);
                    assert!(crate::keymap::stroke(c).is_some(), "{c}");
                }
            }
        });
        assert_eq!(seen, 10);
    }

    #[test]
    fn ctrl_is_for_one_key_or_until_pressed_again() {
        use keymap::{CTRL, LEFT, SHIFT, TAB};
        let mut h = Hand::new();
        h.tap(Key::Ctrl);
        h.tap(Key::Char('c'));
        h.tap(Key::Char('c'));
        assert_eq!(std::mem::take(&mut h.1), [Typed::Char('c', CTRL), Typed::Char('c', 0)]);
        h.tap(Key::Ctrl);
        h.2 -= 0.5;
        h.tap(Key::Ctrl);
        h.tap(Key::Left);
        h.tap(Key::Left);
        h.tap(Key::Ctrl);
        h.tap(Key::Left);
        assert_eq!(std::mem::take(&mut h.1), [CTRL, CTRL, 0].map(|m| Typed::Key(LEFT, m)));
        h.tap(Key::Shift);
        h.tap(Key::Tab);
        // A held arrow stays what it was, though Shift was for one key.
        h.tap(Key::Shift);
        h.go(Touch::Down, 0, Key::Left);
        h.2 = h.0.next().unwrap();
        h.0.tick(h.2, &mut h.1);
        assert_eq!(h.1, [Typed::Key(TAB, SHIFT), Typed::Key(LEFT, SHIFT), Typed::Key(LEFT, SHIFT)]);
    }

    #[test]
    fn russian_with_a_capital() {
        let mut h = Hand::new();
        h.tap(Key::Globe);
        h.tap(Key::Shift);
        for c in "привет".chars() {
            h.tap(Key::Char(c));
        }
        h.tap(Key::Char(' '));
        h.tap(Key::Hide);
        assert_eq!(h.text(), "Привет _");
    }

    #[test]
    fn holding_gives_the_letter_behind() {
        let mut h = Hand::new();
        h.tap(Key::Globe);
        for (k, want) in [('е', "ё"), ('ь', "ъ"), ('й', "1")] {
            h.go(Touch::Down, 0, Key::Char(k));
            h.2 += 0.5;
            assert!(h.0.next().unwrap() <= h.2);
            h.0.tick(h.2, &mut h.1);
            h.go(Touch::Up, 0, Key::Char(k));
            assert_eq!(h.text(), want);
        }
    }

    #[test]
    fn two_thumbs_keep_the_order() {
        let mut h = Hand::new();
        h.go(Touch::Down, 1, Key::Char('e'));
        h.go(Touch::Down, 2, Key::Char('f'));
        h.go(Touch::Up, 1, Key::Char('e'));
        h.go(Touch::Up, 2, Key::Char('f'));
        assert_eq!(h.text(), "ef");
        // Shift held with one thumb, a letter with the other.
        h.go(Touch::Down, 1, Key::Shift);
        h.go(Touch::Down, 2, Key::Char('f'));
        assert_eq!(h.text(), "F");
    }

    #[test]
    fn back_repeats_while_held() {
        let mut h = Hand::new();
        h.go(Touch::Down, 0, Key::Back);
        assert_eq!(h.text(), "<");
        for _ in 0..3 {
            h.2 = h.0.next().unwrap();
            h.0.tick(h.2, &mut h.1);
        }
        assert_eq!(h.text(), "<<<");
        h.go(Touch::Up, 0, Key::Back);
        assert_eq!(h.0.next(), None);
    }

    #[test]
    fn a_finger_beside_a_short_row_gets_its_last_key() {
        let mut h = Hand::new();
        let (_, y) = h.at(Key::Char('a'));
        h.0.touch(Touch::Down, 0, 1.0, y, h.2, &mut h.1);
        h.0.touch(Touch::Up, 0, 1.0, y, h.2, &mut h.1);
        assert_eq!(h.text(), "a");
    }
}
