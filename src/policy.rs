// SPDX-License-Identifier: AGPL-3.0-or-later
//! When the keyboard comes and goes by itself.
//!
//! The labwc of Orchard tells what happens, a line for each: a text field gets the focus or loses it, a finger goes
//! down on the window in front. Here it only ever opens after a finger, or in a window that comes back with it. Put
//! away, it stays away until a field is tapped.

/// How long a touch explains what happens after it, in seconds.
const TOUCH: f64 = 0.6;
/// Longer, or further, is no tap.
const TAP: (u32, u32) = (350, 12);
/// Another field may take the focus right after one lost it.
const HIDE: f64 = 0.25;
/// Old text inputs can't tell a tap on the field from one beside it. Beside it, most apps let go of the field; this
/// long they have for that.
const BESIDE: f64 = 0.2;
const WINDOWS: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do {
    Show,
    Hide,
    /// The same, together with the window it is up in: the compositor moves that one, and shows the keys as a part of it.
    Come,
    Go,
}

#[derive(Default)]
pub struct Policy {
    /// The version of the text input in focus; 0 is none.
    field: u32,
    window: u32,
    /// The window of the next field.
    next: u32,
    /// Until when a touch counts.
    touched: f64,
    field_at_press: u32,
    field_since: f64,
    show_at: Option<f64>,
    hide_at: Option<f64>,
    /// The app asked for that, though its field still has the focus.
    asked: bool,
    /// It was opened here and not by the person, so it goes with the field.
    ours: bool,
    overview: bool,
    /// Panels over the app that keep it as it is.
    holds: u32,
    /// Off: there is a real keyboard, or the person turned it off.
    off: bool,
    keyboards: u32,
    /// Windows without the focus, and whether it was up in them. The last one lost it last.
    windows: Vec<(u32, bool)>,
}

impl Policy {
    fn open(&mut self, up: bool) -> Option<Do> {
        (self.show_at, self.hide_at, self.asked, self.touched) = (None, None, false, 0.0);
        if self.off || up {
            return None;
        }
        self.ours = true;
        Some(Do::Show)
    }

    fn close(&mut self, up: bool) -> Option<Do> {
        (self.show_at, self.hide_at, self.asked) = (None, None, false);
        (std::mem::take(&mut self.ours) && up).then_some(Do::Hide)
    }

    fn leave(&mut self, up: bool) {
        self.windows.retain(|w| w.0 != self.window);
        if self.window > 0 {
            self.windows.push((self.window, up));
        }
        if self.windows.len() > WINDOWS {
            self.windows.remove(0);
        }
    }

    /// `up` is whether it can be seen, or is on its way there.
    pub fn fact(&mut self, line: &str, up: bool, now: f64) -> Option<Do> {
        let mut words = line.split_whitespace();
        let what = words.next()?;
        let mut number = || words.next().and_then(|w| w.parse::<u32>().ok());
        match what {
            "window" => self.next = number()?,
            "field" if line.ends_with("off") => {
                self.leave(up);
                (self.window, self.field, self.show_at) = (0, 0, None);
                if self.ours && self.holds == 0 && !self.overview {
                    (self.hide_at, self.asked) = (Some(now + HIDE), false);
                }
            }
            "field" => {
                let version = line.rsplit(' ').next()?.parse().ok()?;
                if self.field > 0 && self.window != self.next {
                    self.leave(up);
                }
                if self.field == 0 {
                    self.field_since = now;
                }
                (self.field, self.window, self.hide_at, self.asked) = (version, self.next, None, false);
                let touched = now < self.touched;
                let was = self.windows.iter().find(|w| w.0 == self.window && w.0 > 0).map(|w| w.1);
                match was {
                    // A newer one asks by itself where the finger was on the field.
                    Some(open) if version > 1 || !touched => {
                        return if open { self.open(up).map(|_| Do::Come) } else { self.close(up) };
                    }
                    _ if touched => return self.open(up),
                    _ => {}
                }
            }
            "show" if now < self.touched => {
                self.off &= self.field_at_press == 0;
                return self.open(up);
            }
            // Just after another field took the focus this is about the one before.
            "hide" if self.ours && !self.overview && !(self.field > 0 && now - self.field_since < HIDE) => {
                (self.hide_at, self.asked) = (Some(now + HIDE), true);
            }
            "press" => (self.touched, self.field_at_press) = (now + TOUCH, self.field),
            "release" => {
                let (long, far) = (number()?, number()?);
                let tap = long <= TAP.0 && far <= TAP.1;
                self.touched = if tap { now + TOUCH } else { 0.0 };
                if tap && self.field == 1 && self.field_at_press == 1 && !up && !self.off {
                    self.show_at = Some(now + BESIDE);
                }
            }
            "key" if self.keyboards > 0 => {
                self.off = true;
                self.touched = 0.0;
                self.close(up);
                return up.then_some(Do::Hide);
            }
            "keyboards" => {
                self.keyboards = number()?;
                self.off &= self.keyboards > 0;
            }
            "overview" => {
                self.overview = number()? > 0;
                (self.hide_at, self.asked) = (None, false);
                if !self.overview {
                    self.touched = 0.0;
                    if self.ours && self.holds == 0 && self.field == 0 {
                        self.hide_at = Some(now + HIDE);
                    }
                }
            }
            // A window is moved by its frame: the focus it gets isn't about its field.
            "frame" => self.touched = 0.0,
            // The window it was up in is in front again.
            "restore" => return self.open(up).map(|_| Do::Come),
            "home" => {
                self.overview = false;
                self.close(up);
                return up.then_some(Do::Go);
            }
            _ => {}
        }
        None
    }

