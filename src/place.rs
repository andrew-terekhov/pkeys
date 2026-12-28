// SPDX-License-Identifier: AGPL-3.0-or-later
//! Being the keyboard of Omarchy on Orchard, without changing anything of it.
//!
//! The desktop shows and hides its keyboard with `omarchy-keyboard`, which sends signals to the program it started
//! and a word to a socket, and reads from a file whether it is up. Here are that socket and that file. In place of
//! the program there is one that was stopped before its first instruction: it takes the signals and does nothing,
//! and `omarchy-keyboard` is content.

use std::io::Read;
use std::os::fd::{AsRawFd, FromRawFd, RawFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::net::UnixDatagram;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub struct Place {
    pub socket: UnixDatagram,
    watch: std::fs::File,
    dir: PathBuf,
    /// The program that does nothing, or 0.
    still: i32,
    up: bool,
}

/// The keyboard that Omarchy starts; its name has its version.
fn stock() -> Option<PathBuf> {
    let root = std::env::var_os("OMARCHY_PATH").map(PathBuf::from).unwrap_or("/usr/share/omarchy".into());
    let all = std::fs::read_dir(root.join("trials")).ok()?.flatten();
    all.map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .is_some_and(|n| n.as_bytes().starts_with(b"wvkbd-mobintl") && n.as_bytes().ends_with(b"-state"))
        })
        .max()
}

/// Starts it and stops it where the kernel has only loaded it.
fn start_still(program: &Path) -> std::io::Result<i32> {
    let mut c = Command::new(program);
    c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    // SAFETY: only system calls that are allowed between fork and exec.
    unsafe {
        c.pre_exec(|| {
            // It goes when this does, and holds back the signal that `omarchy-keyboard` looks for.
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL);
            let mut held = std::mem::zeroed();
            libc::sigemptyset(&mut held);
            libc::sigaddset(&mut held, libc::SIGUSR1);
            libc::sigaddset(&mut held, libc::SIGUSR2);
            libc::sigprocmask(libc::SIG_BLOCK, &held, std::ptr::null_mut());
            match libc::ptrace(libc::PTRACE_TRACEME, 0, 0, 0) {
                -1 => Err(std::io::Error::last_os_error()),
                _ => Ok(()),
            }
        });
    }
    let pid = c.spawn()?.id() as i32;
    // SAFETY: a child that waits for this, and is then left stopped.
    let left = unsafe {
        libc::waitpid(pid, &mut 0, 0) == pid && libc::ptrace(libc::PTRACE_DETACH, pid, 0, libc::SIGSTOP) == 0
    };
    if left { Ok(pid) } else { Err(std::io::Error::last_os_error()) }
}

impl Place {
    pub fn take(dir: &Path) -> std::io::Result<Place> {
        let path = dir.join("omarchy-keyboard.sock");
        let _ = std::fs::remove_file(&path);
        let socket = UnixDatagram::bind(&path)?;
        socket.set_nonblocking(true)?;
        // SAFETY: a new descriptor, which nobody else has.
        let watch = unsafe {
            let fd = libc::inotify_init1(libc::IN_CLOEXEC | libc::IN_NONBLOCK);
            if fd < 0 {
                return Err(std::io::Error::last_os_error());
            }
            std::fs::File::from_raw_fd(fd)
        };
        let mut p = Place { socket, watch, dir: dir.into(), still: 0, up: false };
        p.check()?;
        let file = std::ffi::CString::new(p.pid_file().as_os_str().as_bytes())?;
        // SAFETY: reads a string that ends with a zero.
        unsafe { libc::inotify_add_watch(p.watch.as_raw_fd(), file.as_ptr(), libc::IN_CLOSE_WRITE) };
        Ok(p)
    }

    fn pid_file(&self) -> PathBuf {
        self.dir.join("omarchy-keyboard.pid")
    }

    pub fn fd(&self) -> RawFd {
        self.watch.as_raw_fd()
    }

    /// The desktop started its own keyboard, as it does with each new theme: it goes, and ours is in its place again.
    pub fn check(&mut self) -> std::io::Result<()> {
        while self.watch.read(&mut [0; 1024]).is_ok_and(|n| n > 0) {}
        let pid = std::fs::read_to_string(self.pid_file()).ok().and_then(|t| t.trim().parse::<i32>().ok()).unwrap_or(0);
        // SAFETY: asks about our own child, and doesn't wait.
        let alive = self.still > 0 && unsafe { libc::waitpid(self.still, &mut 0, libc::WNOHANG) } == 0;
        if alive && pid == self.still {
            return Ok(());
        }
        let name = std::fs::read_to_string(format!("/proc/{pid}/comm")).unwrap_or_default();
        if pid > 0 && pid != self.still && (name.starts_with("wvkbd") || name.starts_with("omarchy-keyboar")) {
            // SAFETY: a signal to the program that was just looked at.
            unsafe { libc::kill(pid, libc::SIGTERM) };
        }
        if !alive {
            self.still = match stock() {
                Some(program) => start_still(&program)?,
                None => 0,
            };
        }
        std::fs::write(self.pid_file(), format!("{}\n", self.still))?;
        self.tell()
    }

    fn tell(&self) -> std::io::Result<()> {
        std::fs::write(self.dir.join("omarchy-keyboard-visible"), if self.up { "1\n" } else { "0\n" })
    }

    pub fn up(&mut self, up: bool) {
        if self.up != up {
            self.up = up;
            let _ = self.tell();
        }
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        self.up(false);
        let _ = std::fs::remove_file(self.dir.join("omarchy-keyboard.sock"));
        if self.still > 0 {
            // SAFETY: our own child.
            unsafe {
                libc::kill(self.still, libc::SIGKILL);
                libc::waitpid(self.still, &mut 0, 0);
            }
        }
    }
}
