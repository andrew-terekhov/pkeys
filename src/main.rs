// SPDX-License-Identifier: AGPL-3.0-or-later
//! pkeys: an on-screen keyboard for wlroots desktops, taken out of pShell.

mod board;
mod buzz;
mod compose;
mod config;
mod dictation;
mod emoji;
mod keymap;
mod line;
mod look;
mod place;
mod policy;
mod practice;
mod screen;
mod sound;

use board::{Board, EMOJI, Key, OFFERS, Shape, Touch, Typed};
use buzz::Buzz;
use compose::{Compose, Field, Out};
use config::Config;
use keymap::Stroke;
use line::{Act, Line};
use look::Look;
use pkeys_words::Words;
use place::Place;
use policy::{Do, Policy};
use pshell_kit::draw::motion::Spring;
use screen::Screen;
use std::io::{Read, Write};
use std::os::fd::{AsFd, AsRawFd, FromRawFd};
use std::os::unix::ffi::OsStringExt;
use std::os::unix::net::UnixDatagram;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::Stdio;
use wayland_client::backend::WaylandError;
use wayland_client::globals::{GlobalList, GlobalListContents, registry_queue_init};
use wayland_client::protocol::{
    wl_callback, wl_compositor, wl_keyboard, wl_output, wl_pointer, wl_registry, wl_seat, wl_shm, wl_surface, wl_touch,
};
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, WEnum, delegate_noop};
use wayland_protocols::wp::fractional_scale::v1::client::{wp_fractional_scale_manager_v1, wp_fractional_scale_v1};
use wayland_protocols::wp::presentation_time::client::{wp_presentation, wp_presentation_feedback};
use wayland_protocols::wp::viewporter::client::{wp_viewport, wp_viewporter};
use wayland_protocols::xdg::xdg_output::zv1::client::{zxdg_output_manager_v1, zxdg_output_v1};
use wayland_protocols_misc::zwp_input_method_v2::client::{zwp_input_method_manager_v2, zwp_input_method_v2};
use wayland_protocols_misc::zwp_virtual_keyboard_v1::client::{
    zwp_virtual_keyboard_manager_v1, zwp_virtual_keyboard_v1,
};
use wayland_protocols_wlr::layer_shell::v1::client::{zwlr_layer_shell_v1, zwlr_layer_surface_v1};
use zwlr_layer_surface_v1::{Anchor, KeyboardInteractivity, ZwlrLayerSurfaceV1};

/// The labwc of Orchard knows a keyboard by the start of this: its overview keeps it with the window it was up in.
const NAME: &str = "wvkbd-pkeys";
/// The mouse is a finger too, with a number that no real one has.
const MOUSE: i32 = -1;

/// For so many seconds after the microphone was pressed, or a dictation program did something, its state is asked for
/// this often: the sound and the light should come at once.
const SOON: f64 = 2.0;
const OFTEN: f64 = 0.05;

/// Seconds on the clock that the compositor's events use as well.
fn clock() -> f64 {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: one time is written.
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut t) };
    t.tv_sec as f64 + t.tv_nsec as f64 * 1e-9
}

/// One press, for PKEYS_PROF: when it was, and when it had been answered. Never which key.
#[derive(Clone, Copy, Default)]
struct Press {
    /// The compositor's own time of it, in milliseconds.
    finger: u32,
    came: f64,
    sent: f64,
    drawn: f64,
}

/// What the app says of its field, until it is done saying it.
#[derive(Default)]
struct Told {
    on: bool,
    /// It was only just entered.
    new: bool,
    kind: (u32, u32),
    /// The text around the cursor, and where the cursor and the other end of what is chosen are in it.
    text: Option<(String, usize, usize)>,
}

struct App {
    conn: Connection,
    qh: QueueHandle<App>,
    surface: wl_surface::WlSurface,
    shell: zwlr_layer_shell_v1::ZwlrLayerShellV1,
    keys: zwp_virtual_keyboard_v1::ZwpVirtualKeyboardV1,
    viewport: Option<wp_viewport::WpViewport>,
    presentation: Option<wp_presentation::WpPresentation>,
    role: Option<ZwlrLayerSurfaceV1>,
    /// What the compositor gave, in its own units. Zero until it has.
    size: (i32, i32),
    scale: f64,
    /// Each output by its number, as large as it is for windows. Those that don't say aren't here.
    screens: Vec<(u32, i32, i32)>,
    /// The compositor says itself which scale is right, so that of the outputs doesn't count.
    told: bool,
    /// What the keys are laid out for.
    fitted: (i32, i32, f64),
    screen: Screen,
    /// Something was drawn that the compositor doesn't have yet.
    owed: bool,
    buzz: Buzz,
    /// Only when it is the keyboard of the desktop.
    place: Option<Place>,
    policy: Policy,
    compose: Compose,
    /// Who makes one. None when the desktop has none, or another program is it.
    methods: Option<(zwp_input_method_manager_v2::ZwpInputMethodManagerV2, wl_seat::WlSeat)>,
    method: Option<zwp_input_method_v2::ZwpInputMethodV2>,
    line: Line,
    /// Committed input-method state (updated on Done): active text field and Done event count.
    im_active: bool,
    im_serial: u32,
    field: Told,
    /// The words of the language that is on, while the keys are shown, and which language that is.
    words: Option<Words>,
    speaks: Option<usize>,
    /// The word that is asked for next, and the file for how it is swiped.
    practice: Option<(String, String)>,
    dictation: dictation::Watch,
    /// When to ask again whether it still listens.
    ask: Option<f64>,
    /// Until when to ask more often.
    soon: f64,
    config: Config,
    look: Look,
    board: Board,
    /// How much of it is below the edge of the screen: 0 is up, 1 is away.
    away: Spring,
    /// The same in whole dp, as the compositor knows it.
    sunk: i32,
    stepped: f64,
    /// When a frame was asked for that hasn't been shown yet.
    waiting: Option<f64>,
    /// A finger did this: it can't wait for the last frame.
    urgent: bool,
    touches: Vec<(i32, f32, f32)>,
    mouse: (f32, f32),
    typed: Vec<Typed>,
    press: Option<Press>,
    prof: bool,
    over: bool,
}