    /// What the person, or a panel of the desktop, asks for, in the words of `omarchy-keyboard`.
    pub fn person(&mut self, what: &str, up: bool, now: f64) -> Option<Do> {
        match what {
            "hold" => {
                self.holds += 1;
                self.hide_at = None;
            }
            "release" => {
                self.holds = self.holds.saturating_sub(1);
                if self.holds == 0 && self.ours && self.field == 0 {
                    self.hide_at = Some(now + HIDE);
                }
            }
            "quiet" => self.touched = 0.0,
            "show" => {
                self.close(up);
                self.off = false;
                return (!up).then_some(Do::Show);
            }
            "hide" | "disable" => {
                self.close(up);
                self.off |= what == "disable";
                return up.then_some(Do::Hide);
            }
            _ => {}
        }
        None
    }

    /// When something is due without anything happening.
    pub fn next(&self) -> Option<f64> {
        self.show_at.into_iter().chain(self.hide_at).min_by(f64::total_cmp)
    }

    pub fn tick(&mut self, up: bool, now: f64) -> Option<Do> {
        if self.show_at.is_some_and(|t| now >= t) {
            return self.open(up);
        }
        self.hide_at.take_if(|t| now >= *t)?;
        if self.asked || self.field == 0 { self.close(up) } else { None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Desk(Policy, bool, f64);
    impl Desk {
        fn done(&mut self, d: Option<Do>) {
            if let Some(d) = d {
                self.1 = matches!(d, Do::Show | Do::Come);
            }
        }
        /// Lines, or numbers of milliseconds that pass, or what the person asks after a `!`.
        fn go(&mut self, all: &str) -> bool {
            for l in all.split(", ") {
                if let Ok(ms) = l.parse::<u32>() {
                    for _ in 0..ms / 10 {
                        self.2 += 0.01;
                        let d = self.0.tick(self.1, self.2);
                        self.done(d);
                    }
                    continue;
                }
                let d = match l.strip_prefix('!') {
                    Some(w) => self.0.person(w, self.1, self.2),
                    None => self.0.fact(l, self.1, self.2),
                };
                self.done(d);
            }
            self.1
        }
    }
    const TAP: &str = "press, 60, release 60 1";

    #[test]
    fn it_opens_after_a_finger_and_not_by_itself() {
        let mut d = Desk::default();
        assert!(!d.go("window 1, field on 1, 1000"), "an app chose its own field");
        assert!(!d.go("show, 500"));
        assert!(!d.go("press, 500, release 500 90, 500"), "scrolling");
        assert!(d.go(&format!("{TAP}, 300")), "a tap on the field");
        assert!(d.go("field off, 100, field on 1, 1000"), "to the next field");
        assert!(!d.go("field off, 500"));
        for version in [1, 2] {
            let mut d = Desk::default();
            assert!(d.go(&format!("{TAP}, 20, window 1, field on {version}")));
        }
    }

    #[test]
    fn with_its_window_it_comes_and_goes_at_once() {
        let mut p = Policy::default();
        let mut say = |up, all: &str| all.split(", ").fold(None, |_, l| p.fact(l, up, 1.0));
        assert_eq!(say(false, "window 1, press, release 60 1, field on 1"), Some(Do::Show), "a tap: it slides in");
        assert_eq!(say(true, "overview 1, home"), Some(Do::Go));
        assert_eq!(say(false, "field off, restore"), Some(Do::Come));
    }

    #[test]
    fn put_away_it_stays_away_until_the_field_is_tapped() {
        let mut d = Desk::default();
        d.go(&format!("window 1, {TAP}, field on 1, 900"));
        assert!(!d.go("!hide, 2000"));
        assert!(!d.go("field off, 900, field on 1, 900"));
        assert!(!d.go(&format!("{TAP}, 50, field off, 900")), "a tap beside the field");
        assert!(!d.go("field on 1, 900"));
        assert!(d.go(&format!("{TAP}, 300")));
        // The newer kind says itself that it was the field.
        let mut d = Desk::default();
        d.go(&format!("window 1, {TAP}, field on 2, 900, !hide, 900"));
        assert!(!d.go(&format!("{TAP}, 900")));
        assert!(d.go(&format!("{TAP}, show")));
        assert!(!d.go("hide, 300"));
    }

    #[test]
    fn a_window_comes_back_as_it_was() {
        let mut d = Desk::default();
        d.go(&format!("window 1, {TAP}, field on 1, 900"));
        assert!(!d.go("field off, 900"));
        assert!(d.go("field on 1"));
        // The overview keeps it, and it goes with a window that has no field.
        let mut d = Desk::default();
        d.go(&format!("window 1, {TAP}, field on 1, 900"));
        assert!(d.go("overview 1, field off, 900"));
        assert!(!d.go("overview 0, 900"));
        assert!(!d.go("restore, home"));
    }

    #[test]
    fn panels_and_real_keyboards() {
        let mut d = Desk::default();
        d.go(&format!("window 1, {TAP}, field on 1, 900"));
        assert!(d.go("!hold, field off, 900"));
        assert!(!d.go("!release, 900"));
        assert!(d.go("!show, 900, field on 2, field off, 900"), "the person's stays");
        assert!(!d.go("!disable, field on 1, press, release 50 0, 900"));
        assert!(d.go("!show"));
        assert!(d.go("key"), "volume buttons");
        assert!(!d.go("keyboards 1, key, press, release 50 0, 900"));
        assert!(d.go("keyboards 0, press, release 50 0, 900"));
    }
}
