// SPDX-License-Identifier: AGPL-3.0-or-later
//! Two soft notes when dictation starts, up, and two when it stops, down. They are made here and played by the player
//! that comes with PipeWire; where there is none it stays silent.

use crate::dictation::Dictation;
use std::f32::consts::{PI, TAU};
use std::fs::File;
use std::io::{Seek, Write};
use std::os::fd::FromRawFd;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sound {
    Start,
    Stop,
}

/// What is heard when dictation was `was` and is `is`. A state that was only `found`, when the keyboard came up, began
/// some time ago.
pub fn due(was: Dictation, is: Dictation, found: bool) -> Option<Sound> {
    match (was == Dictation::On, is == Dictation::On) {
        _ if found => None,
        (false, true) => Some(Sound::Start),
        (true, false) => Some(Sound::Stop),
        _ => None,
    }
}

const RATE: u32 = 48000;
/// The loudest sample, of 1: the microphone hears it too, and must not take it for a word.
const PEAK: f32 = 0.1;
/// Seconds: how long a note is, how long it takes to come, and when the second one starts, into the end of the first.
const NOTE: f32 = 0.09;
const COME: f32 = 0.015;
const SECOND: f32 = 0.05;

impl Sound {
    /// In Hz: up from G to C, or down from G to the C below.
    fn notes(self) -> [f32; 2] {
        match self {
            Sound::Start => [783.99, 1046.5],
            Sound::Stop => [783.99, 523.25],
        }
    }

    fn samples(self) -> Vec<i16> {
        // A note comes and goes along a cosine, from nothing to nothing, so that it doesn't click.
        let note = |hz: f32, t: f32| {
            if !(0.0..NOTE).contains(&t) {
                return 0.0;
            }
            let loud = if t < COME { t / COME } else { (NOTE - t) / (NOTE - COME) };
            (TAU * hz * t).sin() * (0.5 - 0.5 * (PI * loud).cos())
        };
        let [one, two] = self.notes();
        let at = |i: u32| i as f32 / RATE as f32;
        let all: Vec<f32> = (0..=((SECOND + NOTE) * RATE as f32) as u32)
            .map(|i| note(one, at(i)) + note(two, at(i) - SECOND))
            .collect();
        let most = all.iter().fold(0.0, |m: f32, v| m.max(v.abs()));
        all.iter().map(|v| (v / most * PEAK * i16::MAX as f32).round() as i16).collect()
    }

    /// As a WAV file, one channel of 16 bits.
    fn wav(self) -> Vec<u8> {
        let sound: Vec<u8> = self.samples().iter().flat_map(|s| s.to_le_bytes()).collect();
        let n = sound.len() as u32;
        let number = |v: u32| v.to_le_bytes();
        let kind = [1, 0, 1, 0]; // plain samples, one channel
        let size = [2, 0, 16, 0]; // bytes and bits of one
        let head = [*b"RIFF", number(36 + n), *b"WAVE", *b"fmt ", number(16), kind, number(RATE), number(RATE * 2)];
        [&head.concat()[..], &size, b"data", &number(n), &sound].concat()
    }

    /// Nothing waits for it: even starting the player is left to a thread, which also asks how it ended.
    pub fn play(self) {
        let _ = std::thread::Builder::new().spawn(move || {
            let Ok(file) = memory(&self.wav()) else { return };
            // Through /dev/stdin it is a file like any other, which every version of the player can read.
            let player = Command::new("pw-cat")
                .args(["--playback", "--media-role", "Notification", "--latency", "40ms", "/dev/stdin"])
                .stdin(file)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn();
            let Ok(mut player) = player else { return };
            // Without anything to play on, the player would wait for ever.
            let end = Instant::now() + Duration::from_secs(3);
            while Instant::now() < end {
                if !matches!(player.try_wait(), Ok(None)) {
                    return;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            let _ = player.kill();
            let _ = player.wait();
        });
    }
}

/// A file that is only in memory, and gone when nobody has it open.
fn memory(what: &[u8]) -> std::io::Result<File> {
    // SAFETY: a string that ends with a zero, and a new descriptor, which nobody else has.
    let mut file = unsafe {
        let fd = libc::memfd_create(c"pkeys".as_ptr(), libc::MFD_CLOEXEC);
        if fd < 0 {
            return Err(std::io::Error::last_os_error());
        }
        File::from_raw_fd(fd)
    };
    file.write_all(what)?;
    file.rewind()?;
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    #[test]
    fn soft_and_short_and_without_a_click() {
        for sound in [Sound::Start, Sound::Stop] {
            let s = sound.samples();
            let long = s.len() as f32 / RATE as f32;
            assert!((0.1..=0.15).contains(&long), "{sound:?}: {long} s");
            let most = s.iter().map(|v| v.unsigned_abs()).max().unwrap();
            assert!((3000..=3300).contains(&most), "{sound:?}: {most}");
            assert_eq!((s[0], s[s.len() - 1]), (0, 0));
            // The first and the last millisecond are next to nothing, and no step is larger than a sine at its peak has.
            let edge = RATE as usize / 1000;
            assert!(s[..edge].iter().chain(&s[s.len() - edge..]).all(|v| v.abs() < 100), "{sound:?}");
            let steepest = TAU * 1046.5 / RATE as f32 * most as f32;
            assert!(s.windows(2).all(|w| ((w[1] - w[0]) as f32).abs() <= steepest * 1.05), "{sound:?}");
        }
    }

    #[test]
    fn start_is_higher_than_stop() {
        // How often the wave goes up through zero is how high it is.
        let height = |s: Sound| s.samples().windows(2).filter(|w| w[0] < 0 && w[1] >= 0).count();
        let (start, stop) = (height(Sound::Start), height(Sound::Stop));
        assert!(start as f32 > stop as f32 * 1.2, "{start} {stop}");
    }

    #[test]
    fn heard_when_it_starts_and_when_it_stops() {
        use Dictation::{Busy, Off, On};
        assert_eq!(due(Off, On, false), Some(Sound::Start));
        assert_eq!(due(On, Busy, false), Some(Sound::Stop));
        assert_eq!(due(On, Off, false), Some(Sound::Stop));
        // Started again before the text of the last one was there.
        assert_eq!(due(Busy, On, false), Some(Sound::Start));
        for (was, is) in [(Off, Off), (On, On), (Busy, Busy), (Busy, Off), (Off, Busy)] {
            assert_eq!(due(was, is, false), None, "{was:?} {is:?}");
        }
        for was in [Off, On, Busy] {
            for is in [Off, On, Busy] {
                assert_eq!(due(was, is, true), None, "found: {was:?} {is:?}");
            }
        }
    }

    #[test]
    fn the_player_gets_a_whole_file() {
        let wav = Sound::Start.wav();
        let number = |at: usize| u32::from_le_bytes(wav[at..at + 4].try_into().unwrap()) as usize;
        assert_eq!((&wav[..4], &wav[8..16], &wav[36..40]), (&b"RIFF"[..], &b"WAVEfmt "[..], &b"data"[..]));
        assert_eq!((number(4) + 8, number(40) + 44, number(24)), (wav.len(), wav.len(), RATE as usize));
        let mut read = vec![];
        memory(&wav).unwrap().read_to_end(&mut read).unwrap();
        assert_eq!(read, wav);
    }
}
