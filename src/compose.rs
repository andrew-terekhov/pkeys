// SPDX-License-Identifier: AGPL-3.0-or-later
//! What is written before the cursor, as far as it can be known, and what to send to change it. Apps get keys only,
//! so a word is replaced by as many Backs as it takes, which works everywhere.
//!
//! After a word that was swiped or chosen a space is owed: it is written when another word follows, and not when a
//! comma does, or nothing.

use crate::keymap;
use pkeys_words::in_word;

/// What is written into, as far as the app says.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Field {
    /// The app says nothing. It may be anything, a password too, so nothing is learned from it.
    #[default]
    Unknown,
    Text,
    /// A web address or one of mail: no spaces by themselves.
    Address,
    /// Commands, and passwords that nobody tells from them.
    Terminal,
    /// A password or a number: no words at all.
    Secret,
}

impl Field {
    /// From the hint and the purpose of text input version 3.
    pub fn of(hint: u32, purpose: u32) -> Field {
        const HIDDEN: u32 = 0x40 | 0x80;
        match purpose {
            _ if hint & HIDDEN != 0 => Field::Secret,
            0 | 1 | 7 => Field::Text,
            5 | 6 => Field::Address,
            13 => Field::Terminal,
            _ => Field::Secret,
        }
    }
    pub fn takes_words(self) -> bool {
        self != Field::Secret
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Out {
    Char(char),
    Back,
}

/// An app needs a moment to say what came of a key. After this many seconds without one, what it said last is right.
const LAG: f64 = 0.5;
/// So much of the text is remembered, in letters.
const MOST: usize = 64;

#[derive(Default)]
pub struct Compose {
    field: Field,
    /// What stands before the cursor, or the end of it; None when that isn't known.
    before: Option<String>,
    /// That was known before the last character too.
    sure: bool,
    /// The cursor is inside of a word.
    inside: bool,
    /// The last word as it was swiped, with the space before it if that came with it.
    swiped: Option<String>,
    /// What else it could be.
    others: Vec<String>,
    owed: bool,
    /// The space before the letter that was written last was one that had been owed.
    paid: bool,
    /// The word before the cursor was among `done` already.
    counted: bool,
    /// What the app said last, and when.
    heard: Option<(String, f64)>,
    /// When something was last sent.
    last: f64,
    /// The app has told of some text in this field, so when it tells of none there is none.
    tells: bool,
    /// The person wants no offers for this word.
    hidden: bool,
    /// Sentences start with a capital.
    pub capitals: bool,
    /// Words that are finished, for whoever learns them.
    pub done: Vec<String>,
}

fn capital(w: &str) -> String {
    let mut c = w.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

/// As Shift would write it: 1 is for one letter, 2 for all.
fn cased(w: &str, shift: u8) -> String {
    match shift {
        0 => w.into(),
        1 => capital(w),
        _ => w.to_uppercase(),
    }
}

/// The word that this ends with.
fn word(text: &str) -> &str {
    let start = text.char_indices().rev().take_while(|c| in_word(c.1)).last().map_or(text.len(), |c| c.0);
    if text[..start].ends_with(|c: char| c.is_numeric() || c == '_') {
        return "";
    }
    text[start..].trim_start_matches(|c: char| !c.is_alphabetic())
}

/// Whether a sentence starts behind this, which is all there is or the end of it.
fn starts(text: &str) -> bool {
    let text = text.trim_end_matches(['«', '„', '“', '"', '(', '¿', '¡']);
    let end = text.trim_end();
    if text.is_empty() || text[end.len()..].contains('\n') {
        return true;
    }
    if end.len() == text.len() {
        return false;
    }
    let end = end.trim_end_matches(['»', '”', '"', ')', '\'']);
    let Some(rest) = end.strip_suffix('.') else { return end.ends_with(['!', '?']) };
    // "т. д.", "e.g." and initials end no sentence, and three dots may not.
    let letters = rest.chars().rev().take_while(|c| c.is_alphabetic()).count();
    letters != 1 && !rest.ends_with('.')
}

/// What makes one text of the other, where the cursor is behind it.
fn change(old: &str, new: &str, out: &mut Vec<Out>) {
    let same = old.chars().zip(new.chars()).take_while(|(a, b)| a == b).count();
    out.extend(old.chars().skip(same).map(|_| Out::Back));
    out.extend(new.chars().skip(same).map(Out::Char));
}

impl Compose {
    pub fn field(&self) -> Field {
        self.field
    }

    /// What should stand before this character, which was written last. None when that isn't known.
    pub fn before(&self, c: char) -> Option<String> {
        self.before.as_ref().and_then(|b| b.strip_suffix(c)).filter(|_| self.sure).map(String::from)
    }

    /// The field is empty before the cursor, as far as was sent and by the app's own word.
    pub fn nothing(&self) -> bool {
        self.before.as_deref() == Some("") && self.heard.as_ref().is_some_and(|h| h.0.is_empty())
    }

    /// Whether the app has said since then that this stands before the cursor, or anything at all if that isn't known.
    /// Of an app that never says anything nothing can be expected.
    pub fn shows(&self, since: f64, want: Option<&str>) -> bool {
        let Some((heard, at)) = &self.heard else { return true };
        // After Enter and Tab only the end is known, and of a long text only the end is kept.
        let end = |w: &str| w.starts_with(['\n', ' ']) || heard.chars().count() >= MOST;
        *at > since && want.is_none_or(|w| heard == w || !w.is_empty() && end(w) && heard.ends_with(w))
    }

    /// Another field, with nothing known of it but its kind.
    pub fn enter(&mut self, field: Field) {
        *self = Compose { field, before: Some(String::new()), ..Compose::default() };
    }

    /// The app said more of the same field.
    pub fn kind(&mut self, field: Field) {
        self.field = field;
    }

    /// The word before the cursor, when it is being typed.
    pub fn typing(&self) -> &str {
        match &self.before {
            Some(b) if !self.inside && !self.owed && self.swiped.is_none() && self.field.takes_words() => word(b),
            _ => "",
        }
    }

    /// What else the word could be that was swiped last.
    pub fn others(&self) -> &[String] {
        &self.others
    }

    /// Whether offers are wanted here. In a terminal Tab and the arrows are, in the middle of a word too.
    pub fn offers(&self) -> bool {
        self.field != Field::Terminal && !self.hidden
    }

    /// No offers until the next word.
    pub fn hide(&mut self) {
        self.others.clear();
        self.hidden = true;
    }

    /// Whether the next letter starts a sentence, where people write some.
    pub fn sentence(&self) -> bool {
        self.capitals && self.field == Field::Text && !self.inside && self.before.as_deref().is_some_and(starts)
    }

    /// The same words, written like what is typed.
    pub fn like_typed(&self, words: Vec<String>) -> Vec<String> {
        let typed = self.typing();
        let mut letters = typed.chars().filter(|c| c.is_alphabetic());
        let first = letters.next().is_some_and(char::is_uppercase);
        let all = first && typed.chars().count() > 1 && letters.all(char::is_uppercase);
        words.iter().map(|w| cased(w, first as u8 + all as u8)).collect()
    }

    /// The person did something else in the app: the cursor may be anywhere, unless the app says where.
    pub fn moved(&mut self) {
        if self.heard.is_none() {
            self.lost();
        }
    }

    fn lost(&mut self) {
        self.before = None;
        self.hidden = false;
        self.leave();
    }

    fn leave(&mut self) {
        (self.owed, self.swiped) = (false, None);
        self.others.clear();
    }

    /// The app says what stands around the cursor. None while something is chosen, since that goes with the next key.
    pub fn heard(&mut self, around: Option<(&str, &str)>, now: f64) {
        let Some((before, after)) = around else {
            self.heard = None;
            return self.lost();
        };
        self.inside = after.starts_with(in_word);
        let skip = before.chars().count().saturating_sub(MOST);
        self.heard = Some((before.chars().skip(skip).collect(), now));
        self.tells |= !before.is_empty();
        if self.before.is_none() || now - self.last > LAG {
            self.believe();
        }
    }

    fn believe(&mut self) {
        let Some((heard, _)) = &self.heard else { return };
        // Only the ends are compared, and the longer one stays: either may know more.
        match &self.before {
            Some(b) if heard.ends_with(b.as_str()) => self.before = Some(heard.clone()),
            Some(b) if !heard.is_empty() && b.ends_with(heard) => {}
            // It never says anything.
            Some(_) if heard.is_empty() && !self.tells => {}
            _ => {
                self.before = Some(heard.clone());
                self.leave();
            }
        }
    }

    /// Something is about to be sent.
    fn settle(&mut self, now: f64) {
        if now - self.last > LAG && self.heard.as_ref().is_some_and(|h| h.1 > self.last) {
            self.believe();
        }
        self.last = now;
    }

    fn finish(&mut self) {
        if self.field == Field::Text && !self.inside && !std::mem::replace(&mut self.counted, true) {
            let w = self.before.as_deref().map(word).unwrap_or_default();
            if !w.is_empty() {
                self.done.push(w.into());
            }
        }
    }

    fn put(&mut self, text: &str) {
        self.counted = false;
        if let Some(b) = &mut self.before {
            b.push_str(text);
            let much = b.chars().count().saturating_sub(MOST);
            if much > 0 {
                *b = b.chars().skip(much).collect();
            }
        }
    }

    fn take(&mut self, letters: usize) {
        self.counted = false;
        if let Some(b) = &mut self.before {
            let keep = b.chars().count().saturating_sub(letters);
            b.truncate(b.char_indices().nth(keep).map_or(b.len(), |c| c.0));
        }
    }

    pub fn write(&mut self, c: char, now: f64, out: &mut Vec<Out>) {
        self.settle(now);
        if !in_word(c) || self.owed {
            self.finish();
            self.hidden = false;
        }
        self.paid = self.owed && (c.is_alphanumeric() || matches!(c, '(' | '«' | '„' | '“' | '#'));
        if self.paid {
            out.push(Out::Char(' '));
            self.put(" ");
        }
        self.leave();
        out.push(Out::Char(c));
        self.sure = self.before.is_some();
        if self.before.is_none() && !in_word(c) {
            self.before = Some(String::new());
        }
        self.put(c.encode_utf8(&mut [0; 4]));
    }

    pub fn back(&mut self, now: f64, out: &mut Vec<Out>) {
        self.settle(now);
        let swiped = self.swiped.take();
        self.leave();
        let much = swiped.as_ref().map_or(1, |s| s.chars().count());
        // The word is gone, but not that one belongs there.
        self.owed = swiped.is_some_and(|s| s.starts_with(' '));
        self.take(much);
        self.counted = self.owed;
        self.hidden &= !self.typing().is_empty();
        out.extend((0..much).map(|_| Out::Back));
    }

    /// Another key was sent, by its code.
    pub fn key(&mut self, code: u32, now: f64) {
        self.settle(now);
        match code {
            keymap::ENTER | keymap::TAB | keymap::ESC => {
                if code != keymap::ESC {
                    self.finish();
                }
                self.leave();
                self.hidden = false;
                // After Esc or Tab a word may start, but nobody knows that a sentence does.
                self.before = Some(if code == keymap::ENTER { "\n" } else { " " }.into());
            }
            _ => self.lost(),
        }
    }

    /// Something was sent whose effect nobody knows, like a letter with Ctrl.
    pub fn unknown(&mut self, now: f64) {
        self.last = now;
        self.lost();
    }

    /// A finger wrote one of these words in one go, the likeliest first. `sent` is the letter that it started on, if
    /// that was written already.
    pub fn swipe(&mut self, words: &[String], shift: u8, sent: Option<char>, now: f64, out: &mut Vec<Out>) {
        self.settle(now);
        let Some(first) = words.first() else { return };
        let letter = sent.map(String::from).unwrap_or_default();
        self.take(letter.chars().count());
        self.finish();
        let follows = |c: char| c.is_alphanumeric() || ".,!?:;)]}»”…%".contains(c);
        let space = self.field != Field::Address && self.before.as_ref().is_some_and(|b| b.ends_with(follows));
        // Shift wasn't on yet: that a space comes was only known now.
        let shift = if space && shift == 0 && self.capitals && self.field == Field::Text {
            starts(&(self.before.clone().unwrap_or_default() + " ")) as u8
        } else {
            shift
        };
        let new = if space { " " } else { "" }.to_string() + &cased(first, shift);
        self.hidden = false;
        change(&letter, &new, out);
        self.put(&new);
        // That space goes with the word too.
        let new = if self.paid && sent.is_some() { format!(" {new}") } else { new };
        self.others = words[1..].iter().map(|w| cased(w, shift)).collect();
        self.swiped = Some(new);
        self.owed = self.field != Field::Address;
    }

    /// One of the offers was chosen, instead of what was typed or swiped.
    pub fn choose(&mut self, offer: &str, now: f64, out: &mut Vec<Out>) {
        self.settle(now);
        let (old, new) = match &self.swiped {
            Some(s) => (s.clone(), s[..s.len() - s.trim_start().len()].to_string() + offer),
            None => (self.typing().to_string(), offer.to_string()),
        };
        if old.is_empty() {
            return; // the app has said meanwhile that the cursor is elsewhere
        }
        change(&old, &new, out);
        self.take(old.chars().count());
        self.put(&new);
        // It is decided: Esc and the arrows have their place back.
        self.others.clear();
        self.hidden = true;
        self.swiped = self.swiped.is_some().then_some(new);
        self.owed = self.field != Field::Address;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_app_shows_what_a_key_did() {
        let mut c = Compose::default();
        c.enter(Field::Text);
        c.write('😀', 1.0, &mut vec![]);
        assert_eq!(c.before('😀').as_deref(), Some(""));
        assert!(c.shows(1.0, Some("x")), "it never said anything");
        c.heard(Some(("a😀", "")), 1.1);
        assert!(!c.shows(1.2, Some("a😀")), "that was before");
        assert!(!c.shows(1.0, Some("a")) && !c.shows(1.0, Some("")) && !c.shows(1.0, Some("😀")));
        assert!(c.shows(1.0, Some("a😀")) && c.shows(1.0, None));
        c.heard(Some(("a\n", "")), 1.3);
        assert!(c.shows(1.2, Some("\n")));
        c.unknown(2.0);
        c.write('🔥', 2.1, &mut vec![]);
        assert_eq!(c.before('🔥'), None);
    }

    /// An app that does what it is told, and the keyboard's idea of it.
    struct App(Compose, String, f64);
    impl App {
        fn new(field: Field) -> App {
            let mut a = App(Compose::default(), String::new(), 1.0);
            a.0.enter(field);
            a.0.capitals = true;
            a
        }
        fn run(&mut self, act: impl FnOnce(&mut Compose, f64, &mut Vec<Out>)) -> &mut App {
            let mut out = vec![];
            self.2 += 0.2;
            act(&mut self.0, self.2, &mut out);
            for o in out {
                match o {
                    Out::Char(c) => self.1.push(c),
                    Out::Back => drop(self.1.pop()),
                }
            }
            self
        }
        fn text(&mut self, t: &str) -> &mut App {
            for c in t.chars() {
                self.run(|a, now, out| a.write(c, now, out));
            }
            self
        }
        /// The finger starts on a letter that is written at once.
        fn swipe(&mut self, first: char, words: &str) -> &mut App {
            let words: Vec<String> = words.split(' ').map(String::from).collect();
            self.run(|a, now, out| a.write(first, now, out));
            self.run(|a, now, out| a.swipe(&words, 0, Some(first), now, out))
        }
        fn choose(&mut self, w: &str) -> &mut App {
            self.run(|a, now, out| a.choose(w, now, out))
        }
        fn back(&mut self) -> &mut App {
            self.run(|a, now, out| a.back(now, out))
        }
        fn is(&mut self, want: &str) -> &mut App {
            assert_eq!(self.1, want);
            let known = self.0.before.as_deref().unwrap_or_default();
            assert!(want.ends_with(known), "it thinks {known:?}");
            self
        }
    }

    #[test]
    fn a_space_comes_when_a_word_follows() {
        let mut a = App::new(Field::Text);
        a.swipe('п', "привет прием").is("привет").swipe('м', "мир").is("привет мир").text(",").is("привет мир,");
        a.swipe('к', "как").is("привет мир, как").text(" ").swipe('д', "дела").is("привет мир, как дела");
        a.text("ну").is("привет мир, как дела ну");
        assert_eq!(a.0.done, ["привет", "мир", "как", "дела"]);
        let mut a = App::new(Field::Text);
        a.text("прив")
            .choose("привет")
            .is("привет")
            .text("и")
            .is("привет и")
            .text(" (")
            .swipe('о', "он")
            .is("привет и (он");
        let mut a = App::new(Field::Address);
        a.text("exam").choose("example").text(".com").is("example.com");
    }

    #[test]
    fn the_wrong_first_letter_goes() {
        let mut a = App::new(Field::Text);
        a.text("the ").swipe('s', "apple").is("the apple").swipe('h', "just").is("the apple just");
        // Letters typed before it are a word of their own.
        a.text(" he").swipe('l', "look").is("the apple just he look");
    }

    #[test]
    fn a_swiped_word_is_replaced_or_goes_at_once() {
        let mut a = App::new(Field::Text);
        a.text("the ").swipe('t', "then them they");
        assert_eq!(a.0.others(), ["them", "they"]);
        a.choose("them").is("the them");
        assert!(a.0.others().is_empty(), "it is decided");
        a.back()
            .is("the ")
            .swipe('t', "then them")
            .is("the then")
            .swipe('m', "man")
            .is("the then man")
            .back()
            .is("the then");
        a.swipe('w', "we").is("the then we");
        assert_eq!(a.0.done, ["the", "then"], "each once");
        a.text(" ").back().is("the then we").back().is("the then w");
        assert!(
            a.0.done.contains(&"then".into())
                && !a.0.done.contains(&"them".into())
                && !a.0.done.contains(&"man".into())
        );
    }

    #[test]
    fn capitals_as_typed() {
        let mut a = App::new(Field::Text);
        let offer = |a: &App| a.0.like_typed(vec!["привет".into(), "McDonald".into()]);
        assert_eq!(offer(a.text("пр")), ["привет", "McDonald"]);
        assert_eq!(offer(a.text(" П")), ["Привет", "McDonald"]);
        assert_eq!(offer(a.text("Р")), ["ПРИВЕТ", "MCDONALD"]);
        a.text("ив").choose("Привет").is("пр Привет");
        a.run(|a, now, out| a.swipe(&["мир".into(), "миг".into()], 1, None, now, out)).is("пр Привет Мир");
        assert_eq!(a.0.others(), ["Миг"]);
    }

    #[test]
    fn what_isnt_known_isnt_touched() {
        let mut a = App::new(Field::Text);
        assert_eq!(a.text("hel").0.typing(), "hel");
        a.0.moved();
        assert_eq!(a.text("lo").0.typing(), "", "the app says nothing, and the cursor may be anywhere");
        assert_eq!(a.text(" wor").0.typing(), "wor");
        assert_eq!(App::new(Field::Secret).text("pass").0.typing(), "");
        assert_eq!(App::new(Field::Text).text("x2go").0.typing(), "", "no word follows a number");
        for f in [Field::Unknown, Field::Terminal, Field::Secret, Field::Address] {
            assert!(App::new(f).text("secret words ").0.done.is_empty(), "{f:?}");
        }
    }

    #[test]
    fn the_app_knows_better_once_it_had_time() {
        let mut a = App::new(Field::Text);
        a.text("hello");
        let now = a.2;
        // It is behind.
        a.0.heard(Some(("hel", "")), now + 0.01);
        assert_eq!(a.0.typing(), "hello");
        a.0.heard(Some(("hello", "")), now + 0.02);
        a.2 += 2.0;
        a.text("s");
        assert_eq!(a.0.typing(), "hellos");
        // The cursor went elsewhere.
        a.0.heard(Some(("some tex", "")), a.2 + 1.0);
        a.0.moved();
        assert_eq!(a.0.typing(), "tex");
        a.0.heard(Some(("some te", "xt")), a.2 + 1.1);
        assert_eq!(a.0.typing(), "", "inside of a word");
        a.0.heard(None, a.2 + 1.2);
        assert_eq!(a.0.typing(), "", "something is chosen");
        a.0.heard(Some(("", "")), a.2 + 1.3);
        a.2 += 2.0;
        assert_eq!(a.text("t").0.typing(), "t");
    }

    #[test]
    fn where_a_sentence_starts() {
        for t in ["", "Hi. ", "Hi! ", "Да?  ", "«", "Hi. (", "он ушёл.» ", "one\n", "one\n  ", "In 2026. "] {
            assert!(starts(t), "{t:?}");
        }
        for t in ["Hi", "Hi ", "Hi.", "pkeys.or", "и т. д. ", "e.g. ", "ну... ", "a, ", "a (", "a \"", " "] {
            assert!(!starts(t), "{t:?}");
        }
        let mut a = App::new(Field::Text);
        assert!(a.0.sentence() && !a.text("Hi").0.sentence() && a.text("! ").0.sentence());
        assert!(!a.text("x").0.sentence() && a.back().0.sentence());
        a.0.key(keymap::TAB, a.2);
        assert!(!a.0.sentence());
        a.0.key(keymap::ENTER, a.2);
        assert!(a.0.sentence());
        a.0.moved();
        assert!(!a.0.sentence(), "nobody knows");
        for f in [Field::Unknown, Field::Terminal, Field::Secret, Field::Address] {
            assert!(!App::new(f).0.sentence(), "{f:?}");
        }
        // The space, and with it the start, comes only with the swipe.
        let mut a = App::new(Field::Text);
        a.swipe('h', "hello").text(".").swipe('y', "you yes").is("hello. You");
        assert_eq!(a.0.others(), ["Yes"]);
        a.0.capitals = false;
        a.text(".").swipe('y', "yes").is("hello. You. yes");
    }

    #[test]
    fn an_app_that_tells_nothing_is_not_believed() {
        let mut a = App::new(Field::Text);
        a.text("hello");
        a.0.heard(Some(("", "")), a.2 + 0.1);
        a.2 += 2.0;
        assert_eq!(a.text("s").0.typing(), "hellos");
        // One that told of some text before means it: the message was sent.
        a.0.heard(Some(("hellos", "")), a.2 + 0.1);
        a.0.heard(Some(("", "")), a.2 + 1.0);
        assert!(a.0.sentence());
    }

    #[test]
    fn offers_can_be_sent_away() {
        let mut a = App::new(Field::Text);
        assert!(a.text("hel").0.offers());
        a.0.hide();
        assert!(!a.text("lo").0.offers() && a.text(" w").0.offers(), "until the next word");
        a.0.hide();
        assert!(a.back().0.offers());
        a.swipe('t', "then them");
        a.0.hide();
        assert!(a.0.others().is_empty() && a.text("m").0.offers());
        a.back().back().is("hello then");
        assert!(!App::new(Field::Terminal).0.offers());
    }

    #[test]
    fn kinds_of_fields() {
        let of = |hint, purpose| Field::of(hint, purpose);
        assert_eq!(
            [of(0, 0), of(3, 0), of(0x200, 13), of(0, 5)],
            [Field::Text, Field::Text, Field::Terminal, Field::Address]
        );
        for (hint, purpose) in [(0x40, 0), (0x80, 0), (0, 8), (0, 9), (0, 3), (0x80, 13)] {
            assert_eq!(of(hint, purpose), Field::Secret);
        }
    }
}
