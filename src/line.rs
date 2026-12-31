// SPDX-License-Identifier: AGPL-3.0-or-later
//! What is on its way to the app, in order. Nearly all of it is keys, and those never wait. Characters beyond U+FFFF go
//! as text by the input method where the app takes that: Chromium cuts their keysyms to 16 bits. Apps may read text and
//! keys from two queues, and a compositor drops text that crosses with news of the field, so such a character may wait
//! for the key before it, and what comes after waits until it is known to have arrived.

use crate::keymap::Stroke;
use std::collections::VecDeque;

/// How long an app may take to show what a key did, in seconds, before nobody waits for it any more.
const PATIENCE: f64 = 0.6;

#[derive(Debug, PartialEq)]
pub enum Act {
    /// A key, and what is held with it.
    Key(Stroke, u32),
    /// A Back with nothing before the cursor. The app won't have anything to show for it.
    Vain(Stroke),
    /// A character that keys may not get through, and what should stand before it, if that is known.
    Text(char, Option<String>),
}

/// Whether a character needs more than the 16 bits that some apps keep of it.
pub fn wide(c: char) -> bool {
    c as u32 > 0xFFFF
}

#[derive(Default)]
pub struct Line {
    waiting: VecDeque<Act>,
    /// The text that was sent last and the state of the field it was meant for, until the compositor has read it.
    asked: Option<(char, u32)>,
    /// When a key was sent, if nothing shows yet that the app is done with it.
    keyed: Option<f64>,
    /// Until when the first one waits for the app.
    pub until: Option<f64>,
    /// What stands in this field isn't what was expected, so whatever the app says is enough.
    loose: bool,
}

impl Line {
    pub fn add(&mut self, a: Act) {
        self.waiting.push_back(a);
    }

    pub fn idle(&self) -> bool {
        self.waiting.is_empty() && self.asked.is_none()
    }

    /// Another field, which may be of another app.
    pub fn enter(&mut self) {
        self.loose = false;
    }

    /// What can be sent now. `text` is whether the field takes text, and `shows` whether the app has shown, since that
    /// time, that this stands before the cursor.
    pub fn next(&mut self, now: f64, text: bool, shows: impl Fn(f64, Option<&str>) -> bool) -> Option<Act> {
        if self.asked.is_some() {
            return None;
        }
        let waited = self.until.take().is_some();
        if let Some(Act::Text(_, before)) = self.waiting.front()
            && text
            && let Some(keyed) = self.keyed
        {
            if !shows(keyed, before.as_deref().filter(|_| !self.loose)) {
                let until = keyed + PATIENCE;
                if now < until {
                    self.until = Some(until);
                    return None;
                }
                self.loose |= waited;
            }
            self.keyed = None;
        }
        self.waiting.pop_front()
    }

    pub fn keyed(&mut self, now: f64) {
        self.keyed = Some(now);
    }

    pub fn asked(&mut self, c: char, state: u32) {
        self.asked = Some((c, state));
    }

    /// The compositor has read the text that was meant for one state of the field. All that it said before is known by
    /// now, so if the field is in another state, the text was dropped, and goes again.
    pub fn read(&mut self, meant: u32, state: u32) {
        if let Some((c, _)) = self.asked.take_if(|a| a.1 == meant)
            && meant != state
        {
            // It has waited for the key before it already.
            self.waiting.push_front(Act::Text(c, None));
        }
    }

    /// The input method is gone, and nobody knows whether the last text arrived.
    pub fn lost(&mut self) {
        self.asked = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: Act = Act::Key(Stroke { code: 14, shift: false, group: 0 }, 0);

    fn text(c: char) -> Act {
        Act::Text(c, Some("a".into()))
    }

    #[test]
    fn only_what_is_cut_goes_as_text() {
        assert!(wide('😀') && wide('🔥'));
        assert!(!wide('❤') && !wide('⭐') && !wide('я') && !wide('\u{fe0f}'));
    }

    #[test]
    fn keys_never_wait_for_the_app() {
        let mut l = Line::default();
        l.keyed(1.0);
        l.add(KEY);
        assert_eq!(l.next(1.0, true, |_, _| false), Some(KEY));
        assert!(l.until.is_none() && l.idle());
    }

    #[test]
    fn text_waits_for_the_key_before_it() {
        let mut l = Line::default();
        l.keyed(1.0);
        l.add(text('😀'));
        l.add(KEY);
        assert_eq!(l.next(1.1, true, |_, _| false), None);
        assert_eq!(l.until, Some(1.0 + PATIENCE));
        assert_eq!(l.next(1.2, true, |since, before| since == 1.0 && before == Some("a")), Some(text('😀')));
        assert_eq!(l.until, None);
    }

    #[test]
    fn it_waits_only_for_a_key_and_not_for_ever() {
        let mut l = Line::default();
        l.keyed(1.0);
        l.add(text('😀'));
        l.add(text('😃'));
        assert_eq!(l.next(1.1, true, |_, _| false), None);
        assert_eq!(l.next(1.7, true, |_, _| false), Some(text('😀')));
        assert_eq!(l.next(1.7, true, |_, _| false), Some(text('😃')));
        // From then on anything that the app says will do.
        l.keyed(2.0);
        l.add(text('😀'));
        assert_eq!(l.next(2.0, true, |_, _| false), None);
        assert_eq!(l.next(2.1, true, |_, before| before.is_none()), Some(text('😀')));
        l.enter();
        l.keyed(3.0);
        l.add(text('😀'));
        assert_eq!(l.next(3.1, true, |_, before| before.is_none()), None);
        // By keys it goes in order anyway.
        assert_eq!(l.next(3.1, false, |_, _| false), Some(text('😀')));
    }

    #[test]
    fn dropped_text_goes_again_and_before_the_rest() {
        let mut l = Line::default();
        l.asked('😀', 7);
        l.add(KEY);
        assert_eq!(l.next(1.0, true, |_, _| true), None);
        l.read(6, 8); // that was about another one
        assert_eq!(l.next(1.0, true, |_, _| true), None);
        l.read(7, 8);
        assert_eq!(l.next(1.0, true, |_, _| true), Some(Act::Text('😀', None)));
        l.asked('😀', 8);
        l.read(8, 8);
        assert_eq!(l.next(1.0, true, |_, _| true), Some(KEY));
        assert!(l.idle());
    }
}
