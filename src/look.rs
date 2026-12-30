// SPDX-License-Identifier: AGPL-3.0-or-later
//! How the keys look. How they are drawn comes from pShell. Only keys that look different from before are drawn.

use crate::board::{Alts, Board, EMOJI, Key, LANGUAGES};
use crate::config::Colors;
use crate::dictation::Dictation;
use crate::emoji;
use pkeys_words::Point;
use pshell_kit::draw::icons;
use pshell_kit::draw::surface::{Rect, Surface};
use pshell_kit::draw::text::{Text, Weight};
use std::collections::HashMap;

const SOLID: u32 = 0xff00_0000;

/// A letter, as how much of each pixel it covers. Only the part that has any is kept.
struct Glyph {
    /// Where that part is from the start of the letter and its line.
    x: i32,
    y: i32,
    w: i32,
    cover: Vec<u8>,
    /// How far on the next letter starts.
    wide: f32,
}

impl Glyph {
    fn new(s: &Surface, x: i32, y: i32, wide: f32) -> Glyph {
        let ink = |x: i32, y: i32| (s.px[(y * s.w + x) as usize] >> 24) as u8;
        let (rows, columns) = (0..s.h, 0..s.w);
        let row = |y: &i32| columns.clone().any(|x| ink(x, *y) > 0);
        let column = |x: &i32| rows.clone().any(|y| ink(*x, y) > 0);
        let (Some(top), Some(left)) = (rows.clone().find(row), columns.clone().find(column)) else {
            return Glyph { x: 0, y: 0, w: 0, cover: vec![], wide };
        };
        let bottom = rows.clone().rev().find(row).unwrap_or(top);
        let right = columns.clone().rev().find(column).unwrap_or(left);
        let cover = (top..=bottom).flat_map(|y| (left..=right).map(move |x| ink(x, y))).collect();
        Glyph { x: left - x, y: top - y, w: right - left + 1, cover, wide }
    }
    fn draw(&self, s: &mut Surface, x: i32, y: i32, ink: u32) {
        if self.w > 0 {
            s.mask(x + self.x, y + self.y, self.w, &self.cover, ink);
        }
    }
}

/// All that a key looks like.
#[derive(Clone, Copy, PartialEq)]
struct Face {
    all: Rect,
    key: Key,
    letter: Option<char>,
    pressed: bool,
    latch: u8,
    page: usize,
    language: usize,
    /// Another word is offered there when this is another number.
    turn: u32,
}

/// Sizes of the words above the keys: the usual one, and one for long words.
const OFFER: [f32; 2] = [17.0, 12.5];
/// How thick the way of a finger is drawn at its end, as a radius.
const THICK: f32 = 4.0;

pub struct Look {
    letters: HashMap<(char, u32), Glyph>,
    /// The scale that the letters are for.
    warm: f32,
    /// Only while something is drawn that wasn't before: the fonts it reads are large.
    text: Option<Text>,
    /// The emoji seen since their page was opened; in colour, so they need far more than letters.
    emoji: HashMap<(char, u32), Surface>,
    colors: Colors,
    /// What is in the picture now.
    faces: Vec<Face>,
    strip: Option<(Rect, usize)>,
    /// Where the way of a finger is drawn.
    trail: Vec<Rect>,
    /// Used again for each piece of it.
    cover: Vec<u8>,
}

