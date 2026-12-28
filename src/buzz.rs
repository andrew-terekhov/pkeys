// SPDX-License-Identifier: AGPL-3.0-or-later
//! A short buzz for each key, by feedbackd, which knows whether the user wants it. It is asked over D-Bus with
//! the few bytes that this takes: a library for it would be larger than the rest of pkeys.

use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;

#[derive(Default)]
pub struct Buzz {
    bus: Option<UnixStream>,
    motor: bool,
    looked: u8,
    serial: u32,
}

/// The bytes of a message, each kind of value at a multiple of its size.
#[derive(Default)]
struct Bytes(Vec<u8>);

impl Bytes {
    fn pad(&mut self, to: usize) {
        self.0.resize(self.0.len().next_multiple_of(to), 0);
    }
    fn number(&mut self, v: u32) {
        self.pad(4);
        self.0.extend(v.to_le_bytes());
    }
    fn text(&mut self, s: &str) {
        self.number(s.len() as u32);
        self.0.extend(s.as_bytes());
        self.0.push(0);
    }
    /// The type of what follows.
    fn kind(&mut self, s: &str) {
        self.0.push(s.len() as u8);
        self.0.extend(s.as_bytes());
        self.0.push(0);
    }
}

/// A call that wants no answer unless `answer`.
fn call(serial: u32, answer: bool, [to, path, interface, name]: [&str; 4], kind: &str, body: &[u8]) -> Vec<u8> {
    let mut fields = Bytes::default();
    for (code, sort, v) in [(1, "o", path), (2, "s", interface), (3, "s", name), (6, "s", to)] {
        fields.pad(8);
        fields.0.push(code);
        fields.kind(sort);
        fields.text(v);
    }
    if !kind.is_empty() {
        fields.pad(8);
        fields.0.push(8);
        fields.kind("g");
        fields.kind(kind);
    }
    // Little endian, a call, whether to answer, version 1. The fields start at a multiple of eight, as they did above.
    let mut m = Bytes(vec![b'l', 1, !answer as u8, 1]);
    m.number(body.len() as u32);
    m.number(serial);
    m.number(fields.0.len() as u32);
    m.0.extend(fields.0);
    m.pad(8);
    m.0.extend(body);
    m.0
}

/// How strong and how long, in milliseconds. The keyboard of Orchard has 0.8 for as long on an iPhone XR: this is a
/// third softer.
const STRENGTH: f64 = 0.52;
const LENGTH: u32 = 18;

/// `Vibrate(app, [(strength, length)])`. The user's profile counts for it as for any other feedback.
fn press(serial: u32) -> Vec<u8> {
    let mut b = Bytes::default();
    b.text("pkeys");
    b.number(12); // the bytes of the list: one number of eight and one of four
    b.pad(8);
    b.0.extend(STRENGTH.to_le_bytes());
    b.number(LENGTH);
    let to = ["org.sigxcpu.Feedback", "/org/sigxcpu/Feedback", "org.sigxcpu.Feedback.Haptic", "Vibrate"];
    call(serial, false, to, "sa(du)", &b.0)
}

/// Whether udev knows an input device that buzzes. Without one feedbackd isn't started for nothing.
fn motor() -> bool {
    let all = std::fs::read_dir("/run/udev/data").into_iter().flatten().flatten();
    all.filter(|e| e.file_name().to_string_lossy().starts_with("c13:"))
        .filter_map(|e| std::fs::read_to_string(e.path()).ok())
        .any(|t| t.lines().any(|l| l == "E:FEEDBACKD_TYPE=vibra"))
}

fn connect() -> std::io::Result<UnixStream> {
    let said = std::env::var("DBUS_SESSION_BUS_ADDRESS").unwrap_or_default();
    let path = said.split(';').find_map(|a| a.strip_prefix("unix:path=")).and_then(|p| p.split(',').next());
    let usual = Path::new(&std::env::var_os("XDG_RUNTIME_DIR").unwrap_or_default()).join("bus");
    let mut s = UnixStream::connect(path.map_or(usual, Into::into))?;
    s.set_read_timeout(Some(Duration::from_millis(200)))?;
    // SAFETY: only asks for a number.
    let me: String = unsafe { libc::getuid() }.to_string().bytes().map(|b| format!("{b:02x}")).collect();
    s.write_all(format!("\0AUTH EXTERNAL {me}\r\n").as_bytes())?;
    let mut answer = [0; 256];
    let n = s.read(&mut answer)?;
    if !answer[..n].starts_with(b"OK") {
        return Err(std::io::Error::other("the bus doesn't let us in"));
    }
    let bus = "org.freedesktop.DBus";
    let hello = call(1, true, [bus, "/org/freedesktop/DBus", bus, "Hello"], "", &[]);
    s.write_all(&[b"BEGIN\r\n", &hello[..]].concat())?;
    s.set_nonblocking(true)?;
    Ok(s)
}

impl Buzz {
    /// At the start, so that the first key needn't wait, and once more at that key: the driver may come later.
    pub fn look(&mut self) {
        if !self.motor && self.looked < 2 {
            self.looked += 1;
            self.motor = motor();
        }
        if self.motor && self.bus.is_none() {
            (self.bus, self.serial) = (connect().ok(), 1);
        }
    }

    pub fn press(&mut self) {
        self.look();
        let Some(s) = &mut self.bus else { return };
        // The greeting of the bus, and whatever else it says.
        let mut waste = [0; 512];
        while s.read(&mut waste).is_ok_and(|n| n > 0) {}
        self.serial = self.serial.wrapping_add(1).max(1);
        if s.write_all(&press(self.serial)).is_err() {
            self.bus = None; // the next key tries again
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_message_is_laid_out_as_dbus_wants() {
        let m = press(2);
        let number = |at: usize| u32::from_le_bytes(m[at..at + 4].try_into().unwrap()) as usize;
        assert_eq!(&m[..4], [b'l', 1, 1, 1]);
        let body = (16 + number(12)).next_multiple_of(8);
        assert_eq!(m.len(), body + number(4));
        assert_eq!(m[m.len() - 12..], [&STRENGTH.to_le_bytes()[..], &LENGTH.to_le_bytes()].concat());
        assert_eq!((m.len() - 12 - body) % 8, 0);
        assert_eq!(number(body), 5);
        assert_eq!(&m[body + 4..body + 10], b"pkeys\0");
    }
}