impl App {
    /// What the user chose, or the theme of the system, may be another now.
    fn choose(&mut self) {
        self.config = Config::read();
        self.board.changed |= self.look.paint(self.config.colors());
        self.speaks = None;
        if self.board.choose(&self.config.languages) {
            self.look.cool();
            (self.board.k, self.fitted.0) = (0.0, 0);
        }
    }

    /// Shows on the microphone whether something is being dictated, and lets it be heard, unless it was only `found`.
    fn listen(&mut self, found: bool) {
        let state = self.dictation.state();
        let was = std::mem::replace(&mut self.board.dictation, state);
        if self.config.sounds
            && let Some(s) = sound::due(was, state, found)
        {
            s.play();
        }
        if state != was {
            self.board.changed = true;
            self.soon = 0.0;
        }
        let now = clock();
        let soon = (now < self.soon).then_some(now + OFTEN);
        self.ask = soon.or((state != dictation::Dictation::Off).then_some(now + dictation::AGAIN));
    }

    /// Something is about to change.
    fn listen_closely(&mut self) {
        self.soon = clock() + SOON;
        self.listen(false);
    }

    fn up(&self) -> bool {
        self.role.is_some() && self.away.to == 0.0
    }

    fn follow(&mut self, d: Option<Do>) {
        match d {
            Some(Do::Show) => self.show(),
            Some(Do::Hide) => self.hide(),
            Some(Do::Come) => {
                self.show();
                self.away.jump(0.0);
            }
            Some(Do::Go) => {
                self.hide();
                self.gone();
            }
            None => {}
        }
    }

    fn person(&mut self, what: &str) {
        let d = self.policy.person(what, self.up(), clock());
        self.follow(d);
    }

    fn show(&mut self) {
        self.choose();
        // Shown already, it may be the first to see a change.
        self.listen(!self.up());
        if let Some(p) = &mut self.place {
            p.up(true);
        }
        self.away.go(0.0, 0.0);
        if self.role.is_some() {
            return self.offer();
        }
        let layer = zwlr_layer_shell_v1::Layer::Overlay;
        let role = self.shell.get_layer_surface(&self.surface, None, layer, NAME.into(), &self.qh, ());
        role.set_anchor(Anchor::Bottom | Anchor::Left | Anchor::Right);
        role.set_keyboard_interactivity(KeyboardInteractivity::None);
        self.role = Some(role);
        self.away.jump(1.0);
        self.away.go(0.0, 0.0);
        self.size = (0, 0);
        self.ask_height(self.width());
        if self.compose.field() == Field::Unknown {
            // Nobody will say what is there: most likely nothing yet.
            self.compose.enter(Field::Unknown);
        }
        self.offer();
    }

    /// How wide it will probably be, before the compositor has said so.
    fn width(&self) -> i32 {
        self.screens.first().map_or(414, |s| s.1)
    }

    /// The shape for this width, how many dp a unit of it is, and its height.
    fn shape(&self, w: i32) -> (Shape, f32, i32) {
        // Nobody says which output it is on before it is there, but it is as wide as that. One that is as high as this
        // is wide has just turned, and its new size is still to come.
        let same = self.screens.iter().find(|s| s.1 == w).map(|s| s.2);
        let turned = || self.screens.iter().find(|s| s.2 == w).map(|s| s.1);
        // Another panel may take some of the width.
        let any = || self.screens.first().map(|s| s.2);
        Shape::of(w, same.or_else(turned).or_else(any))
    }

    /// Pixels for one unit of that shape.
    fn unit(&self, w: i32) -> f32 {
        self.scale as f32 * self.shape(w).1
    }

    fn ask_height(&self, w: i32) {
        if let Some(r) = &self.role {
            let h = self.shape(w).2;
            r.set_size(0, h as u32);
            r.set_exclusive_zone(h + self.sunk);
            r.set_margin(0, 0, -self.sunk, 0);
            self.surface.commit();
        }
    }

    fn hide(&mut self) {
        if self.role.is_none() {
            return;
        }
        if let Some(p) = &mut self.place {
            p.up(false);
        }
        self.board.let_all_go();
        self.touches.clear();
        self.away.go(1.0, 0.0);
    }

    fn gone(&mut self) {
        self.surface.attach(None, 0, 0);
        self.surface.commit();
        if let Some(r) = self.role.take() {
            r.destroy();
        }
        (self.waiting, self.size, self.sunk) = (None, (0, 0), 0);
        // Nothing of it stays in memory while it is away.
        self.keep();
        (self.words, self.speaks) = (None, None);
        self.screen.resize(1, 1);
        self.look.forget();
        self.board.page = 0;
        self.fitted.0 = 0;
        self.owed = false;
        self.away.jump(1.0);
        if self.method.is_some() && !self.config.suggestions && !self.config.swipe && self.line.idle() {
            self.unattend();
            self.compose.enter(Field::Unknown);
        }
    }

    fn command(&mut self, what: &str) {
        match what {
            "show" | "hide" => self.person(what),
            "toggle" => self.person(if self.up() { "hide" } else { "show" }),
            "reload" => self.choose(),
            "quit" => self.over = true,
            _ => {
                if let Some((word, file)) = what.strip_prefix("practice ").and_then(|w| w.split_once('\t')) {
                    self.practice = Some((word.into(), file.into()));
                }
                if let Some(word) = what.strip_prefix("forget ")
                    && let Some(w) = &mut self.words
                {
                    w.own().forget(Some(word).filter(|w| !w.is_empty()));
                    self.keep();
                }
                if let Some(fact) = what.strip_prefix("fact ") {
                    match fact {
                        "press" | "key" => self.compose.moved(),
                        _ if self.method.is_none() && fact.starts_with("field") => self.compose.enter(Field::Unknown),
                        _ => {}
                    }
                    self.offer();
                    let d = self.policy.fact(fact, self.up(), clock());
                    self.follow(d);
                }
            }
        }
    }

