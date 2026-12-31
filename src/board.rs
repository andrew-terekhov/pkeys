// SPDX-License-Identifier: AGPL-3.0-or-later
//! The keys: where they are, and what fingers do to them. From `src/launcher/keys.rs` of pShell, with a Russian
//! layout. It knows nothing of the screen or of who gets what is typed.

use crate::dictation::Dictation;
use crate::{emoji, keymap};
use pkeys_words::Point;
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
    /// Starts dictation.
    Mic,
    Emoji,
    /// Another kind of emoji.
    Kind(usize),
    Esc,
    Tab,
    Ctrl,
    Alt,
    /// With the next key, or alone when it is pressed twice.
    Super,
    Left,
    Down,
    Up,
    Right,
    /// One of the words above the keys.
    Offer(usize),
    /// Takes them away.
    Clear,
}
/// How many words are offered.
pub const OFFERS: usize = 3;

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
    Dictate,
    /// One of the offers, by its place.
    Offer(usize),
    /// No offers for this word.
    Clear,
    /// A finger went over several letters: its way is in `way`. With how Shift was, and the letter it started on.
    Swipe(u8, char),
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
            // From 0 too: a Shift that came by itself goes with the first press.
            0 | 1 if now - self.at < 0.35 => 2,
            0 => 1,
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
/// For so long nothing in the row above the letters can be pressed after it has changed: the finger was on its way to
/// what was there before.
const CHANGED: f64 = 0.2;

pub struct Language {
    /// Its name in the settings.
    pub code: &'static str,
    /// What the space bar says.
    pub name: &'static str,
    /// What the key back to the letters says.
    pub abc: &'static str,
    /// The letters, and two pages with all else.
    pages: [[&'static str; 3]; 3],
    /// What comes first behind a held key in this language, before what `others` has for all.
    first: &'static [(char, &'static str)],
}
/// All there are. The first one is there when the settings name none.
pub const LANGUAGES: &[Language] = &[
    Language {
        code: "en",
        name: "EN",
        abc: "ABC",
        pages: [
            ["qwertyuiop", "asdfghjkl", "zxcvbnm"],
            ["1234567890", "-/:;()$&@\"", ".,?!'"],
            ["[]{}#%^*+=", "_\\|~<>€£¥•", ".,?!'"],
        ],
        first: &[],
    },
    Language {
        code: "ru",
        name: "РУ",
        abc: "АБВ",
        pages: [
            ["йцукенгшщзх", "фывапролджэ", "ячсмитьбю"],
            ["1234567890", "-/:;()₽&@\"", ".,?!'"],
            ["[]{}#%^*+=", "_\\|~<>$€£•", ".,?!'"],
        ],
        first: &[],
    },
    Language {
        code: "fr",
        name: "FR",
        abc: "ABC",
        pages: [
            ["azertyuiop", "qsdfghjklm", "wxcvbn'"],
            ["1234567890", "-/:;()€&@\"", ".,?!'"],
            ["[]{}#%^*+=", "_\\|~<>$£¥•", ".,?!'"],
        ],
        // As on iOS, but with ù and ô, which French needs most, before û and ö.
        first: &[
            ('a', "àâæáäãåāª"),
            ('e', "éèêëęėē"),
            ('y', "ÿ"),
            ('u', "ùûüúū"),
            ('i', "îïìíįī"),
            ('o', "ôœöòóõøōº"),
            ('.', "…·"),
            ('€', "$£¥₩₽"),
        ],
    },
    Language {
        code: "de",
        name: "DE",
        abc: "ABC",
        pages: [
            ["qwertzuiopü", "asdfghjklöä", "yxcvbnm"],
            ["1234567890", "-/:;()€&@\"", ".,?!'"],
            ["[]{}#%^*+=", "_\\|~<>$£¥•", ".,?!'"],
        ],
        first: &[
            ('e', "éèêëė"),
            ('u', "ûùúū"),
            ('i', "îïíīì"),
            ('o', "ôòóõœøō"),
            ('a', "àáâæãåā"),
            ('y', "ÿ"),
            ('"', "„“”«»"),
            ('\'', "`’‚‘‹›"),
            ('€', "$£¥₩₽"),
        ],
    },
    Language {
        code: "nl",
        name: "NL",
        abc: "ABC",
        pages: [
            ["qwertyuiop", "asdfghjkl", "zxcvbnm"],
            ["1234567890", "-/:;()€&@\"", ".,?!'"],
            ["[]{}#%^*+=", "_\\|~<>$£¥•", ".,?!'"],
        ],
        first: NL,
    },
    // Dutch as in Belgium, on the keys of French.
    Language {
        code: "nl-be",
        name: "NL",
        abc: "ABC",
        pages: [
            ["azertyuiop", "qsdfghjklm", "wxcvbn'"],
            ["1234567890", "-/:;()€&@\"", ".,?!'"],
            ["[]{}#%^*+=", "_\\|~<>$£¥•", ".,?!'"],
        ],
        first: NL,
    },
];
/// Dutch needs ë, ï, ö and ü right after the acute ones.
const NL: &[(char, &str)] = &[
    ('e', "éëèêęėē"),
    ('i', "íïîìįī"),
    ('o', "óöôòœõøō"),
    ('u', "úüûùū"),
    ('a', "áäàâæãåā"),
    ('y', "ÿ"),
    ('€', "$£¥₩₽"),
];
/// The page with the first kind of emoji; the others come after it.
pub const EMOJI: usize = 3;

/// What is behind a key that is held, in every language.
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
        '\'' => "`’‘",
        '"' => "«»„“”",
        '-' => "–—",
        '.' => "…",
        '?' => "¿",
        '!' => "¡",
        '&' => "§",
        '0' => "°",
        '%' => "‰",
        '=' => "≠≈",
        '#' => "№",
        '$' => "₽€£¥",
        '₽' => "$€£¥",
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
    /// The finger has left where it was, and now chooses.
    slid: bool,
}

/// A finger that may be writing a word in one go.
struct Swipe {
    id: i32,
    /// The letter it started on, and how Shift was then.
    letter: char,
    shift: u8,
    /// It has left that letter far enough.
    on: bool,
}

struct Finger {
    id: i32,
    key: usize,
    /// Where it is, until a strip opens over it.
    x: f32,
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
    /// Those the globe goes through; none means the first there is.
    chosen: Vec<usize>,
    pub shift: Latch,
    /// Shift is on by itself, for the start of a sentence.
    auto: bool,
    /// There was one the last time.
    start: bool,
    pub ctrl: Latch,
    pub alt: Latch,
    pub logo: Latch,
    pub page: usize,
    pub dictation: Dictation,
    down: Vec<Finger>,
    held: Option<(i32, usize, f64)>,
    pub alts: Option<Alts>,
    /// The words above the keys, and how often they have changed. While there are any they have the place of Esc, Ctrl
    /// and the arrows.
    offers: Vec<String>,
    /// When one took the place of the other.
    swapped: f64,
    pub turn: u32,
    /// Whether words can be swiped now.
    pub swipes: bool,
    swipe: Option<Swipe>,
    /// The finger that came down on the key for signs, and may slide to one of them.
    slide: Option<i32>,
    /// Where that finger was, or the last one that swiped.
    pub way: Vec<Point>,
    /// The time of the touch that comes next, as the compositor has it.
    pub stamp: u32,
    /// The time of the first point.
    since: u32,
    /// Pixels for one unit of the `Shape`, and the size of all of it.
    pub k: f32,
    size: (i32, i32),
    row: i32,
    /// The height of the row above the letters.
    extra: i32,
    side: i32,
    /// The height of the row below the space bar; without one its keys are beside the space bar.
    strip: i32,
    /// It looks different from when this was last taken away.
    pub changed: bool,
}

