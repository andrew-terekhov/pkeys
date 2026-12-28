// SPDX-License-Identifier: AGPL-3.0-or-later
//! Which key of a real keyboard writes a character. The virtual keyboard has an American and a Russian layout, so
//! that letters come from the keys they are on, and spare keys for what neither has.

/// The kernel's codes of the first key of each row, with what the row writes plain and with Shift.
const US: [(u32, &str, &str); 4] = [
    (2, "1234567890-=", "!@#$%^&*()_+"),
    (16, "qwertyuiop[]", "QWERTYUIOP{}"),
    (30, "asdfghjkl;'`", "ASDFGHJKL:\"~"),
    (43, "\\zxcvbnm,./", "|ZXCVBNM<>?"),
];
const RU: [(u32, &str, &str); 4] = [
    (16, "йцукенгшщзхъ", "ЙЦУКЕНГШЩЗХЪ"),
    (30, "фывапролджэ", "ФЫВАПРОЛДЖЭ"),
    (41, "ё", "Ё"),
    (44, "ячсмитьбю", "ЯЧСМИТЬБЮ"),
];
/// One spare key for every two of these: plain, and with Shift.
const EXTRA: &str =
    "éÉèÈêÊëËēĒýÝÿŸúÚùÙûÛüÜūŪíÍìÌîÎïÏīĪóÓòÒôÔöÖõÕøØœŒáÁàÀâÂäÄãÃåÅæÆāĀßẞśŚšŠðÐğĞłŁžŽźŹżŻçÇćĆčČñÑńŃ€£¥°§«»¿¡…–•№—";

pub const ESC: u32 = 1;
pub const BACK: u32 = 14;
pub const TAB: u32 = 15;
pub const ENTER: u32 = 28;
pub const UP: u32 = 103;
pub const LEFT: u32 = 105;
pub const RIGHT: u32 = 106;
pub const DOWN: u32 = 108;

/// What can be held with a key, as xkb counts it.
pub const SHIFT: u32 = 1;
pub const CTRL: u32 = 4;
pub const ALT: u32 = 8;

/// A key, as the kernel counts them, and what must be held with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stroke {
    pub code: u32,
    pub shift: bool,
    /// The layout: 0 is the American one, 1 the Russian one.
    pub group: u32,
}

/// The code of a spare key. Xkb counts eight higher; these have names there, and codes that X11 can still say.
fn spare(i: usize) -> u32 {
    let i = i as u32;
    if i < 44 { 139 + i } else { 200 + i - 44 }
}

pub fn stroke(c: char) -> Option<Stroke> {
    if c == ' ' {
        return Some(Stroke { code: 57, shift: false, group: 0 });
    }
    for (group, rows) in [(0, US), (1, RU)] {
        for (from, plain, shifted) in rows {
            for (row, shift) in [(plain, false), (shifted, true)] {
                if let Some(i) = row.chars().position(|r| r == c) {
                    return Some(Stroke { code: from + i as u32, shift, group });
                }
            }
        }
    }
    let i = EXTRA.chars().position(|e| e == c)?;
    Some(Stroke { code: spare(i / 2), shift: i % 2 == 1, group: 0 })
}

/// The whole of it, in the words of xkb.
pub fn text() -> String {
    let all: Vec<char> = EXTRA.chars().collect();
    let keys: String = (all.chunks(2).enumerate())
        .map(|(i, two)| {
            let names: Vec<_> = two.iter().map(|c| format!("U{:04X}", *c as u32)).collect();
            format!("key <I{}> {{ [ {} ] }};\n", spare(i) + 8, names.join(", "))
        })
        .collect();
    format!(
        "xkb_keymap {{\n\
         xkb_keycodes {{ include \"evdev+aliases(qwerty)\" }};\n\
         xkb_types {{ include \"complete\" }};\n\
         xkb_compat {{ include \"complete\" }};\n\
         xkb_symbols {{ include \"pc+us+ru:2\"\n{keys}}};\n}};\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_are_on_their_real_keys() {
        let of = |c| stroke(c).map(|s| (s.code, s.shift, s.group));
        assert_eq!(of('q'), Some((16, false, 0)));
        assert_eq!(of('Й'), Some((16, true, 1)));
        assert_eq!(of('ё'), Some((41, false, 1)));
        assert_eq!(of('ю'), Some((52, false, 1)));
        assert_eq!(of('.'), Some((52, false, 0)));
        assert_eq!(of('É'), Some((139, true, 0)));
        assert_eq!(of('😀'), None);
    }

    #[test]
    fn spare_keys_are_enough() {
        let n = EXTRA.chars().count().div_ceil(2);
        assert!(spare(n - 1) + 8 < 255, "{n}");
    }
}