    fn finger(&mut self, what: Touch, id: i32, at: Option<(f64, f64)>, time: u32) {
        let now = clock();
        let place = self.touches.iter().position(|t| t.0 == id);
        let (x, y) = match (at, place) {
            (Some((x, y)), _) => ((x * self.scale) as f32, (y * self.scale) as f32),
            (None, Some(i)) => (self.touches[i].1, self.touches[i].2),
            _ => return,
        };
        if let Some(i) = place {
            self.touches.remove(i);
        }
        if what != Touch::Up {
            self.touches.push((id, x, y));
        }
        if self.away.to > 0.0 {
            return; // it is leaving
        }
        if what == Touch::Down && self.prof {
            self.press = Some(Press { finger: time, came: now, ..Press::default() });
        }
        self.board.stamp = time;
        self.board.touch(what, id, x, y, now, &mut self.typed);
        // The way of a finger can wait for the next frame of the screen, however often the finger is reported.
        self.urgent |= self.board.changed && !(what == Touch::Move && !self.board.trail().is_empty());
        self.send();
        if what == Touch::Down && self.board.has(id) {
            self.buzz.press();
        }
    }

    /// Sends what was typed, before anything is drawn.
    fn send(&mut self) {
        if self.typed.is_empty() {
            return;
        }
        let now = clock();
        let mut out = vec![];
        for t in std::mem::take(&mut self.typed) {
            let nothing = self.compose.nothing();
            match t {
                Typed::Char(c, 0) => self.compose.write(c, now, &mut out),
                Typed::Key(keymap::BACK, 0) => self.compose.back(now, &mut out),
                Typed::Char(c, with) => {
                    self.compose.unknown(now);
                    if let Some(s) = keymap::stroke(c) {
                        self.line.add(Act::Key(s, with));
                    }
                }
                Typed::Key(code, with) => {
                    if with == 0 {
                        self.compose.key(code, now)
                    } else {
                        self.compose.unknown(now)
                    }
                    self.line.add(Act::Key(Stroke { code, shift: false, group: 0 }, with));
                }
                Typed::Offer(i) => {
                    let word = self.board.offer(i).map(String::from).unwrap_or_default();
                    self.compose.choose(&word, now, &mut out);
                }
                Typed::Clear => self.compose.hide(),
                Typed::Swipe(shift, letter) => self.swiped(shift, letter, now, &mut out),
                Typed::Hide => self.person("hide"),
                Typed::Dictate => {
                    self.dictate();
                    self.compose.unknown(now);
                    self.listen_closely();
                }
            }
            for o in out.drain(..) {
                match o {
                    Out::Back => {
                        let s = Stroke { code: keymap::BACK, shift: false, group: 0 };
                        self.line.add(if nothing { Act::Vain(s) } else { Act::Key(s, 0) });
                    }
                    Out::Char(c) if line::wide(c) => self.line.add(Act::Text(c, self.compose.before(c))),
                    Out::Char(c) => {
                        let more = emoji::needs_colour(c).then_some(emoji::COLOUR);
                        for s in [Some(c), more].into_iter().flatten().filter_map(keymap::stroke) {
                            self.line.add(Act::Key(s, 0));
                        }
                    }
                }
            }
        }
        self.pass();
        let _ = self.conn.flush();
        if let Some(p) = &mut self.press
            && p.sent == 0.0
        {
            p.sent = clock();
        }
        self.offer();
    }

    /// Opens the words of the language that is on now, if they aren't.
    fn speak(&mut self) {
        if self.speaks == Some(self.board.language) {
            return;
        }
        self.keep();
        self.speaks = Some(self.board.language);
        let code = board::LANGUAGES[self.board.language].code;
        let wanted = self.config.suggestions || self.config.swipe;
        let list = if wanted { config::list(code) } else { None };
        self.words = list.and_then(|l| {
            let words = Words::open(&l, self.config.learn.then(|| config::own(code)));
            words.inspect_err(|e| eprintln!("{}: {e}", l.display())).ok()
        });
        if let Some(w) = &self.words {
            w.list().soon();
        }
    }

    /// Writes down the words that were learned.
    fn keep(&mut self) {
        if let Some(Err(e)) = self.words.as_mut().map(|w| w.own().save()) {
            eprintln!("the words of the person: {e}");
        }
    }

    /// Brings Shift and the words above the letters up to date. Whatever was typed is sent already.
    fn offer(&mut self) {
        if !self.up() {
            return self.compose.done.clear();
        }
        let now = clock();
        self.board.sentence(self.compose.sentence());
        self.speak();
        let Some(words) = &mut self.words else {
            self.compose.done.clear();
            self.board.swipes = false;
            return self.board.set_offers(&[], now);
        };
        self.compose.done.drain(..).for_each(|w| words.learn(&w));
        self.board.swipes = self.config.swipe && self.compose.field().takes_words();
        let typing = self.compose.typing();
        if !self.config.suggestions || !self.compose.offers() {
            self.board.set_offers(&[], now);
        } else if typing.is_empty() {
            self.board.set_offers(self.compose.others(), now);
        } else {
            self.board.set_offers(&self.compose.like_typed(words.complete(typing, OFFERS)), now);
        }
    }