/// Sizes in units: one is a dp on most phones, and `Shape::of` says how much it is elsewhere. Letters, signs and
/// corners are measured in it too.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub row: f32,
    /// The row above the letters, for Esc, Ctrl and the arrows, or for words.
    pub extra: f32,
    /// What stays free at the left and the right.
    pub side: f32,
    /// The row with the globe and the microphone, below all others; none when it is 0.
    pub strip: f32,
    /// What stays free below.
    pub foot: f32,
}

/// From this on, at its shorter side, a screen is a tablet. The smallest iPad has 744 dp, the largest iPhone 440.
const TABLET: i32 = 600;
/// A phone this much longer than wide has round corners and a notch, or a hole for the camera.
const LONG: f32 = 1.9;
/// How much of the screen it may take: what is written has to stay in sight.
const MOST: f32 = 0.58;

impl Shape {
    fn height(&self) -> f32 {
        TOP + self.extra + 4.0 * self.row + self.strip + self.foot
    }

    /// What suits a screen, how many dp one unit is there, and how high that makes it. Where the height of the screen
    /// isn't known, it is taken for a phone.
    pub fn of(w: i32, h: Option<i32>) -> (Shape, f32, i32) {
        let tablet = h.is_some_and(|h| w.min(h) >= TABLET);
        let sideways = h.map_or(w > TABLET, |h| w > h);
        let long = h.is_none_or(|h| w as f32 > LONG * h as f32);
        let shape = match (tablet, sideways) {
            // As high as on an iPad: four rows of 264 pt upright and 352 on its side, and a bar above them of 50.
            (true, false) => Shape { row: 50.0, extra: 38.0, side: 4.0, strip: 0.0, foot: 6.0 },
            (true, true) => Shape { row: 66.0, extra: 38.0, side: 4.0, strip: 0.0, foot: 6.0 },
            (false, true) => {
                Shape { row: 42.0, extra: 32.0, side: if long { 44.0 } else { 4.0 }, strip: 0.0, foot: 10.0 }
            }
            (false, false) => Shape { row: 54.0, extra: 38.0, side: 4.0, strip: 46.0, foot: 10.0 },
        };
        let usual: f32 = if tablet { 1.25 } else { 1.0 };
        let unit = h.map_or(usual, |h| usual.min(MOST * h as f32 / shape.height()));
        (shape, unit, (shape.height() * unit) as i32)
    }
}
/// Free above the first row.
const TOP: f32 = 6.0;
/// How far below the space bar a finger is still on its row: thumbs land low.
const LOW: f32 = 12.0;
/// The microphone is only what is this far around its middle: the circle that is drawn and a little more. A finger that
/// came down there may roll a bit further, as thumbs do in a tap.
const MIC: f32 = 22.0;
const ROLL: f32 = 8.0;
/// How wide the first key of that row is, in tenths of all of it.
const FIRST: f32 = 1.25;
/// The row above the letters, when no words are there.
const ROW: [Key; 8] = [Key::Esc, Key::Tab, Key::Ctrl, Key::Alt, Key::Left, Key::Down, Key::Up, Key::Right];
/// How wide the key is that takes the offers away, next to one of them.
const CLEAR: f32 = 0.4;
/// A finger swipes when it is this far from where it came down, in widths of a key, and over another letter.
const SWIPE: f32 = 0.6;
/// So many of its last points are drawn.
const TRAIL: usize = 14;

impl Board {
    fn px(&self, v: f32) -> i32 {
        (v * self.k).round() as i32
    }

    /// `k` is pixels for one unit of `s`.
    pub fn fit(&mut self, size: (i32, i32), k: f32, s: Shape) {
        (self.size, self.k) = (size, k);
        self.side = self.px(s.side);
        self.extra = self.px(s.extra);
        self.strip = self.px(s.strip);
        self.row = (size.1 - self.px(TOP) - self.extra - self.strip - self.px(s.foot)) / 4;
        self.let_all_go();
        self.lay();
    }

    fn languages(&self) -> Vec<usize> {
        if self.chosen.is_empty() { vec![0] } else { self.chosen.clone() }
    }

    /// Only these languages, by their codes, starting with the first. True when they are others than before.
    pub fn choose(&mut self, codes: &[String]) -> bool {
        let new: Vec<usize> = codes.iter().filter_map(|c| LANGUAGES.iter().position(|l| l.code == c)).collect();
        let other = new != self.chosen;
        if other {
            self.chosen = new;
            (self.language, self.page) = (self.languages()[0], 0);
        }
        other
    }

    /// Forgets the fingers: it goes away, or the keys move below them.
    pub fn let_all_go(&mut self) {
        self.down.clear();
        self.held = None;
        self.alts = None;
        (self.swipe, self.slide) = (None, None);
        (self.ctrl, self.alt, self.logo) = Default::default();
        self.changed = true;
    }

