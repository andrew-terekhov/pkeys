// SPDX-License-Identifier: AGPL-3.0-or-later
//! How the keys look: `draw_key` and `draw_alts` of pShell. Only keys that look different from before are drawn.

use crate::board::{Alts, Board, Key, LANGUAGES};
use pshell_kit::draw::icons;
use pshell_kit::draw::steel;
use pshell_kit::draw::surface::{Rect, Surface, color, over};
use pshell_kit::draw::text::{Text, Weight};
use pshell_kit::draw::theme::Theme;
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
    hint: Option<char>,
    pressed: bool,
    latch: u8,
    page: usize,
    language: usize,
}

pub struct Look {
    letters: HashMap<(char, u32), Glyph>,
    /// The scale that the letters are for.
    warm: f32,
    /// Only while the letters are drawn: the fonts it reads are large.
    text: Option<Text>,
    theme: Theme,
    /// What is in the picture now.
    faces: Vec<Face>,
    strip: Option<(Rect, usize)>,
}

/// A name for each glyph in the texture with the letters, from where Unicode has nothing.
fn icon(name: &str) -> char {
    match name {
        "backspace" => '\u{e000}',
        "keyboard_hide" => '\u{e001}',
        "keyboard_return" => '\u{e002}',
        "keyboard_capslock" => '\u{e003}',
        "shift" => '\u{e004}',
        "left" => '\u{e006}',
        "down" => '\u{e007}',
        "up" => '\u{e008}',
        "right" => '\u{e009}',
        _ => '\u{e005}',
    }
}