    /// Finds the word that a finger wrote in one go.
    fn swiped(&mut self, shift: u8, letter: char, now: f64, out: &mut Vec<Out>) {
        let sent = self.board.behind(Key::Char(letter)).next().is_none();
        let as_sent = if shift > 0 { letter.to_uppercase().next().unwrap_or(letter) } else { letter };
        let found = self.words.as_mut().map_or(vec![], |w| {
            let (places, width) = self.board.places(w.list().letters());
            if let Some((word, file)) = self.practice.take() {
                let line = practice::line(&word, w.list().letters(), &places, width, &self.board.way);
                practice::write(&file, &line).unwrap_or_else(|e| eprintln!("{file}: {e}"));
            }
            w.read(&places, width, &self.board.way, OFFERS + 1)
        });
        if self.prof {
            eprintln!("swipe: {} points, read in {:.2} ms", self.board.way.len(), (clock() - now) * 1000.0);
        }
        if found.is_empty() && !sent {
            self.compose.write(as_sent, now, out);
        }
        self.compose.swipe(&found, shift, sent.then_some(as_sent), now, out);
    }

    /// Sends what doesn't have to wait.
    fn pass(&mut self) {
        let now = clock();
        while let Some(a) = self.line.next(now, self.im_active, |since, before| self.compose.shows(since, before)) {
            match (a, &self.method) {
                (Act::Text(c, _), Some(m)) if self.im_active => {
                    m.commit_string(c.into());
                    m.commit(self.im_serial);
                    self.conn.display().sync(&self.qh, Sent(self.im_serial));
                    self.line.asked(c, self.im_serial);
                }
                (Act::Text(c, _), _) => {
                    if let Some(s) = keymap::stroke(c) {
                        self.stroke(s, 0);
                        self.line.keyed(now);
                    }
                }
                (Act::Vain(s), _) => self.stroke(s, 0),
                (Act::Key(s, with), _) => {
                    self.stroke(s, with);
                    self.line.keyed(now);
                }
            }
        }
    }

    /// There can be only one input method. Who wants neither words nor swipes may have another, so then this is it only
    /// from when the emoji are opened until the keyboard is away.
    fn attend(&mut self) {
        if self.method.is_none()
            && let Some((m, seat)) = &self.methods
            && (self.config.suggestions || self.config.swipe || self.role.is_some() && self.board.page >= EMOJI)
        {
            self.im_serial = 0;
            self.method = Some(m.get_input_method(seat, &self.qh, ()));
        }
    }

    fn unattend(&mut self) {
        if let Some(m) = self.method.take() {
            m.destroy();
        }
        self.im_active = false;
        self.field = Told::default();
        self.line.lost();
    }

    fn stroke(&self, s: Stroke, with: u32) {
        // Ctrl+С on the Russian page is the Ctrl+C that apps know: the same key, in Latin.
        let group = if with & (keymap::CTRL | keymap::ALT | keymap::SUPER) != 0 { 0 } else { s.group };
        let with = with | if s.shift { keymap::SHIFT } else { 0 };
        let time = (clock() * 1000.0) as u64 as u32;
        let other = with != 0 || group != 0;
        if other {
            self.keys.modifiers(with, 0, 0, group);
        }
        self.keys.key(time, s.code, 1);
        self.keys.key(time, s.code, 0);
        if other {
            self.keys.modifiers(0, 0, 0, 0);
        }
    }

    /// The app has said all it wanted to say of its field.
    fn heard(&mut self) {
        let kind = if self.field.on { Field::of(self.field.kind.0, self.field.kind.1) } else { Field::Unknown };
        if std::mem::take(&mut self.field.new) {
            self.compose.enter(kind);
            self.line.enter();
        }
        self.compose.kind(kind);
        // Some fields want small letters only: names of users, for one.
        self.compose.capitals = self.config.capitals && self.field.kind.0 & 0x8 == 0;
        if let Some((text, cursor, other)) = self.field.text.take() {
            let around = (cursor == other).then(|| text.split_at_checked(cursor)).flatten();
            self.compose.heard(around, clock());
        }
        self.offer();
    }

    /// Dictation is another program's work; this only starts it, and nothing waits for it.
    fn dictate(&self) {
        let run = std::process::Command::new("sh").arg("-c").arg(&self.config.dictation).stdin(Stdio::null()).spawn();
        match run {
            // Someone has to ask how it ended, or it stays in the list of processes.
            Ok(mut child) => drop(std::thread::spawn(move || child.wait())),
            Err(e) => eprintln!("dictation: {e}"),
        }
    }

    /// In pixels.
    fn pixels(&self) -> (i32, i32) {
        let of = |v: i32| (v as f64 * self.scale).round() as i32;
        (of(self.size.0), of(self.size.1))
    }