    fn lay(&mut self) {
        let (side, row, extra, strip, top) = (self.side, self.row, self.extra, self.strip, self.px(TOP));
        let wide = (self.size.0 - 2 * side) as f32;
        let globe = self.languages().len() > 1;
        let mut keys = vec![];
        // `of` is how many letters fill a row. Line -1 is above the letters, 4 below the space bar.
        let mut put = |line: i32, at: &mut f32, w: f32, of: f32, k: Key| {
            let x = side + (*at * wide / of) as i32;
            *at += w;
            let end = side + (*at * wide / of) as i32;
            let (y, h) = match line {
                -1 => (top, extra),
                _ => (top + extra + line * row, if line > 3 { strip } else { row }),
            };
            keys.push((Rect::new(x, y, end - x, h), k));
        };
        if self.page >= EMOJI {
            for (i, c) in emoji::KINDS[self.page - EMOJI].chars().enumerate() {
                let mut at = (i % emoji::WIDE) as f32;
                put((i / emoji::WIDE) as i32, &mut at, 1.0, emoji::WIDE as f32, Key::Char(c));
            }
            let mut at = 0.0;
            put(3, &mut at, FIRST, 10.0, Key::Symbols);
            let each = 7.5 / emoji::KINDS.len() as f32;
            for i in 0..emoji::KINDS.len() {
                put(3, &mut at, each, 10.0, Key::Kind(i));
            }
            put(3, &mut at, 1.25, 10.0, Key::Back);
        } else {
            let rows = LANGUAGES[self.language].pages[self.page];
            let of = rows.map(|l| l.chars().count()).into_iter().max().unwrap_or(10) as f32;
            for (i, l) in rows.iter().enumerate() {
                // The longest rows fill the width; shorter ones sit in the middle, the last between Shift and Back.
                // Letters keep to the width of those above; the few signs of the last row share its room.
                let n = l.chars().count() as f32;
                let w = if i == 2 && self.page > 0 { (of - 3.0) / n } else { 1.0 };
                let mut at = (of - n * w) / 2.0;
                // Shift and Back are as wide in every language, where there is room.
                let edge = (0.13 * of).min(at);
                if i == 2 {
                    put(2, &mut 0.0, edge, of, Key::Shift);
                }
                for c in l.chars() {
                    put(i as i32, &mut at, w, of, Key::Char(c));
                }
                if i == 2 {
                    put(2, &mut (of - edge), edge, of, Key::Back);
                }
            }
            let space = Key::Char(' ');
            let below = [(FIRST, Key::Symbols), (1.25, Key::Emoji), (5.0, space), (2.5, Key::Enter)];
            let beside = [
                (1.0, Key::Symbols),
                (1.0, Key::Emoji),
                (0.9, Key::Globe),
                (0.9, Key::Super),
                (2.9, space),
                (0.9, Key::Hide),
                (0.9, Key::Mic),
                (1.5, Key::Enter),
            ];
            let mut at = 0.0;
            for &(w, k) in if strip > 0 { &below[..] } else { &beside[..] } {
                // Without a globe the space bar has its room.
                match k {
                    Key::Globe if !globe => continue,
                    Key::Char(' ') if strip == 0 && !globe => put(3, &mut at, w + 0.9, 10.0, k),
                    _ => put(3, &mut at, w, 10.0, k),
                }
            }
        }
        if strip > 0 {
            let four = [(1.25, Key::Globe), (3.25, Key::Super), (5.25, Key::Hide), (7.25, Key::Mic)];
            let three = [(1.75, Key::Super), (4.25, Key::Hide), (6.75, Key::Mic)];
            for &(mut at, k) in if globe { &four[..] } else { &three[..] } {
                put(4, &mut at, 1.5, 10.0, k);
            }
        }
        // The last ones: when only they change, all others keep their numbers.
        let mut at = 0.0;
        if self.offers.is_empty() {
            for k in ROW {
                put(-1, &mut at, 1.0, ROW.len() as f32, k);
            }
        } else {
            for i in 0..OFFERS {
                put(-1, &mut at, 1.0, OFFERS as f32 + CLEAR, Key::Offer(i));
            }
            put(-1, &mut at, CLEAR, OFFERS as f32 + CLEAR, Key::Clear);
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

    /// What is behind a key; the first is what holding it alone gives.
    pub fn behind(&self, k: Key) -> impl Iterator<Item = char> + use<> {
        let (own, all) = match k {
            Key::Char(c) => {
                let own = LANGUAGES[self.language].first.iter().find(|f| f.0 == c);
                (own.map_or("", |f| f.1), others(c))
            }
            _ => ("", ""),
        };
        own.chars().chain(all.chars().filter(move |c| !own.contains(*c)))
    }

    pub fn offer(&self, i: usize) -> Option<&str> {
        self.offers.get(i).map(String::as_str)
    }

    pub fn set_offers(&mut self, words: &[String], now: f64) {
        let words = &words[..words.len().min(OFFERS)];
        if self.offers != words {
            let swap = self.offers.is_empty() != words.is_empty();
            self.offers = words.to_vec();
            if swap {
                let row = self.keys.len() - if words.is_empty() { OFFERS + 1 } else { ROW.len() };
                // A finger on that row is on nothing now.
                self.down.retain(|d| d.key < row || d.key == usize::MAX);
                self.swapped = now;
                self.lay();
            }
            self.turn = self.turn.wrapping_add(1);
            self.changed = true;
        }
    }

    /// Whether a sentence starts here. Shift comes on by itself then, once: whoever turns it off meant that.
    pub fn sentence(&mut self, start: bool) {
        if start == self.start {
            return;
        }
        self.start = start;
        if start && self.shift.on == 0 {
            (self.shift.on, self.auto, self.changed) = (1, true, true);
        } else if !start {
            self.lower();
        }
    }

    /// Without the Shift that came by itself.
    fn lower(&mut self) {
        if std::mem::take(&mut self.auto) && self.shift.on == 1 {
            (self.shift.on, self.changed) = (0, true);
        }
    }

    /// The end of the way of a finger that swipes.
    pub fn trail(&self) -> &[Point] {
        match &self.swipe {
            Some(s) if s.on => &self.way[self.way.len().saturating_sub(TRAIL)..],
            _ => &[],
        }
    }

    /// The middles of the keys that write these letters, and how wide one is. What is behind a key is there too, and
    /// what has none is far away.
    pub fn places(&self, letters: &[char]) -> (Vec<(f32, f32)>, f32) {
        let all = || self.keys.iter().filter(|k| matches!(k.1, Key::Char(_)));
        let of =
            |c: char| all().find(|k| k.1 == Key::Char(c)).or_else(|| all().find(|k| self.behind(k.1).any(|b| b == c)));
        let width = all().find(|k| k.1 != Key::Char(' ')).map_or(1.0, |k| k.0.w as f32);
        (letters.iter().map(|c| of(*c).map_or((-1e6, -1e6), |k| k.0.middle())).collect(), width)
    }

    /// The finger that swiped has left, or another one came: there is a word.
    fn swiped(&mut self, out: &mut Vec<Typed>) {
        if let Some(s) = self.swipe.take_if(|s| s.on) {
            self.down.retain(|d| d.id != s.id);
            // It is for the whole word. Where the letter was written at once it is used up already.
            self.shift.take();
            self.changed = true;
            out.push(Typed::Swipe(s.shift, s.letter));
        }
    }

    /// A finger is on a key.
    pub fn has(&self, id: i32) -> bool {
        self.down.iter().any(|d| d.id == id)
    }

    pub fn pressed(&self, i: usize) -> bool {
        self.down.iter().any(|d| d.key == i)
    }

    /// Whether a place is within so many dp of the middle of a key.
    fn around(&self, i: usize, (x, y): (f32, f32), far: f32) -> bool {
        let (mx, my) = self.keys[i].0.middle();
        (x - mx).hypot(y - my) <= far * self.k
    }

    /// The finger on the microphone, and which key that is.
    fn on_mic(&self) -> Option<(i32, usize)> {
        let mic = |d: &&Finger| self.keys.get(d.key).is_some_and(|k| k.1 == Key::Mic);
        self.down.iter().find(mic).map(|d| (d.id, d.key))
    }

    /// The key below this finger does nothing any more.
    fn cancel(&mut self, id: i32) {
        self.down.retain(|d| d.id != id);
        self.changed = true;
    }

    pub fn touch(&mut self, what: Touch, id: i32, x: f32, y: f32, now: f64, out: &mut Vec<Typed>) {
        match what {
            Touch::Down => {
                // A second finger means that someone types, or that a hand lies on it: no dictation.
                if let Some((mic, _)) = self.on_mic() {
                    self.cancel(mic);
                }
                self.swiped(out);
                (self.swipe, self.slide) = (None, None);
                let finger = (x, y);
                // Between the edge and the first key is still that key.
                let x = x.clamp(self.side as f32, (self.size.0 - self.side - 1) as f32);
                let y = y.max(self.px(TOP) as f32);
                // The globe isn't what was meant close below the space bar, nor anywhere below the key for signs.
                let strip = (self.px(TOP) + self.extra + 4 * self.row) as f32;
                let first = self.side as f32 + (self.size.0 - 2 * self.side) as f32 * FIRST / 10.0;
                let low = y >= strip && y < strip + self.strip as f32 && (y < strip + LOW * self.k || x < first);
                let y = if low { strip - 1.0 } else { y };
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
                // Beside the microphone is nothing: nobody aims there, and Enter or Hide by accident are no better.
                if key == Key::Mic && !self.around(i, finger, MIC) {
                    return;
                }
                if matches!(key, Key::Offer(i) if i >= self.offers.len()) {
                    return;
                }
                if (y as i32) < self.px(TOP) + self.extra && now - self.swapped < CHANGED {
                    return;
                }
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
                // The signs are there at once, for the finger to slide to one.
                if key == Key::Symbols && self.page == 0 {
                    self.do_key(i, now, out);
                    let key = self.keys.iter().position(|k| k.1 == Key::Symbols).unwrap_or(usize::MAX);
                    self.down.push(Finger { id, key, x: finger.0, done: true, again: f64::MAX, what: None });
                    (self.slide, self.changed) = (Some(id), true);
                    return;
                }
                // What has nothing behind it needn't wait for the finger to leave.
                let hold = self.behind(key).next().is_some();
                let turns = key == Key::Char(' ') && self.page > 0;
                let done = matches!(key, Key::Esc | Key::Tab)
                    || key.repeats()
                    || matches!(key, Key::Char(_)) && !hold && !turns;
                let again = if key.repeats() { now + HOLD } else { f64::MAX };
                self.down.push(Finger { id, key: i, x: finger.0, done, again, what: None });
                self.held = hold.then_some((id, i, now + HOLD));
                self.changed = true;
                let alone = self.ctrl.on + self.alt.on + self.logo.on == 0;
                if let Key::Char(letter) = key
                    && self.swipes
                    && self.page == 0
                    && letter.is_alphabetic()
                    && alone
                {
                    self.swipe = Some(Swipe { id, letter, shift: self.shift.on, on: false });
                    self.way.clear();
                    self.pass(finger);
                }
                if done {
                    self.do_key(i, now, out);
                    // Again it is the same, with the Ctrl that was only for one key.
                    if let Some(d) = self.down.last_mut() {
                        d.what = out.last().copied();
                    }
                }
            }
            Touch::Move => {
                if let Some((mic, i)) = self.on_mic()
                    && mic == id
                    && !self.around(i, (x, y), MIC + ROLL)
                {
                    self.cancel(id);
                }
                if self.alts.is_none() && self.swipe.as_ref().is_some_and(|s| s.id == id) {
                    self.pass((x, y));
                }
                if self.slide == Some(id) {
                    let x = x.clamp(self.side as f32, (self.size.0 - self.side - 1) as f32) as i32;
                    let over = |r: &Rect| (r.x..r.x + r.w).contains(&x) && (r.y..r.y + r.h).contains(&(y as i32));
                    let on = |k: &(Rect, Key)| matches!(k.1, Key::Char(_) | Key::Symbols) && over(&k.0);
                    let key = self.keys.iter().position(on).unwrap_or(usize::MAX);
                    if let Some(d) = self.down.iter_mut().find(|d| d.id == id && d.key != key) {
                        (d.key, self.changed) = (key, true);
                    }
                    return;
                }
                let roll = ROLL * self.k;
                let Some(d) = self.down.iter_mut().find(|d| d.id == id) else {
                    return;
                };
                if let Some(a) = self.alts.as_mut().filter(|a| a.key == d.key) {
                    // A thumb that rests trembles: what is lit stays until it slides.
                    a.slid |= (x - d.x).abs() > roll;
                    if !a.slid {
                        return;
                    }
                    let far = |r: &Rect| ((r.x + r.w / 2) as f32 - x).abs();
                    let near =
                        (0..a.boxes.len()).min_by(|i, j| far(&a.boxes[*i]).total_cmp(&far(&a.boxes[*j]))).unwrap_or(0);
                    self.changed |= near != a.pick;
                    a.pick = near;
                } else {
                    d.x = x;
                }
            }
            Touch::Up => {
                if self.swipe.as_ref().is_some_and(|s| s.id == id) {
                    self.swiped(out);
                    self.swipe = None;
                }
                let Some(n) = self.down.iter().position(|d| d.id == id) else {
                    return;
                };
                let d = self.down.remove(n);
                self.changed = true;
                if self.slide.take_if(|s| *s == id).is_some() {
                    // Lifted anywhere but on a sign, the signs stay, as after a tap.
                    if matches!(self.keys.get(d.key), Some((_, Key::Char(_)))) {
                        self.do_key(d.key, now, out);
                        self.page = 0;
                        self.lay();
                    }
                    return;
                }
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

    /// The finger that may swipe is here now.
    fn pass(&mut self, (x, y): (f32, f32)) {
        if self.way.is_empty() {
            self.since = self.stamp;
        }
        self.way.push(Point { x, y, t: self.stamp.wrapping_sub(self.since) as f32 / 1000.0 });
        let Some(s) = &self.swipe else { return };
        let Some(d) = self.down.iter_mut().find(|d| d.id == s.id) else { return };
        if s.on {
            self.changed = true;
            return;
        }
        let Some((r, _)) = self.keys.get(d.key) else { return };
        let from = self.way[0];
        let over = |r: &Rect| (r.x..r.x + r.w).contains(&(x as i32)) && (r.y..r.y + r.h).contains(&(y as i32));
        if (x - from.x).hypot(y - from.y) > SWIPE * r.w as f32 && !over(r) {
            // The key it started on is let go, and what is behind that stays there.
            (d.key, d.done, d.again) = (usize::MAX, true, f64::MAX);
            self.held = None;
            self.swipe.iter_mut().for_each(|s| s.on = true);
            self.changed = true;
        }
    }

    fn write(&mut self, c: char, out: &mut Vec<Typed>) {
        if self.ctrl.on + self.alt.on + self.logo.on > 0 {
            self.lower(); // Ctrl+C is not Ctrl+Shift+C
        }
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
        let logo = if self.logo.take() { keymap::SUPER } else { 0 };
        ctrl | logo | if self.alt.take() { keymap::ALT } else { 0 }
    }

    /// True when the keys are others afterwards.
    fn do_key(&mut self, i: usize, now: f64, out: &mut Vec<Typed>) -> bool {
        let Some(&(_, key)) = self.keys.get(i) else {
            return false;
        };
        let was = (self.page, self.language);
        match key {
            Key::Char(c) => {
                self.write(c, out);
                // After a sign and a space come letters again.
                if c == ' ' {
                    self.page = 0;
                }
            }
            Key::Offer(i) => out.push(Typed::Offer(i)),
            Key::Clear => out.push(Typed::Clear),
            Key::Hide => out.push(Typed::Hide),
            Key::Mic => out.push(Typed::Dictate),
            Key::Shift if self.page > 0 => self.page = 3 - self.page,
            Key::Shift => {
                self.auto = false;
                self.shift.press(now);
            }
            Key::Ctrl => self.ctrl.press(now),
            Key::Alt => self.alt.press(now),
            // It never stays on: with some letters it closes windows.
            Key::Super if self.logo.on > 0 => {
                self.logo.on = 0;
                out.push(Typed::Key(keymap::META, 0));
            }
            Key::Super => self.logo.on = 1,
            Key::Symbols => self.page = (self.page == 0) as usize,
            Key::Emoji => self.page = EMOJI,
            Key::Kind(i) => self.page = EMOJI + i,
            Key::Globe => {
                let all = self.languages();
                let at = all.iter().position(|l| *l == self.language).unwrap_or(0);
                self.language = all[(at + 1) % all.len()];
                self.page = 0;
            }
            _ => {
                // Shift is for selecting with the arrows and going back with Tab; the others mean the same with it. One
                // that came by itself is only for a letter.
                let shifts = key == Key::Tab || key.repeats() && key != Key::Back;
                let shift = if shifts && self.page == 0 && !self.auto && self.shift.take() { keymap::SHIFT } else { 0 };
                let with = shift | self.with();
                out.extend(key.code().map(|c| Typed::Key(c, with)));
            }
        }
        let other = was != (self.page, self.language);
        if other {
            self.lay();
        }
        other
    }

    /// Shows every state of the keys but emoji to `see`, and is then as it was.
    pub fn each(&mut self, mut see: impl FnMut(&Board)) {
        let was = (self.language, self.page, self.shift);
        let offers = std::mem::take(&mut self.offers);
        for language in self.languages() {
            for page in 0..EMOJI {
                for on in 0..if page == 0 { 3 } else { 1 } {
                    (self.language, self.page, self.shift.on) = (language, page, on);
                    self.lay();
                    see(self);
                }
            }
        }
        (self.language, self.page, self.shift) = was;
        self.offers = offers;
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

    /// The letters behind a held one, in a strip above it.
    fn open_alts(&mut self, i: usize) {
        let (r, key) = self.keys[i];
        let mut list: Vec<char> = self.behind(key).collect();
        // Over the first row there is less room, but below it would be under the thumb.
        let y = (r.y - self.row).max(0);
        let n = list.len() as i32;
        let edge = self.side.max(self.px(4.0));
        let w = r.w.max(self.px(38.0)).min((self.size.0 - 2 * edge) / n);
        let last = self.size.0 - edge - n * w;
        // The first one, which is chosen already, is right over the finger, and the others go on to the right. Where
        // they have no room there they go to the left, as on iOS, and only what has none there either to the right.
        let over = (r.x + (r.w - w) / 2).max(edge);
        let mut pick = 0;
        let x = if over <= last + w / 4 {
            over.min(last)
        } else {
            let x = (over - (n - 1) * w).clamp(edge, last);
            pick = ((r.x + r.w / 2 - x) / w).clamp(0, n - 1) as usize;
            list[..=pick].reverse();
            x
        };
        let boxes = (0..n).map(|j| Rect::new(x + j * w, y, w, self.row)).collect();
        self.alts = Some(Alts { key: i, list, boxes, pick, slid: false });
        self.changed = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PORTRAIT: Shape = Shape { row: 54.0, extra: 38.0, side: 4.0, strip: 46.0, foot: 10.0 };

    fn codes(c: &str) -> Vec<String> {
        c.split(' ').map(String::from).collect()
    }

    struct Hand(Board, Vec<Typed>, f64);
    impl Hand {
        fn new() -> Hand {
            let mut b = Board::default();
            b.fit((828, 632), 2.0, PORTRAIT);
            Hand(b, vec![], 10.0)
        }
        fn with(languages: &str) -> Hand {
            let mut h = Hand::new();
            h.0.choose(&codes(languages));
            h.0.lay();
            h
        }
        /// Holds a key until what is behind it shows, and lets go.
        fn hold(&mut self, c: char) {
            self.go(Touch::Down, 0, Key::Char(c));
            self.2 += 0.5;
            assert!(self.0.next().unwrap() <= self.2);
            self.0.tick(self.2, &mut self.1);
            self.go(Touch::Up, 0, Key::Char(c));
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
                Typed::Dictate => '~',
                _ => panic!("{t:?}"),
            };
            self.1.drain(..).map(c).collect()
        }
    }

    #[test]
    fn every_key_writes_something_real() {
        let mut h = Hand::with(&LANGUAGES.iter().map(|l| l.code).collect::<Vec<_>>().join(" "));
        let mut seen = 0;
        h.0.each(|b| {
            seen += 1;
            for &(r, k) in &b.keys {
                assert!(r.x >= 0 && r.x + r.w <= 828 && r.w > 60, "{k:?} {r:?}");
                let Key::Char(c) = k else { continue };
                for c in b.behind(k).chain([c]) {
                    let c = b.cased(c);
                    assert!(crate::keymap::stroke(c).is_some(), "{c}");
                }
            }
        });
        assert_eq!(seen, 5 * LANGUAGES.len());
    }

    /// Goes from key to key in a few steps each, as a finger does.
    fn slide(h: &mut Hand, over: &str) {
        let at: Vec<(f32, f32)> = over.chars().map(|c| h.at(Key::Char(c))).collect();
        h.0.touch(Touch::Down, 0, at[0].0, at[0].1, h.2, &mut h.1);
        for w in at.windows(2) {
            for i in 1..=5 {
                let part = i as f32 / 5.0;
                (h.0.stamp, h.2) = (h.0.stamp + 16, h.2 + 0.016);
                let (x, y) = (w[0].0 + (w[1].0 - w[0].0) * part, w[0].1 + (w[1].1 - w[0].1) * part);
                h.0.touch(Touch::Move, 0, x, y, h.2, &mut h.1);
            }
        }
    }

    #[test]
    fn a_finger_that_goes_on_swipes() {
        let up = |h: &mut Hand| h.0.touch(Touch::Up, 0, 0.0, 0.0, h.2, &mut h.1);
        let mut h = Hand::new();
        slide(&mut h, "just");
        up(&mut h);
        assert_eq!(std::mem::take(&mut h.1), [Typed::Char('j', 0)], "swiping is off");
        h.0.swipes = true;
        slide(&mut h, "just");
        assert!(!h.0.trail().is_empty() && h.0.next().is_none());
        up(&mut h);
        assert_eq!(std::mem::take(&mut h.1), [Typed::Char('j', 0), Typed::Swipe(0, 'j')]);
        assert!(h.0.trail().is_empty() && h.0.way.len() == 16 && h.0.way[15].t > 0.2);
        // A letter with more behind it isn't written before, and Shift is for the word.
        h.tap(Key::Shift);
        slide(&mut h, "our");
        up(&mut h);
        assert_eq!((std::mem::take(&mut h.1), h.0.shift.on), (vec![Typed::Swipe(1, 'o')], 0));
        // Another finger ends it.
        slide(&mut h, "as");
        h.go(Touch::Down, 1, Key::Char('j'));
        up(&mut h);
        assert_eq!(std::mem::take(&mut h.1), [Typed::Swipe(0, 'a'), Typed::Char('j', 0)]);
        h.go(Touch::Up, 1, Key::Char('j'));
        // Neither a thumb that rolls, nor one that holds first, nor with Ctrl, nor on signs.
        let (x, y) = h.at(Key::Char('k'));
        for (what, x) in [(Touch::Down, x), (Touch::Move, x + 40.0), (Touch::Up, x)] {
            h.0.touch(what, 0, x, y, h.2, &mut h.1);
        }
        assert_eq!(h.text(), "k");
        let (x, y) = h.at(Key::Char('a'));
        h.0.touch(Touch::Down, 0, x, y, h.2, &mut h.1);
        h.0.tick(h.2 + 0.5, &mut h.1);
        h.0.touch(Touch::Move, 0, x + 200.0, y, h.2 + 0.6, &mut h.1);
        up(&mut h);
        assert_eq!(h.1.len(), 1);
        assert!(matches!(h.1.pop(), Some(Typed::Char(c, 0)) if c != 'a'));
        h.tap(Key::Ctrl);
        slide(&mut h, "cv");
        up(&mut h);
        h.tap(Key::Symbols);
        slide(&mut h, "123");
        up(&mut h);
        assert!(h.1.iter().all(|t| !matches!(t, Typed::Swipe(..))), "{:?}", h.1);
    }

    #[test]
    fn a_finger_slides_from_the_key_for_signs_to_one() {
        let mut h = Hand::new();
        let lift = |h: &mut Hand| h.0.touch(Touch::Up, 0, 0.0, 0.0, h.2, &mut h.1);
        h.0.swipes = true;
        h.go(Touch::Down, 0, Key::Symbols);
        assert_eq!(h.0.page, 1, "before it is lifted");
        for c in ['-', '5', '?'] {
            h.go(Touch::Move, 0, Key::Char(c));
            assert!(h.0.pressed(h.0.keys.iter().position(|k| k.1 == Key::Char(c)).unwrap()));
        }
        assert!(h.1.is_empty());
        lift(&mut h);
        assert_eq!((h.text().as_str(), h.0.page), ("?", 0));
        // A tap, back where it started, and on what is no sign.
        for way in [&[][..], &[Key::Char('5'), Key::Symbols], &[Key::Char('5'), Key::Enter]] {
            h.go(Touch::Down, 0, Key::Symbols);
            way.iter().for_each(|k| h.go(Touch::Move, 0, *k));
            lift(&mut h);
            assert_eq!((h.text().as_str(), h.0.page), ("", 1));
            h.tap(Key::Symbols);
            assert_eq!(h.0.page, 0, "back to the letters, by a tap");
        }
        // The other thumb writes a sign meanwhile: the first one has nothing more to say.
        h.go(Touch::Down, 0, Key::Symbols);
        h.go(Touch::Down, 1, Key::Char('7'));
        h.go(Touch::Move, 0, Key::Char('5'));
        lift(&mut h);
        h.go(Touch::Up, 1, Key::Char('7'));
        assert_eq!((h.text().as_str(), h.0.page), ("7", 1));
    }

    #[test]
    fn words_above_the_keys() {
        let mut h = Hand::new();
        let row = |h: &Hand| h.0.keys.iter().filter(|k| k.0.y == 12).map(|k| k.1).collect::<Vec<_>>();
        assert_eq!(row(&h), ROW);
        let letters = h.0.keys[..h.0.keys.len() - ROW.len()].to_vec();
        let words = ["one", "two"].map(String::from);
        h.go(Touch::Down, 0, Key::Left);
        h.0.set_offers(&words, h.2);
        assert!(!h.0.has(0) && h.0.next().is_none(), "what was below that finger is gone");
        h.0.set_offers(&[], h.2);
        h.go(Touch::Down, 0, Key::Char('q'));
        h.0.set_offers(&words, h.2);
        assert!(h.0.has(0));
        h.go(Touch::Up, 0, Key::Char('q'));
        h.1.clear();
        assert_eq!(row(&h), [Key::Offer(0), Key::Offer(1), Key::Offer(2), Key::Clear]);
        assert_eq!(h.0.keys[..letters.len()], letters);
        // A finger that was on its way to Esc.
        h.tap(Key::Offer(0));
        assert!(h.1.is_empty());
        for k in [Key::Offer(1), Key::Offer(2), Key::Clear] {
            h.tap(k);
        }
        assert_eq!(std::mem::take(&mut h.1), [Typed::Offer(1), Typed::Clear], "there is no third one");
        h.0.set_offers(&[], h.2);
        h.tap(Key::Esc);
        assert!(h.1.is_empty() && row(&h) == ROW);
        h.tap(Key::Esc);
        assert_eq!(h.1.len(), 1);
    }

    #[test]
    fn a_sentence_starts_with_a_capital() {
        let mut h = Hand::new();
        h.0.sentence(true);
        h.tap(Key::Char('h'));
        h.0.sentence(false);
        h.tap(Key::Char('i'));
        assert_eq!(h.text(), "Hi");
        // Whoever turns it off meant that, however often it is said again.
        h.0.sentence(true);
        h.tap(Key::Shift);
        h.0.sentence(true);
        h.tap(Key::Char('h'));
        assert_eq!(h.text(), "h");
        // Twice is for all letters, as ever.
        h.0.sentence(false);
        h.0.sentence(true);
        h.tap(Key::Shift);
        h.2 -= 0.4;
        h.tap(Key::Shift);
        assert_eq!(h.0.shift.on, 2);
        h.0.sentence(false);
        assert_eq!(h.0.shift.on, 2);
        h.tap(Key::Shift);
        // It isn't for the arrows, nor for what is typed with Ctrl.
        h.0.sentence(true);
        h.tap(Key::Left);
        h.tap(Key::Ctrl);
        h.tap(Key::Char('c'));
        assert_eq!(h.1, [Typed::Key(keymap::LEFT, 0), Typed::Char('c', keymap::CTRL)]);
        // It goes when there is no start any more, but not one that was pressed.
        h.0.sentence(false);
        h.0.sentence(true);
        h.0.sentence(false);
        assert_eq!(h.0.shift.on, 0);
        h.tap(Key::Shift);
        h.0.sentence(true);
        h.0.sentence(false);
        assert_eq!(h.0.shift.on, 1);
    }

    #[test]
    fn every_letter_has_a_place() {
        let mut h = Hand::with("ru");
        let (at, w) = h.0.places(&['й', 'ъ', 'q', 'ё']);
        assert_eq!((at[0], w), (h.at(Key::Char('й')), 73.0));
        assert_eq!((at[1], at[3]), (h.at(Key::Char('ь')), h.at(Key::Char('е'))));
        assert!(at[2].0 < -1e5);
        h.0.let_all_go();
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
        let mut h = Hand::with("en ru");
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
        for (language, keys, want) in [
            ("en", "auioe", "áúíóé"),
            ("ru", "еь", "ёъ"),
            ("fr", "aeucioy'", "àéùçîôÿ`"),
            ("de", "saeuioy", "ßàéûîôÿ"),
            ("nl", "aeuioy", "áéúíóÿ"),
            ("nl-be", "aeuioy'", "áéúíóÿ`"),
        ] {
            let mut h = Hand::with(language);
            keys.chars().for_each(|c| h.hold(c));
            assert_eq!(h.text(), want, "{language}");
        }
        // Its own come first, and none is there twice.
        let h = Hand::with("fr");
        assert_eq!(h.0.behind(Key::Char('a')).collect::<String>(), "àâæáäãåāª");
        for language in ["nl", "nl-be"] {
            let h = Hand::with(language);
            assert_eq!(h.0.behind(Key::Char('e')).collect::<String>(), "éëèêęėē", "{language}");
        }
        let mut h = Hand::with("de");
        h.tap(Key::Symbols);
        h.hold('"');
        assert_eq!(h.text(), "„");
    }

    /// On iOS the last row of German is on the same grid: y below d, and m below l.
    #[test]
    fn the_last_letters_are_below_others() {
        for shape in [PORTRAIT, Shape { strip: 0.0, side: 44.0, ..PORTRAIT }] {
            let mut h = Hand::with("de");
            h.0.fit(if shape.strip > 0.0 { (828, 632) } else { (1792, 420) }, 2.0, shape);
            let at = |k| h.0.keys.iter().find(|x| x.1 == k).map(|x| (x.0.x, x.0.w)).unwrap();
            for (low, high) in "yxcvbnm".chars().zip("dfghjkl".chars()) {
                assert_eq!(at(Key::Char(low)), at(Key::Char(high)), "{low}");
            }
            let mut en = Hand::with("en");
            en.0.fit(h.0.size, 2.0, shape);
            let shift = |b: &Board| b.keys.iter().find(|x| x.1 == Key::Shift).unwrap().0.w;
            assert_eq!(shift(&h.0), shift(&en.0));
        }
    }

    #[test]
    fn french_and_german() {
        let mut h = Hand::with("fr de");
        h.tap(Key::Shift);
        "azerty l'".chars().for_each(|c| h.tap(Key::Char(c)));
        h.tap(Key::Shift);
        h.hold('e');
        h.tap(Key::Symbols);
        h.tap(Key::Char('€'));
        h.tap(Key::Globe);
        h.tap(Key::Shift);
        "über zwölf".chars().for_each(|c| h.tap(Key::Char(c)));
        h.tap(Key::Shift);
        h.hold('s');
        assert_eq!(h.text(), "Azerty l'É€Über zwölfẞ");
    }

    /// Apps get the letter that is on the key, not the one an American keyboard has in that place.
    #[test]
    fn ctrl_takes_the_letter_shown() {
        use keymap::{ALT, CTRL, SUPER};
        for language in ["fr", "de", "nl-be"] {
            let mut h = Hand::with(language);
            for c in 'a'..='z' {
                for (k, with) in [(Key::Ctrl, CTRL), (Key::Alt, ALT), (Key::Super, SUPER)] {
                    h.tap(k);
                    h.tap(Key::Char(c));
                    assert_eq!(std::mem::take(&mut h.1), [Typed::Char(c, with)]);
                }
            }
            // With those held only layout 0 is used, so all must be there.
            for c in LANGUAGES[h.0.language].pages[0].iter().flat_map(|r| r.chars()) {
                assert_eq!(keymap::stroke(c).unwrap().group, 0, "{c}");
            }
        }
        // The American keys that say A, Q, Z and Y.
        assert_eq!(['a', 'q', 'z', 'y'].map(|c| keymap::stroke(c).unwrap().code), [30, 16, 44, 21]);
    }

    /// Left edge, middle and right edge, for a thumb anywhere on the key: it may tremble, and reaches all there are.
    #[test]
    fn the_strip_of_a_held_key() {
        let sizes = [(320, 568), (414, 896), (768, 1024), (568, 320), (896, 414), (1024, 768)];
        for ((w, h), language) in sizes.into_iter().flat_map(|s| ["en", "fr", "de", "nl", "nl-be"].map(|l| (s, l))) {
            let mut h = {
                let mut b = Board::default();
                b.choose(&codes(language));
                let (shape, unit, high) = Shape::of(w, Some(h));
                b.fit((w * 2, high * 2), 2.0 * unit, shape);
                Hand(b, vec![], 10.0)
            };
            let k = h.0.k;
            for page in 0..3 {
                h.0.page = page;
                h.0.lay();
                for (r, key) in h.0.keys.clone() {
                    let all: Vec<char> = h.0.behind(key).collect();
                    let y = r.middle().1;
                    for part in [0.1, 0.5, 0.9] {
                        let from = r.x as f32 + r.w as f32 * part;
                        for goal in 0..all.len() {
                            h.0.touch(Touch::Down, 0, from, y, h.2, &mut h.1);
                            h.2 += 0.5;
                            h.0.tick(h.2, &mut h.1);
                            let a = h.0.alts.clone().unwrap();
                            let what = format!("{language} {w} {key:?} {part} {goal}");
                            let (first, last) = (a.boxes[0], a.boxes[a.boxes.len() - 1]);
                            assert!(first.x >= 0 && last.x + last.w <= w * 2, "{what}: {a:?}");
                            // The likeliest one is lit, over the middle of the key.
                            let lit = a.boxes[a.pick];
                            let middle = r.x + r.w / 2;
                            assert_eq!(a.list[a.pick], all[0], "{what}");
                            assert!(lit.x <= middle && middle <= lit.x + lit.w, "{what}: {a:?}");
                            for by in [3.0, -4.0, 6.0, -6.0] {
                                h.0.touch(Touch::Move, 0, from + by * k, y, h.2, &mut h.1);
                                assert_eq!(h.0.alts.as_ref().unwrap().pick, a.pick, "{what}");
                            }
                            // Over all of them and back.
                            let there = a.list.iter().position(|c| *c == all[goal]).unwrap();
                            for i in (0..a.list.len()).chain([there]) {
                                h.0.touch(Touch::Move, 0, a.boxes[i].middle().0, y, h.2, &mut h.1);
                            }
                            h.0.touch(Touch::Up, 0, 0.0, 0.0, h.2, &mut h.1);
                            h.2 += 0.5;
                            assert_eq!(h.text(), all[goal].to_string(), "{what}");
                        }
                    }
                }
            }
        }
    }

    /// Where there is room they go to the right, elsewhere to the left.
    #[test]
    fn which_way_the_strip_goes() {
        let mut h = Hand::with("fr");
        for (key, want, pick) in [('a', "àâæáäãåāª", 0), ('e', "éèêëęėē", 0), ('u', "ūúüûù", 4), ('o', "ºōøõóòöœô", 8)]
        {
            h.go(Touch::Down, 0, Key::Char(key));
            h.2 += 0.5;
            h.0.tick(h.2, &mut h.1);
            let a = h.0.alts.clone().unwrap();
            assert_eq!((a.list.iter().collect::<String>().as_str(), a.pick), (want, pick));
            h.0.let_all_go();
        }
    }

    #[test]
    fn signs_and_a_space_and_letters_again() {
        let mut h = Hand::with("en ru");
        for k in [Key::Symbols, Key::Char(','), Key::Char(' '), Key::Char('a'), Key::Symbols, Key::Shift] {
            h.tap(k);
        }
        for k in [Key::Char('€'), Key::Symbols, Key::Char(' '), Key::Emoji, Key::Kind(3), Key::Char('❤'), Key::Back]
        {
            h.tap(k);
        }
        for k in [Key::Symbols, Key::Char('b'), Key::Mic] {
            h.tap(k);
        }
        assert_eq!(h.text(), ", a€ ❤<b~");
        let (_, y) = h.at(Key::Globe);
        // Low on the space bar is the space bar, and all below the key for signs is that key.
        let below = h.at(Key::Char(' ')).1 + 54.0 + 20.0;
        for (x, k) in [(414.0, Key::Char(' ')), (60.0, Key::Symbols)] {
            h.0.touch(Touch::Down, 0, x, below, h.2, &mut h.1);
            assert!(h.0.pressed(h.0.keys.iter().position(|a| a.1 == k).unwrap()), "{k:?}");
            h.0.let_all_go();
        }
        h.0.touch(Touch::Down, 0, 70.0, y, h.2, &mut h.1);
        assert!(h.0.pressed(h.0.keys.iter().position(|a| a.1 == Key::Symbols).unwrap()));
        h.0.let_all_go();
        h.1.clear();
        // On its side all of them are in one row.
        h.0.fit((1792, 420), 2.0, Shape { strip: 0.0, side: 44.0, ..PORTRAIT });
        assert_eq!(h.at(Key::Globe).1, h.at(Key::Char(' ')).1);
    }

    #[test]
    fn only_the_chosen_languages() {
        let mut h = Hand::new();
        assert!(h.0.keys.iter().all(|k| k.1 != Key::Globe), "English alone, unless others are chosen");
        assert!(h.0.choose(&codes("ru xx en")) && !h.0.choose(&codes("ru en")));
        h.0.lay();
        h.tap(Key::Char('я'));
        h.tap(Key::Globe);
        h.tap(Key::Char('z'));
        h.tap(Key::Globe);
        h.tap(Key::Char('я'));
        assert!(h.0.choose(&codes("en")));
        h.0.lay();
        h.tap(Key::Char('z'));
        assert_eq!(h.text(), "яzяz");
        for strip in [46.0, 0.0] {
            h.0.fit((828, 632), 2.0, Shape { strip, ..PORTRAIT });
            assert!(h.0.keys.iter().all(|k| k.1 != Key::Globe && k.0.x + k.0.w <= 828));
        }
        h.0.choose(&codes("ru"));
        assert!(h.0.choose(&codes("xx")), "none that exists is English");
        assert_eq!(h.0.languages(), [0]);
        assert_eq!(LANGUAGES[h.0.language].code, "en");
    }

    #[test]
    fn super_with_a_key_and_alone() {
        let mut h = Hand::new();
        for k in [Key::Super, Key::Char('d'), Key::Super, Key::Super, Key::Char('d')] {
            h.tap(k);
        }
        let want = [Typed::Char('d', keymap::SUPER), Typed::Key(keymap::META, 0), Typed::Char('d', 0)];
        assert_eq!(h.1, want);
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

    /// Upright and on its side, each with the globe and without.
    fn every_way(mut see: impl FnMut(&mut Hand, &str)) {
        let sideways = Shape { row: 42.0, extra: 32.0, side: 44.0, strip: 0.0, foot: 10.0 };
        for codes in [&["en", "ru"][..], &["en"]] {
            for (size, shape) in [((828, 632), PORTRAIT), ((1792, 432), sideways)] {
                let mut h = Hand::new();
                h.0.choose(&codes.iter().map(|c| c.to_string()).collect::<Vec<_>>());
                h.0.fit(size, 2.0, shape);
                assert_eq!(h.0.keys.iter().any(|k| k.1 == Key::Globe), codes.len() > 1);
                see(&mut h, &format!("{codes:?} {size:?}"));
            }
        }
    }

    #[test]
    fn the_microphone_is_only_its_circle() {
        every_way(|h, way| {
            let mic = h.0.keys.iter().position(|k| k.1 == Key::Mic).unwrap();
            let (x, y) = h.at(Key::Mic);
            // A finger comes down everywhere, 2 dp apart.
            let (mut wide, mut high) = ((f32::MAX, 0f32), (f32::MAX, 0f32));
            for fy in (0..h.0.size.1).step_by(4).map(|v| v as f32) {
                for fx in (0..h.0.size.0).step_by(4).map(|v| v as f32) {
                    h.0.touch(Touch::Down, 0, fx, fy, h.2, &mut h.1);
                    if h.0.pressed(mic) {
                        assert!((fx - x).hypot(fy - y) <= 44.0, "{way}: {fx} {fy}");
                        wide = (wide.0.min(fx), wide.1.max(fx));
                        high = (high.0.min(fy), high.1.max(fy));
                    }
                    h.0.let_all_go();
                    // The key for signs has shown them at once.
                    if std::mem::take(&mut h.0.page) > 0 {
                        h.0.lay();
                    }
                }
            }
            let (wide, high) = ((wide.1 - wide.0) / 2.0, (high.1 - high.0) / 2.0);
            assert!((40.0..=44.0).contains(&wide) && (30.0..=44.0).contains(&high), "{way}: {wide} x {high} dp");
        });
    }

    #[test]
    fn beside_the_microphone_is_nothing() {
        every_way(|h, way| {
            let (x, y) = h.at(Key::Mic);
            let r = h.0.keys.iter().find(|k| k.1 == Key::Mic).unwrap().0;
            let mut beside = vec![(x - 50.0, y), (x + 50.0, y), ((r.x + r.w - 2) as f32, (r.y + r.h - 2) as f32)];
            if h.0.strip > 0 {
                // The empty room down to the corner.
                beside.extend([(x + 90.0, y), (826.0, y), (826.0, (r.y + r.h - 1) as f32)]);
            }
            h.go(Touch::Down, 1, Key::Char('e'));
            h.1.clear();
            for (fx, fy) in beside {
                h.0.touch(Touch::Down, 2, fx, fy, h.2, &mut h.1);
                assert!(!h.0.has(2) && h.0.has(1), "{way}: {fx} {fy}");
                h.0.touch(Touch::Up, 2, fx, fy, h.2, &mut h.1);
                assert_eq!(h.1, [], "{way}: {fx} {fy}");
            }
        });
    }

    #[test]
    fn a_tap_on_the_microphone_always_counts() {
        every_way(|h, way| {
            let (x, y) = h.at(Key::Mic);
            // However short, and though the thumb rolls a little.
            for (dx, long, roll) in [(0.0, 0.0, 0.0), (30.0, 0.02, 10.0), (-40.0, 0.05, -8.0), (0.0, 2.0, 0.0)] {
                h.0.touch(Touch::Down, 0, x + dx, y, h.2, &mut h.1);
                assert!(h.0.has(0) && h.1.is_empty(), "{way}: only when it is lifted");
                h.2 += long;
                h.0.tick(h.2, &mut h.1);
                h.0.touch(Touch::Move, 0, x + dx + roll, y, h.2, &mut h.1);
                h.0.touch(Touch::Up, 0, x + dx + roll, y, h.2, &mut h.1);
                assert_eq!(h.text(), "~", "{way}: {dx} {long}");
            }
        });
    }

    #[test]
    fn sliding_off_or_a_second_finger_cancels_the_microphone() {
        every_way(|h, way| {
            let (x, y) = h.at(Key::Mic);
            for (dx, dy) in [(70.0, 0.0), (-70.0, 0.0), (0.0, -70.0), (0.0, 70.0)] {
                h.go(Touch::Down, 0, Key::Mic);
                h.0.changed = false;
                h.0.touch(Touch::Move, 0, x + dx, y + dy, h.2, &mut h.1);
                assert!(!h.0.has(0) && h.0.changed, "{way}: it looks let go of");
                // Coming back doesn't help.
                h.go(Touch::Move, 0, Key::Mic);
                h.go(Touch::Up, 0, Key::Mic);
                assert_eq!(h.text(), "", "{way}");
            }
            // The second finger writes, or is on nothing at all.
            for (at, want) in [(h.at(Key::Char('f')), "f"), ((x + 50.0, y), ""), ((x, h.0.size.1 as f32 - 1.0), "")] {
                h.go(Touch::Down, 1, Key::Mic);
                h.0.touch(Touch::Down, 2, at.0, at.1, h.2, &mut h.1);
                h.go(Touch::Up, 1, Key::Mic);
                h.0.touch(Touch::Up, 2, at.0, at.1, h.2, &mut h.1);
                assert_eq!(h.text(), want, "{way}");
            }
        });
    }

    #[test]
    fn a_finger_from_elsewhere_never_becomes_the_microphone() {
        every_way(|h, way| {
            let (x, y) = h.at(Key::Mic);
            for from in [h.at(Key::Enter), h.at(Key::Hide), (x + 50.0, y)] {
                h.0.touch(Touch::Down, 0, from.0, from.1, h.2, &mut h.1);
                h.go(Touch::Move, 0, Key::Mic);
                h.go(Touch::Up, 0, Key::Mic);
                assert!(!h.1.contains(&Typed::Dictate), "{way}: {from:?}");
                h.1.clear();
            }
        });
    }

    #[test]
    fn a_shape_for_every_screen() {
        // The phone it was made for, and any phone of which only the width is known.
        for h in [Some(896), None] {
            assert_eq!(Shape::of(414, h), (PORTRAIT, 1.0, 316));
        }
        let side = Shape { row: 42.0, extra: 32.0, side: 44.0, strip: 0.0, foot: 10.0 };
        for h in [Some(414), None] {
            assert_eq!(Shape::of(896, h), (side, 1.0, 216));
        }
        // An iPod touch: its keys are beside the space bar when it lies on its side, and it has no notch.
        assert_eq!(Shape::of(320, Some(568)), (PORTRAIT, 1.0, 316));
        let (s, _, h) = Shape::of(568, Some(320));
        assert_eq!((s.strip, s.side, h), (0.0, 4.0, 185));
        // iPads: as high as their own keyboard with its bar, 313 and 398.
        for (w, h) in [(744, 1133), (768, 1024), (810, 1080), (820, 1180), (834, 1194), (1024, 1366)] {
            let (up, side) = (Shape::of(w, Some(h)), Shape::of(h, Some(w)));
            assert_eq!((up.1, up.2, side.1, side.2), (1.25, 312, 1.25, 392), "{w} {h}");
        }
    }

    #[test]
    fn no_screen_is_covered_and_no_key_too_small() {
        for w in (320..1500).step_by(10) {
            for h in (320..1500).step_by(10) {
                let (shape, unit, high) = Shape::of(w, Some(h));
                assert!(high as f32 <= 0.58 * h as f32, "{w} {h}: {high}");
                assert!(shape.row * unit >= 31.0, "{w} {h}: {}", shape.row * unit);
                let mut b = Board::default();
                b.fit((w, high), unit, shape);
                let last = b.keys.iter().map(|k| k.0.y + k.0.h).max().unwrap();
                assert!(last <= high && b.keys.iter().all(|k| k.0.w >= 22 && k.0.x + k.0.w <= w), "{w} {h}");
            }
        }
    }
}