/// The kit has only some arrows, so all of them are one of those, turned.
fn arrow(name: &str, px: i32) -> Option<Surface> {
    let turn = match name {
        "left" => 0,
        "up" => 90,
        "right" => 180,
        "down" => 270,
        _ => return None,
    };
    let d = icons::path("arrow_back")?;
    let path = format!(r##"<path fill="#ffffff" transform="rotate({turn} 12 12)" d="{d}"/>"##);
    icons::svg(format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">{path}</svg>"#).as_bytes(), px)
}

impl Look {
    pub fn new() -> Look {
        let theme = Theme::new(0, true, "harpia");
        Look { letters: HashMap::new(), warm: 0.0, text: None, theme, faces: vec![], strip: None }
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
            }
        });
        self.text = None;
        self.warm = b.k;
        // SAFETY: only gives free memory back.
        unsafe { libc::malloc_trim(0) };
        Ok(())
    }

    /// The picture is a new one, with nothing in it.
    pub fn forget(&mut self) {
        self.faces.clear();
        self.strip = None;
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
        let (letter, hint) = match key {
            Key::Char(c) => (Some(b.cased(c)), b.hint(c)),
            _ => (None, None),
        };
        let latch = match key {
            Key::Shift if b.page == 0 => b.shift.on,
            Key::Ctrl => b.ctrl.on,
            Key::Alt => b.alt.on,
            _ => 0,
        };
        Face { all, key, letter, hint, pressed: b.pressed(i), latch, page: b.page, language: b.language }
    }

    /// Brings the picture up to date, and says where it changed.
    pub fn draw(&mut self, s: &mut Surface, b: &Board) -> Vec<Rect> {
        let faces: Vec<Face> = (0..b.keys.len()).map(|i| self.face(b, i)).collect();
        let strip = b.alts.as_ref().map(|a| (Self::around(a, b.k).clip(&s.bounds()), a.pick));
        let same = |(a, b): (&Face, &Face)| a.all == b.all;
        if faces.len() != self.faces.len() || !faces.iter().zip(&self.faces).all(same) {
            self.faces.clear();
            self.strip = None;
        }
        let whole = self.faces.is_empty();
        let mut out = vec![];
        if whole {
            s.clear(s.bounds(), SOLID | self.theme.surface);
            out.push(s.bounds());
        }
        let moved = strip != self.strip;
        let mut under = vec![];
        if moved {
            for (r, _) in [strip, self.strip].into_iter().flatten() {
                s.clear(r, SOLID | self.theme.surface);
                under.push(r);
            }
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
        out.extend(under);
        (self.faces, self.strip) = (faces, strip);
        if whole { vec![s.bounds()] } else { out }
    }

    fn key(&mut self, s: &mut Surface, b: &Board, f: Face) {
        let Face { all, key, pressed, latch, .. } = f;
        let k = b.k;
        let px = |v: f32| (v * k).round() as i32;
        let (gx, gy) = (px(3.0).min(all.w / 12), px(4.0));
        let r = Rect::new(all.x + gx, all.y + gy, all.w - 2 * gx, all.h - 2 * gy);
        let plain = matches!(key, Key::Char(_));
        // The row above the letters is lower, and so is what is on it.
        let small = all.h < b.keys.last().map_or(0, |l| l.0.h);
        // Letters are a little brighter than the keys beside them, and what is on is bright steel.
        let bright = key == Key::Enter || latch > 0 || pressed && plain;
        let (text, dim, dark) = (self.theme.text, self.theme.text_dim, self.theme.dark);
        let ink = if bright { self.theme.on_primary } else { text };
        let radius = (9.0 * k).min(r.h as f32 / 2.0);
        let under = SOLID | self.theme.surface;
        s.clear(all, under);
        if bright {
            steel::lit(s, r, [radius; 4], &self.theme, k);
        } else {
            let face = match (plain, dark) {
                (true, true) => color(0xdeeaf6, 0.20),
                (false, true) => color(0xdeeaf6, if pressed { 0.22 } else { 0.09 }),
                (true, false) => color(0xffffff, 0.94),
                (false, false) => color(0xffffff, if pressed { 0.94 } else { 0.40 }),
            };
            // Its lower edge is in the dark, as a real one's.
            let low = Rect::new(r.x, r.y + px(1.2).max(1), r.w, r.h);
            s.round(low, radius, color(0, if dark { 0.42 } else { 0.22 }));
            s.round(r, radius, over(face, under));
        }
        let middle = (r.x as f32 + r.w as f32 / 2.0, r.y as f32 + r.h as f32 / 2.0);
        let one;
        let (word, glyph) = match key {
            Key::Char(' ') => (LANGUAGES[b.language].name, ""),
            Key::Char(c) => {
                one = f.letter.unwrap_or(c).to_string();
                (one.as_str(), "")
            }
            Key::Symbols => (if b.page == 0 { "?123" } else { "ABC" }, ""),
            Key::Shift if b.page == 0 => ("", if b.shift.on == 2 { "keyboard_capslock" } else { "shift" }),
            Key::Shift => (if b.page == 1 { "=\\<" } else { "?123" }, ""),
            Key::Back => ("", "backspace"),
            Key::Hide => ("", "keyboard_hide"),
            Key::Globe => ("", "language"),
            Key::Enter => ("", "keyboard_return"),
            Key::Esc => ("Esc", ""),
            Key::Tab => ("Tab", ""),
            Key::Ctrl => ("Ctrl", ""),
            Key::Alt => ("Alt", ""),
            Key::Left => ("", "left"),
            Key::Down => ("", "down"),
            Key::Up => ("", "up"),
            Key::Right => ("", "right"),
        };
        if !glyph.is_empty() {
            let size = (if small { 18.0 } else { 22.0 } * k) as i32;
            let l = self.letters.entry((icon(glyph), size as u32)).or_insert_with(|| {
                let p = arrow(glyph, size).unwrap_or_else(|| icons::glyph(glyph, size, 0xffffff));
                Glyph::new(&p, 0, 0, size as f32)
            });
            return l.draw(s, r.x + (r.w - size) / 2, r.y + (r.h - size) / 2, SOLID | ink);
        }
        if key == Key::Char(' ') {
            let ink = if bright { ink } else { dim };
            return self.word(s, word, 13.0 * k, middle, ink);
        }
        if !plain {
            if small && latch == 2 {
                // Until it is pressed again.
                let line = Rect::new(r.x + r.w / 2 - px(9.0), r.y + r.h - px(5.0), px(18.0), px(2.0));
                s.round(line, k, SOLID | ink);
            }
            return self.word(s, word, if small { 14.0 } else { 15.0 } * k, middle, ink);
        }
        if let Some(n) = f.hint {
            let small = 10.0 * k;
            let l = self.letter(n, small);
            let x = (r.x + r.w) as f32 - l.wide - 5.0 * k;
            let y = r.y as f32 + small + 2.0 * k;
            l.draw(s, x.round() as i32, y.round() as i32, SOLID | if bright { ink } else { dim });
        }
        // Pressed, the letter grows, so that it shows past the thumb. Drawn now, it is there when that happens.
        let (small, large) = (22.5 * k, 27.0 * k);
        self.letter(word.chars().next().unwrap_or(' '), large);
        self.word(s, word, if pressed { large } else { small }, middle, ink);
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
        let t = &self.theme;
        let face = if t.dark { t.container_highest } else { t.plate };
        steel::plate(s, Self::around(a, k), [12.0 * k; 4], face, t, k);
        for (j, (r, c)) in a.boxes.iter().zip(&a.list).enumerate() {
            let r = Rect::new(r.x + pad, r.y + pad, r.w - 2 * pad, r.h - 2 * pad);
            let mut ink = self.theme.text;
            if j == a.pick {
                ink = self.theme.on_primary;
                steel::lit(s, r, [9.0 * k; 4], &self.theme, k);
            }
            let middle = (r.x as f32 + r.w as f32 / 2.0, r.y as f32 + r.h as f32 / 2.0);
            self.word(s, &b.cased(*c).to_string(), 22.0 * k, middle, ink);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Touch;

    /// Whatever fingers do, drawing only what changed gives the same picture as drawing all of it.
    #[test]
    fn parts_add_up_to_the_whole() {
        let (w, h) = (828, 576);
        let mut b = Board::default();
        b.fit((w, h), 2.0, (38.0, 4.0, 20.0));
        let (mut look, mut fresh) = (Look::new(), Look::new());
        look.warm(&mut b, (w, h)).unwrap();
        fresh.warm(&mut b, (w, h)).unwrap();
        let (mut s, mut seen) = (Surface::new(w, h), Surface::new(w, h));
        let (mut now, mut out, mut n) = (1.0, vec![], 7u32);
        for step in 0..400 {
            // Not random, but no pattern either.
            n = n.wrapping_mul(1103515245).wrapping_add(12345);
            let (x, y) = ((n >> 8) % w as u32, (n >> 18) % h as u32);
            let what = [Touch::Down, Touch::Move, Touch::Up][step % 3];
            b.touch(what, 0, x as f32, y as f32, now, &mut out);
            now += if step % 2 == 0 { 0.5 } else { 0.05 };
            b.tick(now, &mut out);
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
        }
    }
}