    fn draw(&mut self, now: f64) -> Result<(), String> {
        if self.role.is_none() || self.size.0 == 0 {
            return Ok(());
        }
        let (w, h) = self.pixels();
        if self.fitted != (w, h, self.scale) {
            self.fitted = (w, h, self.scale);
            self.screen.resize(w, h);
            self.look.forget();
            self.board.fit((w, h), self.unit(self.size.0), self.shape(self.size.0).0);
            self.look.warm(&mut self.board, (w, h))?;
        }
        let moving = self.away.moving();
        if !(moving || self.board.changed || self.owed || (self.away.x == 0.0 && self.sunk != 0)) {
            return Ok(());
        }
        match self.waiting {
            // The screen is off, and nothing is shown until it isn't.
            Some(since) if moving && now - since > 0.25 => {
                let to = self.away.to;
                self.away.jump(to);
                self.board.changed = true;
                if to > 0.0 {
                    self.gone();
                }
                return Ok(());
            }
            Some(_) if !self.urgent => return Ok(()),
            _ => {}
        }
        // A movement starts with its first frame, however long that took to come.
        let dt = if self.stepped == 0.0 { 1.0 / 60.0 } else { (now - self.stepped).min(0.05) };
        self.stepped = if moving { now } else { 0.0 };
        self.away.step(dt as f32);
        if self.away.x >= 1.0 && self.away.to >= 1.0 {
            self.gone();
            return Ok(());
        }
        if self.board.changed {
            for r in self.look.draw(&mut self.screen.picture, &self.board) {
                self.screen.changed(r);
            }
            self.screen.trail(self.board.trail(), self.look.accent(), self.board.k);
            self.owed = true;
        }
        (self.board.changed, self.urgent) = (false, false);
        if self.owed {
            self.owed = !self.screen.attach(&self.surface, &self.qh).map_err(|e| e.to_string())?;
        }
        // The compositor moves it: the picture stays the same. A little of it is always on the screen, or no frame
        // would ever be done.
        let sunk = ((self.away.x * self.size.1 as f32).round() as i32).clamp(0, self.size.1 - 1);
        if sunk != self.sunk
            && let Some(r) = &self.role
        {
            self.sunk = sunk;
            r.set_margin(0, 0, -sunk, 0);
            // The room it takes is this and the margin together. The app gets it back at once, not after the movement.
            r.set_exclusive_zone(if self.away.to > 0.0 { sunk } else { self.size.1 + sunk });
        }
        if self.waiting.is_none() {
            self.surface.frame(&self.qh, ());
            self.waiting = Some(now);
        }
        if let Some(v) = &self.viewport {
            v.set_destination(self.size.0, self.size.1);
        } else {
            self.surface.set_buffer_scale(self.scale.round() as i32);
        }
        let press = self.press.take();
        if let (Some(p), Some(_)) = (&self.presentation, press) {
            // Filled in with the time below: the answer comes later, through the queue.
            let drawn = Press { drawn: clock(), ..press.unwrap_or_default() };
            p.feedback(&self.surface, &self.qh, drawn);
        }
        self.surface.commit();
        Ok(())
    }

    /// The letters only depend on the scale and the unit, so they can be there before the keys are.
    fn warm(&mut self) -> Result<(), String> {
        let (k, w) = (self.scale, self.width());
        let (shape, _, h) = self.shape(w);
        let size = ((w as f64 * k) as i32, (h as f64 * k) as i32);
        self.board.fit(size, self.unit(w), shape);
        self.look.warm(&mut self.board, size)
    }

    /// Milliseconds until something has to happen by itself.
    fn sleep(&self, now: f64) -> i32 {
        let stuck = (self.away.moving()).then_some(self.waiting).flatten().map(|t| t + 0.26);
        let next = self
            .board
            .next()
            .into_iter()
            .chain(self.policy.next())
            .chain(stuck)
            .chain(self.ask)
            .chain(self.line.until)
            .min_by(f64::total_cmp);
        next.map_or(-1, |t| ((t - now) * 1000.0).ceil().max(0.0) as i32)
    }
}

impl Dispatch<zwlr_layer_surface_v1::ZwlrLayerSurfaceV1, ()> for App {
    fn event(
        s: &mut App,
        r: &ZwlrLayerSurfaceV1,
        e: zwlr_layer_surface_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<App>,
    ) {
        if s.role.as_ref() != Some(r) {
            return;
        }
        match e {
            zwlr_layer_surface_v1::Event::Configure { serial, width, height: h } => {
                r.ack_configure(serial);
                let (w, h) = (width as i32, h as i32);
                if h != s.shape(w).2 {
                    // Turned on its side, or back.
                    return s.ask_height(w);
                }
                if s.size != (w, h) {
                    s.size = (w, h);
                    s.board.changed = true;
                    s.urgent = true;
                }
            }
            zwlr_layer_surface_v1::Event::Closed => s.gone(),
            _ => {}
        }
    }
}

impl Dispatch<wl_touch::WlTouch, ()> for App {
    fn event(s: &mut App, _: &wl_touch::WlTouch, e: wl_touch::Event, _: &(), _: &Connection, _: &QueueHandle<App>) {
        match e {
            wl_touch::Event::Down { time, id, x, y, .. } => s.finger(Touch::Down, id, Some((x, y)), time),
            wl_touch::Event::Motion { time, id, x, y } => s.finger(Touch::Move, id, Some((x, y)), time),
            wl_touch::Event::Up { time, id, .. } => s.finger(Touch::Up, id, None, time),
            wl_touch::Event::Cancel => {
                s.touches.clear();
                s.board.let_all_go();
            }
            _ => {}
        }
    }
}

impl Dispatch<wl_pointer::WlPointer, ()> for App {
    fn event(
        s: &mut App,
        _: &wl_pointer::WlPointer,
        e: wl_pointer::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<App>,
    ) {
        match e {
            wl_pointer::Event::Enter { surface_x, surface_y, .. } => s.mouse = (surface_x as f32, surface_y as f32),
            wl_pointer::Event::Motion { time, surface_x, surface_y } => {
                s.mouse = (surface_x as f32, surface_y as f32);
                if s.touches.iter().any(|t| t.0 == MOUSE) {
                    s.finger(Touch::Move, MOUSE, Some((surface_x, surface_y)), time);
                }
            }
            wl_pointer::Event::Button { time, button: 0x110, state, .. } => {
                let down = state == WEnum::Value(wl_pointer::ButtonState::Pressed);
                let at = Some((s.mouse.0 as f64, s.mouse.1 as f64));
                s.finger(if down { Touch::Down } else { Touch::Up }, MOUSE, at, time);
            }
            _ => {}
        }
    }
}

impl Dispatch<wl_seat::WlSeat, ()> for App {
    fn event(_: &mut App, seat: &wl_seat::WlSeat, e: wl_seat::Event, _: &(), _: &Connection, qh: &QueueHandle<App>) {
        // ponytail: asked for once each time the seat changes; a device that comes and goes leaves a dead object.
        if let wl_seat::Event::Capabilities { capabilities: WEnum::Value(c) } = e {
            if c.contains(wl_seat::Capability::Touch) {
                seat.get_touch(qh, ());
            }
            if c.contains(wl_seat::Capability::Pointer) {
                seat.get_pointer(qh, ());
            }
        }
    }
}