const SHIFT: &str = r#"<path d="M12 4 20 12.4H15.8V18.6H8.2V12.4H4Z"/>"#;
/// The pictures on keys, as lines in a square of 24.
const ICONS: [(&str, &str); 15] = [
    ("shift", SHIFT),
    ("shift on", r#"<path fill="white" d="M12 4 20 12.4H15.8V18.6H8.2V12.4H4Z"/>"#),
    ("caps", r#"<path fill="white" d="M12 2.5 20 10.9H15.8V16H8.2V10.9H4Z"/><path d="M8.2 20.5H15.8"/>"#),
    (
        "back",
        r#"<path d="M8.8 5.5H19.5a2 2 0 0 1 2 2V16.5a2 2 0 0 1-2 2H8.8L2.5 12Z M11.8 9.4 17 14.6M17 9.4 11.8 14.6"/>"#,
    ),
    (
        "return",
        r#"<path d="M13.5 5H18.8a1.7 1.7 0 0 1 1.7 1.7V12.8a1.7 1.7 0 0 1-1.7 1.7H3.5M8.3 9.7 3.5 14.5 8.3 19.3"/>"#,
    ),
    (
        "globe",
        r#"<circle cx="12" cy="12" r="9.5"/><ellipse cx="12" cy="12" rx="4.4" ry="9.5"/>
        <path d="M12 2.5V21.5M2.5 12H21.5M4.6 6.2Q12 10 19.4 6.2M4.6 17.8Q12 14 19.4 17.8"/>"#,
    ),
    (
        "mic",
        r#"<rect x="8.8" y="1.8" width="6.4" height="12.6" rx="3.2"/>
        <path d="M5.2 10.4V11.2a6.8 6.8 0 0 0 13.6 0V10.4M12 18V22M8 22H16"/>"#,
    ),
    (
        "hide",
        r#"<rect x="2.5" y="3" width="19" height="12" rx="2.4"/><path d="M8.8 18.4 12 21.4 15.2 18.4M8.5 11.7H15.5"/>
        <path stroke-width="1.9" d="M6.3 7.2H6.4M10.1 7.2H10.2M13.9 7.2H14M17.7 7.2H17.8"/>"#,
    ),
    (
        "smile",
        r#"<path fill="white" stroke="none" fill-rule="evenodd" d="M12 2a10 10 0 1 0 0 20a10 10 0 0 0 0-20Z
        M8.6 7.2a1.2 1.7 0 1 1 0 3.4a1.2 1.7 0 0 1 0-3.4Z M15.4 7.2a1.2 1.7 0 1 1 0 3.4a1.2 1.7 0 0 1 0-3.4Z
        M6 13H18C17.7 16.2 15.2 18.4 12 18.4S6.3 16.2 6 13Z"/>"#,
    ),
    ("left", r#"<path d="M19.5 12H4.5M10.7 5.8 4.5 12 10.7 18.2"/>"#),
    ("down", r#"<path d="M12 4.5V19.5M5.8 13.3 12 19.5 18.2 13.3"/>"#),
    ("up", r#"<path d="M12 19.5V4.5M5.8 10.7 12 4.5 18.2 10.7"/>"#),
    ("right", r#"<path d="M4.5 12H19.5M13.3 5.8 19.5 12 13.3 18.2"/>"#),
    // The sign of Omarchy, from its own font (MIT).
    (
        "super",
        r#"<path fill="white" stroke="none" transform="matrix(.0186 0 0 -.0186 2.5 21.5)"
        d="M70 70H549V0H0V1024H1024V0H626V70H954V954H70ZM884 140H140V884H551V814H210V210H814V814H736V884H884ZM471
        140H549V70H471ZM473 954H551V884H473ZM0 551H210V473H0Z"/>"#,
    ),
    ("none", ""),
];

/// Its number in `ICONS`, as a character from where Unicode has nothing.
fn icon(name: &str) -> char {
    let i = ICONS.iter().position(|i| i.0 == name).unwrap_or(ICONS.len() - 1);
    char::from_u32(0xe000 + i as u32).unwrap_or(' ')
}

fn picture(icon: char, px: i32) -> Surface {
    let lines = ICONS.get((icon as usize).wrapping_sub(0xe000)).map_or("", |i| i.1);
    let how = r#"fill="none" stroke="white" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round""#;
    let all = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><g {how}>{lines}</g></svg>"#);
    icons::svg(all.as_bytes(), px).unwrap_or_else(|| Surface::new(px, px))
}

impl Look {
    pub fn new(colors: Colors) -> Look {
        Look {
            letters: HashMap::new(),
            warm: 0.0,
            text: None,
            emoji: HashMap::new(),
            colors,
            faces: vec![],
            strip: None,
            trail: vec![],
            cover: vec![],
        }
    }

    /// True when they are others than before.
    pub fn paint(&mut self, colors: Colors) -> bool {
        let new = self.colors != colors;
        if new {
            self.colors = colors;
            self.forget();
        }
        new
    }

    /// There are other letters now.
    pub fn cool(&mut self) {
        self.warm = 0.0;
    }

    /// Draws every letter there is once, and lets go of the fonts. No press waits for one later.
    pub fn warm(&mut self, b: &mut Board, (w, h): (i32, i32)) -> Result<(), String> {
        if self.warm == b.k {
            return Ok(());
        }
        self.letters.clear();
        self.text = Some(Text::new()?);
        let mut s = Surface::new(w, h);
        b.each(|b| {
            for i in 0..b.keys.len() {
                let f = self.face(b, i);
                self.key(&mut s, b, f);
                for c in b.behind(f.key) {
                    self.letter(b.cased(c), 22.0 * b.k);
                }
                if b.page == 0 {
                    for c in b.behind(f.key).chain(f.letter).chain("'-…".chars()) {
                        for size in OFFER {
                            self.letter(b.cased(c), size * b.k);
                        }
                    }
                }
            }
        });
        self.warm = b.k;
        self.let_go();
        Ok(())
    }

    /// The fonts and the emoji aren't needed for now.
    fn let_go(&mut self) {
        if self.text.take().is_some() {
            self.emoji = HashMap::new();
            // SAFETY: only gives free memory back.
            unsafe { libc::malloc_trim(0) };
        }
    }

    /// The picture is a new one, with nothing in it.
    pub fn forget(&mut self) {
        self.let_go();
        self.faces.clear();
        self.strip = None;
        self.trail.clear();
    }

    fn letter(&mut self, c: char, size: f32) -> &Glyph {
        self.letters.entry((c, size.to_bits())).or_insert_with(|| {
            let Some(text) = &mut self.text else {
                eprintln!("a letter came late");
                return Glyph { x: 0, y: 0, w: 0, cover: vec![], wide: 0.0 };
            };
            let l = text.line(c.encode_utf8(&mut [0; 4]), size, Weight::Regular, f32::MAX);
            let (pad, base) = (4, (size * 1.1).round());
            let mut s = Surface::new(l.width.ceil() as i32 + 2 * pad, (size * 1.5).ceil() as i32);
            text.draw(&mut s, &l, pad as f32, base, 0xffff_ffff);
            Glyph::new(&s, pad, base as i32, l.width)
        })
    }

    /// An emoji with its middle at `x` and `y`.
    fn emoji(&mut self, s: &mut Surface, c: char, size: f32, (x, y): (f32, f32)) {
        if self.text.is_none() {
            self.text = Text::new().ok();
        }
        let text = &mut self.text;
        let p = self.emoji.entry((c, size.to_bits())).or_insert_with(|| {
            let Some(text) = text else { return Surface::new(1, 1) };
            let word: String = [c].into_iter().chain(emoji::needs_colour(c).then_some(emoji::COLOUR)).collect();
            let l = text.line(&word, size, Weight::Regular, f32::MAX);
            let mut p = Surface::new(l.width.ceil() as i32, (size * 1.3).ceil() as i32);
            // The heart is a letter in some fonts, Inter for one, and those have no colour of their own.
            text.draw(&mut p, &l, 0.0, size.round(), 0xffe8_3a48);
            p
        });
        s.draw(p, p.bounds(), (x - p.w as f32 / 2.0).round() as i32, (y - p.h as f32 / 2.0).round() as i32, 1.0);
    }

    /// A word with its middle at `x`, and its line where pShell has it for this height.
    fn word(&mut self, s: &mut Surface, word: &str, size: f32, (x, y): (f32, f32), ink: u32) {
        let wide: f32 = word.chars().map(|c| self.letter(c, size).wide).sum();
        let mut left = x - wide / 2.0;
        for c in word.chars() {
            let l = self.letter(c, size);
            l.draw(s, left.round() as i32, (y + size * 0.35).round() as i32, SOLID | ink);
            left += l.wide;
        }
    }

    fn face(&self, b: &Board, i: usize) -> Face {
        let (all, key) = b.keys[i];
        let letter = if let Key::Char(c) = key { Some(b.cased(c)) } else { None };
        let latch = match key {
            Key::Shift if b.page == 0 => b.shift.on,
            Key::Ctrl => b.ctrl.on,
            Key::Alt => b.alt.on,
            Key::Super => b.logo.on,
            Key::Mic => b.dictation as u8,
            Key::Kind(i) => (b.page == EMOJI + i) as u8,
            _ => 0,
        };
        let turn = if matches!(key, Key::Offer(_)) { b.turn } else { 0 };
        Face { all, key, letter, pressed: b.pressed(i), latch, page: b.page, language: b.language, turn }
    }

    /// Brings the picture up to date, and says where it changed.
    pub fn draw(&mut self, s: &mut Surface, b: &Board) -> Vec<Rect> {
        if b.page < EMOJI {
            self.let_go();
        }
        let faces: Vec<Face> = (0..b.keys.len()).map(|i| self.face(b, i)).collect();
        let strip = b.alts.as_ref().map(|a| (Self::around(a, b.k).clip(&s.bounds()), a.pick));
        let same = |(a, b): (&Face, &Face)| a.all == b.all;
        if faces.len() != self.faces.len() || !faces.iter().zip(&self.faces).all(same) {
            self.faces.clear();
            self.strip = None;
            self.trail.clear();
        }
        let whole = self.faces.is_empty();
        let mut out = vec![];
        if whole {
            s.clear(s.bounds(), SOLID | self.colors.panel);
            out.push(s.bounds());
        }
        let moved = strip != self.strip;
        let mut under = vec![];
        if moved {
            for (r, _) in [strip, self.strip].into_iter().flatten() {
                s.clear(r, SOLID | self.colors.panel);
                under.push(r);
            }
        }
        // It is drawn anew each time, on fresh keys: where it is thin at its end it was thicker before.
        let trail = Self::pieces(b.trail(), b.k, &s.bounds());
        for r in self.trail.iter().chain(&trail) {
            s.clear(*r, SOLID | self.colors.panel);
            under.push(*r);
        }
        let meets = |a: &Rect, r: &Rect| !a.clip(r).empty();
        let mut again = moved;
        for (i, f) in faces.iter().enumerate() {
            let below = under.iter().any(|r| meets(&f.all, r));
            if whole || below || self.faces[i] != *f {
                self.key(s, b, *f);
                out.push(f.all);
                again |= strip.is_some_and(|(r, _)| meets(&f.all, &r));
            }
        }
        if again {
            self.alts(s, b);
        }
        self.way(s, b.trail(), &trail, b.k);
        out.extend(under);
        (self.faces, self.strip, self.trail) = (faces, strip, trail);
        if whole { vec![s.bounds()] } else { out }
    }

    /// What each piece of the way of a finger covers.
    fn pieces(way: &[Point], k: f32, all: &Rect) -> Vec<Rect> {
        let far = THICK * k + 1.0;
        let piece = |p: &[Point]| {
            let (x, y) = (p[0].x.min(p[1].x) - far, p[0].y.min(p[1].y) - far);
            let (w, h) = ((p[0].x - p[1].x).abs() + 2.0 * far, (p[0].y - p[1].y).abs() + 2.0 * far);
            Rect::new(x as i32, y as i32, w as i32 + 2, h as i32 + 2).clip(all)
        };
        way.windows(2).map(piece).collect()
    }

    /// The way of a finger, thinner where it was longer ago.
    fn way(&mut self, s: &mut Surface, way: &[Point], pieces: &[Rect], k: f32) {
        let step = THICK * k / way.len().max(1) as f32;
        for (i, (p, r)) in way.windows(2).zip(pieces).enumerate().filter(|(_, (_, r))| !r.empty()) {
            let (dx, dy) = (p[1].x - p[0].x, p[1].y - p[0].y);
            let long = (dx * dx + dy * dy).max(1e-6);
            self.cover.clear();
            for y in r.y..r.y + r.h {
                for x in r.x..r.x + r.w {
                    let (px, py) = (x as f32 + 0.5 - p[0].x, y as f32 + 0.5 - p[0].y);
                    let part = ((px * dx + py * dy) / long).clamp(0.0, 1.0);
                    let far = (px - dx * part).hypot(py - dy * part);
                    let thick = step * (i as f32 + 1.0 + part);
                    self.cover.push(((thick + 0.5 - far).clamp(0.0, 1.0) * 255.0) as u8);
                }
            }
            s.mask(r.x, r.y, r.w, &self.cover, SOLID | self.colors.accent);
        }
    }

    /// One of the words above the keys.
    fn offer(&mut self, s: &mut Surface, b: &Board, i: usize, all: Rect, pressed: bool) {
        let (k, c) = (b.k, self.colors);
        let px = |v: f32| (v * k).round() as i32;
        let line = |x: i32| Rect::new(x, all.y + px(9.0), px(0.75).max(1), all.h - 2 * px(9.0));
        if i > 0 && b.offer(i - 1).is_some() && b.offer(i).is_some() {
            s.clear(line(all.x), SOLID | c.key);
        }
        let Some(word) = b.offer(i) else { return };
        if pressed {
            let r = Rect::new(all.x + px(3.0), all.y + px(3.0), all.w - 2 * px(3.0), all.h - 2 * px(3.0));
            s.round(r, 8.5 * k, SOLID | c.pressed);
        }
        let room = all.w as f32 - 12.0 * k;
        let mut wide = |w: &str, size: f32| w.chars().map(|l| self.letter(l, size * k).wide).sum::<f32>();
        let size = if wide(word, OFFER[0]) <= room { OFFER[0] } else { OFFER[1] };
        // Of a very long one the end says more than the start, which was typed.
        let mut shown = word.to_string();
        while wide(&shown, size) > room && shown.chars().count() > 2 {
            shown = "…".chars().chain(shown.chars().skip(2)).collect();
        }
        let middle = (all.x as f32 + all.w as f32 / 2.0, all.y as f32 + all.h as f32 / 2.0);
        self.word(s, &shown, size * k, middle, c.text);
    }

    fn key(&mut self, s: &mut Surface, b: &Board, f: Face) {
        let Face { all, key, pressed, latch, .. } = f;
        let (k, c) = (b.k, self.colors);
        let px = |v: f32| (v * k).round() as i32;
        // What isn't for writing has no face of its own, as long as nothing happens to it.
        let above = matches!(key, Key::Esc | Key::Tab | Key::Ctrl | Key::Alt)
            || matches!(key, Key::Left | Key::Down | Key::Up | Key::Right);
        let around = matches!(key, Key::Globe | Key::Super | Key::Hide | Key::Mic);
        let emoji = b.page >= EMOJI && matches!(key, Key::Char(_) | Key::Kind(_));
        let (gx, gy) = (px(3.0).min(all.w / 12), px(if above { 3.0 } else { all.h as f32 / k / 10.0 }));
        let r = Rect::new(all.x + gx, all.y + gy, all.w - 2 * gx, all.h - 2 * gy);
        s.clear(all, SOLID | c.panel);
        if let Key::Offer(i) = key {
            return self.offer(s, b, i, all, pressed);
        }
        let on = latch > 0 && matches!(key, Key::Ctrl | Key::Alt | Key::Super);
        let mic = latch > 0 && key == Key::Mic;
        let (face, ink) = match () {
            _ if mic && latch == Dictation::On as u8 => (Some(c.live), c.on_live),
            _ if on => (Some(c.accent), c.on_accent),
            _ if pressed || mic => (Some(c.pressed), c.text),
            _ if emoji && latch > 0 => (Some(c.key), c.text),
            _ if above || around || emoji => (None, c.text),
            _ => (Some(c.key), c.text),
        };
        if let Some(face) = face {
            let d = r.w.min(r.h);
            let circle = Rect::new(r.x + (r.w - d) / 2, r.y + (r.h - d) / 2, d, d);
            let r = if mic { circle } else { r };
            s.round(r, if mic { d as f32 / 2.0 } else { 8.5 * k }.min(r.h as f32 / 2.0), SOLID | face);
        }
        let middle = (r.x as f32 + r.w as f32 / 2.0, r.y as f32 + r.h as f32 / 2.0);
        let language = &LANGUAGES[b.language];
        let (word, size) = match key {
            Key::Char(l) if emoji => {
                // It is a quarter wider than its size, and must not grow over the next one.
                let large = (34.0 * k).min(all.w as f32 / 1.3);
                return self.emoji(s, l, if pressed { large } else { 28.0 * k }, middle);
            }
            Key::Kind(i) => return self.emoji(s, emoji::KINDS[i].chars().next().unwrap_or(' '), 18.0 * k, middle),
            Key::Char(' ') => {
                // Which language it is, small and in the corner.
                let size = 11.5 * k;
                let wide: f32 = language.name.chars().map(|l| self.letter(l, size).wide).sum();
                let at = ((r.x + r.w) as f32 - 6.0 * k - wide / 2.0, (r.y + r.h) as f32 - 10.0 * k);
                return self.word(s, language.name, size, at, c.dim);
            }
            Key::Char(l) => {
                let l = f.letter.unwrap_or(l);
                // Pressed, the letter grows, so that it shows past the thumb. Drawn now, it is there when that happens.
                let (small, large) = (if l.is_lowercase() { 24.0 } else { 22.5 } * k, 29.0 * k);
                // On the narrowest phones the widest ones have no room to grow.
                let fits = self.letter(l, large).wide + k <= r.w as f32;
                let size = if pressed && fits { large } else { small };
                return self.word(s, l.encode_utf8(&mut [0; 4]), size, middle, ink);
            }
            Key::Symbols => (if b.page == 0 { "123" } else { language.abc }, 16.5),
            Key::Shift if b.page == 1 => ("#+=", 15.0),
            Key::Shift if b.page == 2 => ("123", 15.0),
            Key::Shift => (["shift", "shift on", "caps"][latch.min(2) as usize], 0.0),
            Key::Back => ("back", 0.0),
            Key::Emoji => ("smile", 0.0),
            Key::Globe => ("globe", 0.0),
            Key::Super => ("super", 0.0),
            Key::Mic => ("mic", 0.0),
            Key::Hide => ("hide", 0.0),
            Key::Enter => ("return", 0.0),
            Key::Left => ("left", 0.0),
            Key::Down => ("down", 0.0),
            Key::Up => ("up", 0.0),
            Key::Right => ("right", 0.0),
            Key::Esc => ("esc", 15.0),
            Key::Tab => ("tab", 15.0),
            Key::Ctrl => ("ctrl", 15.0),
            Key::Alt => ("alt", 15.0),
            Key::Offer(_) => return,
        };
        if size > 0.0 {
            if on && latch == 2 {
                // Until it is pressed again.
                let line = Rect::new(r.x + r.w / 2 - px(9.0), r.y + r.h - px(4.0), px(18.0), px(2.0));
                s.round(line, k, SOLID | ink);
            }
            // On a narrow phone the word would touch the edges of its key. Both sizes are there from the start, since the
            // width may change without the letters being drawn again.
            let [usual, small] = [size, 13.0].map(|size| {
                let wide: f32 = word.chars().map(|l| self.letter(l, size * k).wide).sum();
                (size, wide)
            });
            let size = if usual.1 + 6.0 * k > r.w as f32 { small.0 } else { usual.0 };
            return self.word(s, word, size * k, middle, ink);
        }
        let size = px(if above {
            17.0
        } else if around {
            26.0
        } else {
            22.0
        });
        let which = icon(word);
        let l = self.letters.entry((which, size as u32));
        let l = l.or_insert_with(|| Glyph::new(&picture(which, size), 0, 0, size as f32));
        l.draw(s, r.x + (r.w - size) / 2, r.y + (r.h - size) / 2, SOLID | ink);
    }

    /// The strip with the letters behind a held one.
    fn around(a: &Alts, k: f32) -> Rect {
        let pad = (2.0 * k).round() as i32;
        let (first, last) = (a.boxes[0], a.boxes[a.boxes.len() - 1]);
        Rect::new(first.x - pad, first.y - pad, last.x + last.w - first.x + 2 * pad, first.h + 2 * pad)
    }

    fn alts(&mut self, s: &mut Surface, b: &Board) {
        let Some(a) = &b.alts else { return };
        let k = b.k;
        let pad = (2.0 * k).round() as i32;
        let c = self.colors;
        // A thin edge, so that it stands out from keys of the same colour.
        let all = Self::around(a, k);
        s.round(all, 11.0 * k, SOLID | c.dim);
        let edge = (k * 0.75).round().max(1.0) as i32;
        let inner = Rect::new(all.x + edge, all.y + edge, all.w - 2 * edge, all.h - 2 * edge);
        s.round(inner, 11.0 * k - edge as f32, SOLID | c.strip);
        for (j, (r, l)) in a.boxes.iter().zip(&a.list).enumerate() {
            let r = Rect::new(r.x + pad, r.y + pad, r.w - 2 * pad, r.h - 2 * pad);
            let mut ink = c.text;
            if j == a.pick {
                ink = c.on_accent;
                s.round(r, 8.5 * k, SOLID | c.accent);
            }
            let middle = (r.x as f32 + r.w as f32 / 2.0, r.y as f32 + r.h as f32 / 2.0);
            self.word(s, &b.cased(*l).to_string(), 22.0 * k, middle, ink);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{Shape, Touch};
    use crate::config::Config;

    /// Whatever fingers do, drawing only what changed gives the same picture as drawing all of it.
    #[test]
    fn parts_add_up_to_the_whole() {
        // An iPhone, and the narrowest and the largest: an iPod touch and an iPad.
        std::thread::scope(|s| {
            for (w, h) in [(414, 896), (320, 568), (1024, 768)] {
                s.spawn(move || parts_on(w, h));
            }
        });
    }

    fn parts_on(w: i32, h: i32) {
        let (shape, unit, h) = Shape::of(w, Some(h), true);
        let (w, h) = (w * 2, h * 2);
        let mut b = Board::default();
        b.choose(&["en", "ru"].map(String::from));
        b.fit((w, h), 2.0 * unit, shape);
        let colors =
            Config { theme: "dark".into(), ..Config::default() }.colors();
        let (mut look, mut fresh) = (Look::new(colors), Look::new(colors));
        look.warm(&mut b, (w, h)).unwrap();
        fresh.warm(&mut b, (w, h)).unwrap();
        let (mut s, mut seen) = (Surface::new(w, h), Surface::new(w, h));
        let (mut now, mut out, mut n) = (1.0, vec![], 7u32);
        b.swipes = true;
        let (mut emoji, mut trails) = (0, 0);
        for step in 0..400 {
            // Not random, but no pattern either.
            n = n.wrapping_mul(1103515245).wrapping_add(12345);
            let (x, y) = ((n >> 8) % w as u32, (n >> 18) % h as u32);
            let what = [Touch::Down, Touch::Move, Touch::Move, Touch::Move, Touch::Up][step % 5];
            b.touch(what, 0, x as f32, y as f32, now, &mut out);
            now += if step % 3 == 0 { 0.5 } else { 0.05 };
            b.tick(now, &mut out);
            b.dictation = [Dictation::Off, Dictation::On, Dictation::Busy][step / 5 % 3];
            let words = ["мир", "Hello", "высокопревосходительство", "it's"].map(String::from);
            b.set_offers(&words[step / 7 % 4..]);
            trails += !b.trail().is_empty() as i32;
            for r in look.draw(&mut s, &b) {
                let r = r.clip(&s.bounds());
                for y in r.y..r.y + r.h {
                    let at = (y * w + r.x) as usize..(y * w + r.x + r.w) as usize;
                    seen.px[at.clone()].copy_from_slice(&s.px[at]);
                }
            }
            let mut all = Surface::new(w, h);
            fresh.forget();
            fresh.draw(&mut all, &b);
            assert!(s.px == all.px, "drawn, step {step}");
            assert!(seen.px == all.px, "said to be changed, step {step}");
            emoji += (b.page >= EMOJI) as i32;
        }
        assert!(emoji > 20 && trails > 20, "{emoji} {trails}");
    }
}
