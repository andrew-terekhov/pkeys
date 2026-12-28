// SPDX-License-Identifier: AGPL-3.0-or-later
//! How the keys look: `draw_key` and `draw_alts` of pShell, as boxes for the graphics chip.

use crate::board::{Board, Key, LANGUAGES};
use crate::gpu::{Glyph, Gpu, Quad};
use pshell_kit::draw::icons;
use pshell_kit::draw::surface::{Rect, Surface, color};
use pshell_kit::draw::text::{Text, Weight};
use pshell_kit::draw::theme::Theme;

const SOLID: u32 = 0xff00_0000;

pub struct Look {
    /// Only while letters are drawn for the first time: the fonts it reads are large.
    text: Option<Text>,
    theme: Theme,
}

fn at(r: Rect) -> [f32; 4] {
    [r.x, r.y, r.w, r.h].map(|v| v as f32)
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
        Look { text: None, theme: Theme::new(0, true, "harpia") }
    }

    /// Draws every letter there is once, for the texture, and lets go of the fonts. No press waits for one later.
    pub fn warm(&mut self, g: &mut Gpu, b: &mut Board, size: (i32, i32)) -> Result<(), String> {
        if g.warm {
            return Ok(());
        }
        if self.text.is_none() {
            self.text = Some(Text::new()?);
        }
        b.each(|b| {
            self.draw(g, b, size);
            for &(_, key) in &b.keys {
                for c in b.behind(key) {
                    self.letter(g, b.cased(c), 22.0 * b.k);
                }
            }
        });
        self.text = None;
        g.warm = true;
        // SAFETY: only gives free memory back.
        unsafe { libc::malloc_trim(0) };
        Ok(())
    }

    fn letter(&mut self, g: &mut Gpu, c: char, size: f32) -> Glyph {
        g.letter(c, size, || {
            let Some(text) = &mut self.text else {
                eprintln!("a letter came late");
                return Surface::new(4, 4);
            };
            let l = text.line(c.encode_utf8(&mut [0; 4]), size, Weight::Regular, f32::MAX);
            let mut s = Surface::new(l.width.ceil() as i32 + 4, (size * 1.5).ceil() as i32);
            text.draw(&mut s, &l, 2.0, (size * 1.1).round(), 0xffff_ffff);
            s
        })
    }

    /// A word with its middle at `x`, and its line where pShell has it for this height.
    fn word(&mut self, g: &mut Gpu, out: &mut Vec<Quad>, word: &str, size: f32, (x, y): (f32, f32), ink: u32) {
        let all: Vec<Glyph> = word.chars().map(|c| self.letter(g, c, size)).collect();
        let mut left = x - all.iter().map(|l| (l.w - 4) as f32).sum::<f32>() / 2.0 - 2.0;
        for l in all {
            out.push(Quad::picture(l, left, y + size * 0.35 - (size * 1.1).round(), SOLID | ink));
            left += (l.w - 4) as f32;
        }
    }

    /// Bright steel: what is on, chosen or pressed.
    fn lit(&self, r: Rect, radius: f32, k: f32) -> Quad {
        let t = &self.theme;
        let (lit, dark) = if t.dark { (0.95, 0.30) } else { (0.42, 0.0) };
        Quad::piece(at(r), radius, t.lit.map(|c| SOLID | c), ((k * 0.75).max(1.0), lit, 0x263646, dark))
    }

    pub fn draw(&mut self, g: &mut Gpu, b: &Board, (w, h): (i32, i32)) -> Vec<Quad> {
        let mut out = vec![Quad::flat(at(Rect::new(0, 0, w, h)), 0.0, SOLID | self.theme.surface)];
        for i in 0..b.keys.len() {
            self.key(g, b, i, &mut out);
        }
        self.alts(g, b, &mut out);
        out
    }

    fn key(&mut self, g: &mut Gpu, b: &Board, i: usize, out: &mut Vec<Quad>) {
        let (all, key) = b.keys[i];
        let k = b.k;
        let px = |v: f32| (v * k).round() as i32;
        let pressed = b.pressed(i);
        let (gx, gy) = (px(3.0).min(all.w / 12), px(4.0));
        let r = Rect::new(all.x + gx, all.y + gy, all.w - 2 * gx, all.h - 2 * gy);
        let plain = matches!(key, Key::Char(_));
        let latch = match key {
            Key::Shift if b.page == 0 => b.shift.on,
            Key::Ctrl => b.ctrl.on,
            Key::Alt => b.alt.on,
            _ => 0,
        };
        let on = latch > 0;
        // The row above the letters is lower, and so is what is on it.
        let small = all.h < b.keys.last().map_or(0, |l| l.0.h);
        // Letters are a little brighter than the keys beside them, and what is on is bright steel.
        let bright = key == Key::Enter || on || pressed && plain;
        let (text, dim, dark) = (self.theme.text, self.theme.text_dim, self.theme.dark);
        let ink = if bright { self.theme.on_primary } else { text };
        let radius = (9.0 * k).min(r.h as f32 / 2.0);
        if bright {
            out.push(self.lit(r, radius, k));
        } else {
            let face = match (plain, dark) {
                (true, true) => color(0xdeeaf6, 0.20),
                (false, true) => color(0xdeeaf6, if pressed { 0.22 } else { 0.09 }),
                (true, false) => color(0xffffff, 0.94),
                (false, false) => color(0xffffff, if pressed { 0.94 } else { 0.40 }),
            };
            // Its lower edge is in the dark, as a real one's.
            let low = Rect::new(r.x, r.y + px(1.2).max(1), r.w, r.h);
            out.push(Quad::flat(at(low), radius, color(0, if dark { 0.42 } else { 0.22 })));
            out.push(Quad::flat(at(r), radius, SOLID | self.theme.surface));
            out.push(Quad::flat(at(r), radius, face));
        }
        let middle = (r.x as f32 + r.w as f32 / 2.0, r.y as f32 + r.h as f32 / 2.0);
        let one;
        let (word, glyph) = match key {
            Key::Char(' ') => (LANGUAGES[b.language].name, ""),
            Key::Char(c) => {
                one = b.cased(c).to_string();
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
            let l = g.letter(icon(glyph), size as f32, || {
                arrow(glyph, size).unwrap_or_else(|| icons::glyph(glyph, size, 0xffffff))
            });
            let (x, y) = (r.x + (r.w - l.w) / 2, r.y + (r.h - l.h) / 2);
            out.push(Quad::picture(l, x as f32, y as f32, SOLID | ink));
            return;
        }
        if key == Key::Char(' ') {
            let ink = if bright { ink } else { dim };
            return self.word(g, out, word, 13.0 * k, middle, ink);
        }
        if !plain {
            if small && latch == 2 {
                // Until it is pressed again.
                let line = Rect::new(r.x + r.w / 2 - px(9.0), r.y + r.h - px(5.0), px(18.0), px(2.0));
                out.push(Quad::flat(at(line), k, SOLID | ink));
            }
            return self.word(g, out, word, if small { 14.0 } else { 15.0 } * k, middle, ink);
        }
        if let Key::Char(c) = key
            && let Some(n) = b.hint(c)
        {
            let small = 10.0 * k;
            let l = self.letter(g, n, small);
            let x = (r.x + r.w - l.w + 2) as f32 - 4.0 * k;
            let y = r.y as f32 + small + 2.0 * k - (small * 1.1).round();
            out.push(Quad::picture(l, x, y, SOLID | if bright { ink } else { dim }));
        }
        // Pressed, the letter grows, so that it shows past the thumb. Drawn now, it is there when that happens.
        let (small, large) = (22.5 * k, 27.0 * k);
        self.letter(g, word.chars().next().unwrap_or(' '), large);
        self.word(g, out, word, if pressed { large } else { small }, middle, ink);
    }

    fn alts(&mut self, g: &mut Gpu, b: &Board, out: &mut Vec<Quad>) {
        let Some(a) = &b.alts else { return };
        let k = b.k;
        let pad = (2.0 * k).round() as i32;
        let (first, last) = (a.boxes[0], a.boxes[a.boxes.len() - 1]);
        let wide = last.x + last.w - first.x;
        let back = Rect::new(first.x - pad, first.y - pad, wide + 2 * pad, first.h + 2 * pad);
        let t = &self.theme;
        let face = SOLID | if t.dark { t.container_highest } else { t.plate };
        let rim = if t.dark { (0.24, 0xffffff, 0.07) } else { (1.0, 0x33424f, 0.20) };
        let rim = ((k * 0.75).max(1.0), rim.0, rim.1, rim.2);
        out.push(Quad::piece(at(back), 12.0 * k, [face; 3], rim));
        for (j, (r, c)) in a.boxes.iter().zip(&a.list).enumerate() {
            let r = Rect::new(r.x + pad, r.y + pad, r.w - 2 * pad, r.h - 2 * pad);
            let mut ink = self.theme.text;
            if j == a.pick {
                ink = self.theme.on_primary;
                out.push(self.lit(r, 9.0 * k, k));
            }
            let middle = (r.x as f32 + r.w as f32 / 2.0, r.y as f32 + r.h as f32 / 2.0);
            self.word(g, out, &b.cased(*c).to_string(), 22.0 * k, middle, ink);
        }
    }
}