impl Dispatch<wl_callback::WlCallback, ()> for App {
    fn event(
        s: &mut App,
        _: &wl_callback::WlCallback,
        _: wl_callback::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<App>,
    ) {
        s.waiting = None;
    }
}

/// The compositor has read the text that was meant for this state of the field.
struct Sent(u32);

impl Dispatch<wl_callback::WlCallback, Sent> for App {
    fn event(
        s: &mut App,
        _: &wl_callback::WlCallback,
        _: wl_callback::Event,
        meant: &Sent,
        _: &Connection,
        _: &QueueHandle<App>,
    ) {
        s.line.read(meant.0, s.im_serial);
        s.pass();
    }
}

impl Dispatch<wl_output::WlOutput, ()> for App {
    fn event(s: &mut App, _: &wl_output::WlOutput, e: wl_output::Event, _: &(), _: &Connection, _: &QueueHandle<App>) {
        if let wl_output::Event::Scale { factor } = e
            && !s.told
        {
            s.scale = s.scale.max(factor as f64);
        }
    }
}

impl Dispatch<zxdg_output_v1::ZxdgOutputV1, u32> for App {
    fn event(
        s: &mut App,
        _: &zxdg_output_v1::ZxdgOutputV1,
        e: zxdg_output_v1::Event,
        id: &u32,
        _: &Connection,
        _: &QueueHandle<App>,
    ) {
        if let zxdg_output_v1::Event::LogicalSize { width: w, height: h } = e {
            match s.screens.iter_mut().find(|o| o.0 == *id) {
                Some(o) => *o = (*id, w, h),
                None => s.screens.push((*id, w, h)),
            }
            // It may come after the new width has, and then another shape may be right.
            if s.size.0 > 0 {
                s.fitted.0 = 0;
                s.board.changed = true;
                if s.shape(s.size.0).2 != s.size.1 {
                    s.ask_height(s.size.0);
                }
            }
        }
    }
}

impl Dispatch<wp_fractional_scale_v1::WpFractionalScaleV1, ()> for App {
    fn event(
        s: &mut App,
        _: &wp_fractional_scale_v1::WpFractionalScaleV1,
        e: wp_fractional_scale_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<App>,
    ) {
        if let wp_fractional_scale_v1::Event::PreferredScale { scale } = e {
            (s.scale, s.told) = (scale as f64 / 120.0, true);
            s.board.changed = true;
        }
    }
}

impl Dispatch<wp_presentation_feedback::WpPresentationFeedback, Press> for App {
    fn event(
        _: &mut App,
        _: &wp_presentation_feedback::WpPresentationFeedback,
        e: wp_presentation_feedback::Event,
        p: &Press,
        _: &Connection,
        _: &QueueHandle<App>,
    ) {
        if let wp_presentation_feedback::Event::Presented { tv_sec_lo, tv_nsec, .. } = e {
            let shown = tv_sec_lo as f64 + tv_nsec as f64 * 1e-9;
            let ms = |t: f64| (t - p.came) * 1000.0;
            // The compositor counts in 32 bits. From a test's own pointer the time means nothing.
            let late = ((p.came * 1000.0) as u64 as u32).wrapping_sub(p.finger);
            let late = if late < 1000 { late.to_string() } else { "?".into() };
            let sent = if p.sent > 0.0 { format!("{:.2}", ms(p.sent)) } else { "on release".into() };
            eprintln!(
                "press: reached us after {late} ms; then key sent {sent}, frame begun {:.2}, on the screen {:.2} ms",
                ms(p.drawn),
                ms(shown)
            );
        }
    }
}

