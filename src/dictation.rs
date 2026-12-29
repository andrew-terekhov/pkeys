// SPDX-License-Identifier: AGPL-3.0-or-later
//! Whether something is being dictated now, whoever started it.
//!
//! voxtype writes its state to a file. tinyasr-dictate has a socket while it works, which answers `status`. The kernel
//! says when either comes or goes; the socket is asked again now and then, but only while it is there.

use std::io::{Read, Write};
use std::os::fd::{AsRawFd, FromRawFd, RawFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Seconds between two questions.
pub const AGAIN: f64 = 0.25;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Dictation {
    #[default]
    Off,
    /// It listens.
    On,
    /// It no longer listens; the text is still to come.
    Busy,
}

pub struct Watch {
    file: std::fs::File,
    dir: PathBuf,
}

impl Watch {
    /// `dir` is where programs keep what lasts as long as the session.
    pub fn new(dir: &Path) -> std::io::Result<Watch> {
        // SAFETY: a new descriptor, which nobody else has.
        let file = unsafe {
            let fd = libc::inotify_init1(libc::IN_CLOEXEC | libc::IN_NONBLOCK);
            if fd < 0 {
                return Err(std::io::Error::last_os_error());
            }
            std::fs::File::from_raw_fd(fd)
        };
        let w = Watch { file, dir: dir.into() };
        w.add();
        Ok(w)
    }

    /// The folders may come later than this does. Watching one twice is watching it once.
    fn add(&self) {
        let new = libc::IN_CREATE | libc::IN_MOVED_TO | libc::IN_ONLYDIR;
        let any = new | libc::IN_CLOSE_WRITE | libc::IN_DELETE;
        for (name, what) in [("", new), ("voxtype", any), ("tinyasr-dictate", any)] {
            if let Ok(path) = std::ffi::CString::new(self.dir.join(name).as_os_str().as_bytes()) {
                // SAFETY: reads a string that ends with a zero. Fails where there is no such folder.
                unsafe { libc::inotify_add_watch(self.file.as_raw_fd(), path.as_ptr(), what) };
            }
        }
    }

    pub fn fd(&self) -> RawFd {
        self.file.as_raw_fd()
    }

    pub fn heard(&mut self) {
        while self.file.read(&mut [0; 4096]).is_ok_and(|n| n > 0) {}
        self.add();
    }

    fn ask(&self) -> std::io::Result<String> {
        let mut s = UnixStream::connect(self.dir.join("tinyasr-dictate/socket"))?;
        // It answers at once, or the keys would wait.
        s.set_read_timeout(Some(Duration::from_millis(30)))?;
        s.write_all(b"status\n")?;
        let mut answer = String::new();
        s.take(64).read_to_string(&mut answer)?;
        Ok(answer)
    }

    pub fn state(&self) -> Dictation {
        let file = std::fs::read_to_string(self.dir.join("voxtype/state")).unwrap_or_default();
        match (of(&file), of(&self.ask().unwrap_or_default())) {
            (Dictation::Off, other) => other,
            (one, _) => one,
        }
    }
}

fn of(word: &str) -> Dictation {
    match word.trim() {
        "recording" | "streaming" => Dictation::On,
        "transcribing" | "recognizing" | "typing" => Dictation::Busy,
        _ => Dictation::Off,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::os::unix::net::UnixListener;

    fn heard(w: &mut Watch) -> bool {
        let mut p = libc::pollfd { fd: w.fd(), events: libc::POLLIN, revents: 0 };
        // SAFETY: a list of one.
        let any = unsafe { libc::poll(&mut p, 1, 500) } == 1;
        w.heard();
        any
    }

    #[test]
    fn both_programs_are_seen() {
        let dir = std::env::temp_dir().join(format!("pkeys-dictation-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut w = Watch::new(&dir).unwrap();
        assert_eq!(w.state(), Dictation::Off);
        // Its folder comes after the keyboard has started.
        std::fs::create_dir(dir.join("voxtype")).unwrap();
        assert!(heard(&mut w));
        for (word, state) in
            [("recording\n", Dictation::On), ("transcribing", Dictation::Busy), ("idle", Dictation::Off)]
        {
            std::fs::write(dir.join("voxtype/state"), word).unwrap();
            assert!(heard(&mut w), "{word}");
            assert_eq!(w.state(), state);
        }
        std::fs::create_dir(dir.join("tinyasr-dictate")).unwrap();
        assert!(heard(&mut w));
        let socket = dir.join("tinyasr-dictate/socket");
        let listener = UnixListener::bind(&socket).unwrap();
        assert!(heard(&mut w));
        let answers = std::thread::spawn(move || {
            for answer in ["recording\n", "recognizing\n"] {
                let (mut s, _) = listener.accept().unwrap();
                let mut line = String::new();
                BufReader::new(&s).read_line(&mut line).unwrap();
                assert_eq!(line, "status\n");
                s.write_all(answer.as_bytes()).unwrap();
            }
        });
        assert_eq!((w.state(), w.state()), (Dictation::On, Dictation::Busy));
        answers.join().unwrap();
        // One that crashed leaves its socket.
        assert_eq!(w.state(), Dictation::Off);
        std::fs::remove_file(socket).unwrap();
        assert!(heard(&mut w));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