impl Dispatch<zwp_input_method_v2::ZwpInputMethodV2, ()> for App {
    fn event(
        s: &mut App,
        _: &zwp_input_method_v2::ZwpInputMethodV2,
        e: zwp_input_method_v2::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<App>,
    ) {
        use zwp_input_method_v2::Event;
        match e {
            Event::Activate => s.field = Told { on: true, new: true, ..Told::default() },
            Event::Deactivate => s.field = Told { new: true, ..Told::default() },
            Event::SurroundingText { text, cursor, anchor } => {
                s.field.text = Some((text, cursor as usize, anchor as usize));
            }
            Event::ContentType { hint, purpose } => {
                // Values that this version of the protocol doesn't know could mean a secret.
                let number = |v: WEnum<_>, f: fn(_) -> u32| if let WEnum::Value(v) = v { f(v) } else { 8 };
                let hint = match hint {
                    WEnum::Value(h) => h.bits(),
                    WEnum::Unknown(h) => h,
                };
                s.field.kind = (hint, number(purpose, |p| p as u32));
            }
            Event::Done => {
                s.im_serial = s.im_serial.wrapping_add(1);
                s.im_active = s.field.on;
                s.heard();
                s.pass();
            }
            Event::Unavailable => {
                eprintln!("another input method is there: words are only guessed from what is typed here");
                s.methods = None;
                s.unattend();
                s.pass();
            }
            _ => {}
        }
    }
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for App {
    fn event(
        _: &mut App,
        _: &wl_registry::WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<App>,
    ) {
    }
}
delegate_noop!(App: ignore wl_surface::WlSurface);
delegate_noop!(App: ignore wp_presentation::WpPresentation);
delegate_noop!(App: wl_compositor::WlCompositor);
delegate_noop!(App: zwlr_layer_shell_v1::ZwlrLayerShellV1);
delegate_noop!(App: zwp_input_method_manager_v2::ZwpInputMethodManagerV2);
delegate_noop!(App: zwp_virtual_keyboard_manager_v1::ZwpVirtualKeyboardManagerV1);
delegate_noop!(App: zwp_virtual_keyboard_v1::ZwpVirtualKeyboardV1);
delegate_noop!(App: zxdg_output_manager_v1::ZxdgOutputManagerV1);
delegate_noop!(App: wp_viewporter::WpViewporter);
delegate_noop!(App: wp_viewport::WpViewport);
delegate_noop!(App: wp_fractional_scale_manager_v1::WpFractionalScaleManagerV1);

fn give_keymap(keys: &zwp_virtual_keyboard_v1::ZwpVirtualKeyboardV1) -> std::io::Result<()> {
    let text = keymap::text() + "\0";
    // SAFETY: a new descriptor, which nobody else has.
    let mut file = unsafe {
        let fd = libc::memfd_create(c"pkeys".as_ptr(), libc::MFD_CLOEXEC);
        if fd < 0 {
            return Err(std::io::Error::last_os_error());
        }
        std::fs::File::from_raw_fd(fd)
    };
    file.write_all(text.as_bytes())?;
    keys.keymap(wl_keyboard::KeymapFormat::XkbV1 as u32, file.as_fd(), text.len() as u32);
    Ok(())
}

fn need<I>(g: &GlobalList, qh: &QueueHandle<App>, most: u32) -> Result<I, String>
where
    I: Proxy + 'static,
    App: Dispatch<I, ()>,
{
    g.bind(qh, 1..=most, ()).map_err(|e| format!("{}: {e}", I::interface().name))
}

/// Nothing to read, or no room to write, is no failure: the next round goes on with it.
fn idle(r: Result<(), WaylandError>) -> Result<(), String> {
    match r {
        Err(WaylandError::Io(e)) if e.kind() == std::io::ErrorKind::WouldBlock => Ok(()),
        r => r.map_err(|e| e.to_string()),
    }
}

/// Says when another theme of the system is put in place.
fn watch() -> std::io::Result<std::fs::File> {
    // SAFETY: a new descriptor, which nobody else has.
    let file = unsafe {
        let fd = libc::inotify_init1(libc::IN_CLOEXEC | libc::IN_NONBLOCK);
        if fd < 0 {
            return Err(std::io::Error::last_os_error());
        }
        std::fs::File::from_raw_fd(fd)
    };
    let path = std::ffi::CString::new(config::themes().into_os_string().into_vec())?;
    // SAFETY: reads a string that ends with a zero. Where there is no Omarchy, this fails and nothing ever comes.
    unsafe { libc::inotify_add_watch(file.as_raw_fd(), path.as_ptr(), libc::IN_MOVED_TO | libc::IN_CREATE) };
    Ok(file)
}

fn run(socket: UnixDatagram, shown: bool, place: Option<Place>, dictation: dictation::Watch) -> Result<(), String> {
    let text = |e: &dyn std::fmt::Display| e.to_string();
    let conn = Connection::connect_to_env().map_err(|e| text(&e))?;
    let (globals, mut queue) = registry_queue_init::<App>(&conn).map_err(|e| text(&e))?;
    let qh = queue.handle();
    let compositor: wl_compositor::WlCompositor = need(&globals, &qh, 4)?;
    let shell = need(&globals, &qh, 4)?;
    let seat: wl_seat::WlSeat = need(&globals, &qh, 5)?;
    let maker: zwp_virtual_keyboard_manager_v1::ZwpVirtualKeyboardManagerV1 = need(&globals, &qh, 1)?;
    let keys = maker.create_virtual_keyboard(&seat, &qh, ());
    give_keymap(&keys).map_err(|e| text(&e))?;
    let config = Config::read();
    // It listens to what the field is and what is written there, and writes emoji. Letters go by the virtual keyboard.
    let methods = need(&globals, &qh, 1).ok().map(|m| (m, seat.clone()));
    let sizes = need::<zxdg_output_manager_v1::ZxdgOutputManagerV1>(&globals, &qh, 3).ok();
    globals.contents().with_list(|l| {
        for g in l.iter().filter(|g| g.interface == "wl_output") {
            let o = globals.registry().bind::<wl_output::WlOutput, _, _>(g.name, g.version.min(2), &qh, ());
            if let Some(s) = &sizes {
                s.get_xdg_output(&o, &qh, g.name);
            }
        }
    });
    let surface = compositor.create_surface(&qh, ());
    let viewport =
        need::<wp_viewporter::WpViewporter>(&globals, &qh, 1).ok().map(|v| v.get_viewport(&surface, &qh, ()));
    if viewport.is_some()
        && let Ok(f) = need::<wp_fractional_scale_manager_v1::WpFractionalScaleManagerV1>(&globals, &qh, 1)
    {
        f.get_fractional_scale(&surface, &qh, ());
    }
    let shm: wl_shm::WlShm = need(&globals, &qh, 1)?;
    let mut board = Board::default();
    board.choose(&config.languages);
    let mut app = App {
        shell,
        keys,
        viewport,
        presentation: need(&globals, &qh, 1).ok(),
        role: None,
        size: (0, 0),
        scale: 1.0,
        screens: vec![],
        told: false,
        fitted: (0, 0, 0.0),
        screen: Screen::new(shm),
        owed: false,
        buzz: Buzz::default(),
        look: Look::new(config.colors()),
        config,
        place,
        policy: Policy::default(),
        compose: Compose::default(),
        methods,
        method: None,
        line: Line::default(),
        im_active: false,
        im_serial: 0,
        field: Told::default(),
        words: None,
        speaks: None,
        practice: None,
        dictation,
        ask: None,
        soon: 0.0,
        board,
        away: Spring::new(1.0, 22.0, 0.002),
        sunk: 0,
        stepped: 0.0,
        waiting: None,
        urgent: false,
        touches: vec![],
        mouse: (0.0, 0.0),
        typed: vec![],
        press: None,
        prof: std::env::var_os("PKEYS_PROF").is_some(),
        over: false,
        surface,
        qh,
        conn: conn.clone(),
    };
    app.attend();
    // The outputs say their scale and size.
    queue.roundtrip(&mut app).map_err(|e| text(&e))?;
    app.warm()?;
    app.buzz.look();
    let mut themes = watch().map_err(|e| text(&e))?;
    if shown {
        app.show();
    }
    while !app.over {
        queue.dispatch_pending(&mut app).map_err(|e| text(&e))?;
        let now = clock();
        app.board.tick(now, &mut app.typed);
        app.send();
        app.attend();
        if app.line.until.is_some_and(|t| now >= t) {
            app.pass();
        }
        let d = app.policy.tick(app.up(), now);
        app.follow(d);
        if app.ask.is_some_and(|t| now >= t) {
            app.ask = None;
            // Hidden, it asks when it is shown.
            if app.up() {
                app.listen(false);
            }
        }
        // The session may set its scale only after this has started, and the screen may turn while it is hidden.
        if app.role.is_none() && app.board.k != app.unit(app.width()) {
            app.warm()?;
        }
        app.draw(now)?;
        idle(conn.flush())?;
        let Some(read) = queue.prepare_read() else {
            continue;
        };
        let on = |fd| libc::pollfd { fd, events: libc::POLLIN, revents: 0 };
        let (words, files) = app.place.as_ref().map_or((-1, -1), |p| (p.socket.as_raw_fd(), p.fd()));
        // The kernel leaves out what is -1.
        let fds = [
            read.connection_fd().as_raw_fd(),
            socket.as_raw_fd(),
            themes.as_raw_fd(),
            words,
            files,
            app.dictation.fd(),
        ];
        let mut all = fds.map(on);
        // SAFETY: a list of six.
        unsafe { libc::poll(all.as_mut_ptr(), 6, app.sleep(clock())) };
        if all[0].revents != 0 {
            idle(read.read().map(|_| ()))?;
        } else {
            drop(read);
        }
        if all[2].revents != 0 {
            while themes.read(&mut [0; 4096]).is_ok_and(|n| n > 0) {}
            app.choose();
        }
        if all[5].revents != 0 {
            app.dictation.heard();
            if app.up() {
                // A program that is just starting may not answer yet.
                app.listen_closely();
            }
        }
        let mut word = [0; 4096];
        while let Ok(n) = socket.recv(&mut word) {
            app.command(&String::from_utf8_lossy(&word[..n]));
        }
        while let Some(Ok(n)) = app.place.as_ref().map(|p| p.socket.recv(&mut word)) {
            app.person(String::from_utf8_lossy(&word[..n]).trim());
        }
        if all[4].revents != 0
            && let Some(p) = &mut app.place
        {
            p.check().unwrap_or_else(|e| eprintln!("the desktop's own keyboard: {e}"));
        }
    }
    app.keep();
    Ok(())
}

fn main() {
    let word = std::env::args().nth(1).unwrap_or_default();
    let dir = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).unwrap_or("/tmp".into());
    let path = dir.join("pkeys.sock");
    let tell = |what: &str| UnixDatagram::unbound().and_then(|s| s.send_to(what.as_bytes(), &path)).is_ok();
    let done = match word.as_str() {
        "" | "--hidden" | "--desktop" => {
            if tell(if word.is_empty() { "show" } else { "" }) {
                return; // it runs already
            }
            let _ = std::fs::remove_file(&path);
            let socket = UnixDatagram::bind(&path).and_then(|s| s.set_nonblocking(true).map(|_| s));
            let r = socket.map_err(|e| format!("{}: {e}", path.display())).and_then(|s| {
                let place = (word == "--desktop").then(|| Place::take(&dir)).transpose();
                let place = place.map_err(|e| format!("the desktop's own keyboard: {e}"))?;
                run(s, word.is_empty(), place, dictation::Watch::new(&dir).map_err(|e| e.to_string())?)
            });
            let _ = std::fs::remove_file(&path);
            r
        }
        "show" | "hide" | "toggle" | "quit" => tell(&word).then_some(()).ok_or("it isn't running".into()),
        // What labwc tells its listener. That one has to be there before the screen is, so it is a program of its own.
        "listen" => {
            for line in std::io::stdin().lines().map_while(Result::ok) {
                tell(&format!("fact {line}"));
            }
            Ok(())
        }
        "theme" => match std::env::args().nth(2) {
            Some(theme) => config::choose(&theme).map(|_| {
                tell("reload");
            }),
            None => {
                println!("{} (of {})", Config::read().theme, config::THEMES.join(", "));
                Ok(())
            }
        },
        // The program that runs has the words of one language in memory; all of them are in files.
        "forget" => {
            let which = std::env::args().nth(2);
            tell(&format!("forget {}", which.as_deref().unwrap_or_default()));
            config::forget(which.as_deref()).map_err(|e| format!("the words of the person: {e}"))
        }
        "practice" => practice::run(&std::env::args().skip(2).collect::<Vec<_>>(), tell),
        "enable" | "disable" | "session" => std::env::current_exe()
            .and_then(|me| {
                let script = include_str!("desktop.sh");
                Err(std::process::Command::new("sh").args(["-c", script, "pkeys"]).arg(me).arg(&word).exec())
            })
            .map_err(|e: std::io::Error| e.to_string()),
        "--version" => {
            println!("pkeys {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        _ => {
            Err("usage: pkeys [enable|disable|show|hide|toggle|theme [NAME]|forget [WORD]|quit|--hidden|--version]"
                .into())
        }
    };
    if let Err(e) = done {
        eprintln!("pkeys: {e}");
        std::process::exit(1);
    }
}
