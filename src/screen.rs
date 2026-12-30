// SPDX-License-Identifier: AGPL-3.0-or-later
//! The picture of the keys, in memory that the compositor reads. Only what changed is copied and sent.

use pkeys_words::Point;
use pshell_kit::draw::surface::{Rect, Surface, over, scale};
use std::os::fd::{AsFd, AsRawFd, FromRawFd};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use wayland_client::protocol::{wl_buffer, wl_shm, wl_shm_pool, wl_surface};
use wayland_client::{Dispatch, QueueHandle, delegate_noop};

/// More are only needed when the compositor holds on to them; then a frame waits.
const MOST: usize = 3;

pub type Busy = Arc<AtomicBool>;

struct Buffer {
    buffer: wl_buffer::WlBuffer,
    /// The compositor still reads it.
    busy: Busy,
    at: *mut u32,
    len: usize,
    /// What changed since it was shown last.
    old: Vec<Rect>,
}

impl Buffer {
    fn new<D>(shm: &wl_shm::WlShm, qh: &QueueHandle<D>, w: i32, h: i32) -> std::io::Result<Buffer>
    where
        D: Dispatch<wl_buffer::WlBuffer, Busy> + Dispatch<wl_shm_pool::WlShmPool, ()> + 'static,
    {
        let len = w as usize * h as usize;
        // SAFETY: a new descriptor, which nobody else has.
        let file = unsafe {
            let fd = libc::memfd_create(c"pkeys".as_ptr(), libc::MFD_CLOEXEC);
            if fd < 0 {
                return Err(std::io::Error::last_os_error());
            }
            std::fs::File::from_raw_fd(fd)
        };
        file.set_len(len as u64 * 4)?;
        let how = libc::PROT_READ | libc::PROT_WRITE;
        // SAFETY: a new mapping of a file of this length; the kernel chooses the address.
        let at = unsafe { libc::mmap(std::ptr::null_mut(), len * 4, how, libc::MAP_SHARED, file.as_raw_fd(), 0) };
        if at == libc::MAP_FAILED {
            return Err(std::io::Error::last_os_error());
        }
        let busy = Busy::default();
        let pool = shm.create_pool(file.as_fd(), len as i32 * 4, qh, ());
        let buffer = pool.create_buffer(0, w, h, w * 4, wl_shm::Format::Xrgb8888, qh, busy.clone());
        pool.destroy();
        Ok(Buffer { buffer, busy, at: at.cast(), len, old: vec![Rect::new(0, 0, w, h)] })
    }
}

impl Drop for Buffer {
    fn drop(&mut self) {
        self.buffer.destroy();
        // SAFETY: exactly what mmap gave us, and nobody uses it any more.
        unsafe { libc::munmap(self.at.cast(), self.len * 4) };
    }
}

/// How thick the way of a finger is at its end, as a radius.
const THICK: f32 = 4.0;

/// The way of a finger that swipes. It is drawn over the copy that the compositor gets, so the picture stays clean and
/// no key has to be drawn again when the finger moves on.
#[derive(Default)]
struct Trail {
    way: Vec<Point>,
    /// What each piece of it covers.
    pieces: Vec<Rect>,
    color: u32,
    k: f32,
}

impl Trail {
    fn new(way: &[Point], color: u32, k: f32, all: &Rect) -> Trail {
        let far = THICK * k + 1.0;
        let piece = |p: &[Point]| {
            let (x, y) = (p[0].x.min(p[1].x) - far, p[0].y.min(p[1].y) - far);
            let (w, h) = ((p[0].x - p[1].x).abs() + 2.0 * far, (p[0].y - p[1].y).abs() + 2.0 * far);
            Rect::new(x as i32, y as i32, w as i32 + 2, h as i32 + 2).clip(all)
        };
        Trail { way: way.to_vec(), pieces: way.windows(2).map(piece).collect(), color, k }
    }

    /// What all of it covers.
    fn around(&self) -> Option<Rect> {
        self.pieces.iter().copied().filter(|r| !r.empty()).reduce(|a, b| {
            let (x, y) = (a.x.min(b.x), a.y.min(b.y));
            Rect::new(x, y, (a.x + a.w).max(b.x + b.w) - x, (a.y + a.h).max(b.y + b.h) - y)
        })
    }

    /// Thinner where it was longer ago. `px` are the pixels of all, `wide` in a row.
    fn draw(&self, px: &mut [u32], wide: usize) {
        let step = THICK * self.k / self.way.len().max(1) as f32;
        for (i, (p, r)) in self.way.windows(2).zip(&self.pieces).enumerate().filter(|(_, (_, r))| !r.empty()) {
            let (dx, dy) = (p[1].x - p[0].x, p[1].y - p[0].y);
            let long = (dx * dx + dy * dy).max(1e-6);
            let most = step * (i as f32 + 2.0) + 0.5;
            for y in r.y..r.y + r.h {
                // The part of the piece that is near this row, and so what of the row can be covered at all.
                let ay = y as f32 + 0.5 - p[0].y;
                let near = |to: f32| (to / dy).clamp(0.0, 1.0) * dx;
                let (a, b) = if dy == 0.0 { (0.0, dx) } else { (near(ay - most), near(ay + most)) };
                let from = ((p[0].x + a.min(b) - most) as i32).clamp(r.x, r.x + r.w);
                let to = ((p[0].x + a.max(b) + most) as i32 + 2).clamp(from, r.x + r.w);
                let row = &mut px[y as usize * wide..][from as usize..to as usize];
                for (x, px) in (from..).zip(row) {
                    let ax = x as f32 + 0.5 - p[0].x;
                    let part = ((ax * dx + ay * dy) / long).clamp(0.0, 1.0);
                    let (fx, fy) = (ax - dx * part, ay - dy * part);
                    let thick = step * (i as f32 + 1.0 + part) + 0.5;
                    let far = fx * fx + fy * fy;
                    if far < thick * thick {
                        let cover = ((thick - far.sqrt()).min(1.0) * 255.0) as u32;
                        *px = if cover == 255 { self.color } else { over(scale(self.color, cover), *px) };
                    }
                }
            }
        }
    }
}

pub struct Screen {
    shm: wl_shm::WlShm,
    pub picture: Surface,
    trail: Trail,
    buffers: Vec<Buffer>,
}

impl Screen {
    pub fn new(shm: wl_shm::WlShm) -> Screen {
        Screen { shm, picture: Surface::new(1, 1), trail: Trail::default(), buffers: vec![] }
    }

    pub fn resize(&mut self, w: i32, h: i32) {
        self.trail = Trail::default();
        self.buffers.clear();
        self.picture = Surface::new(w, h);
    }

    /// Something was drawn there.
    pub fn changed(&mut self, r: Rect) {
        let r = r.clip(&self.picture.bounds());
        for b in &mut self.buffers {
            b.old.push(r);
        }
    }

    /// The way of a finger is this now; nothing when there is none.
    pub fn trail(&mut self, way: &[Point], color: u32, k: f32) {
        let new = Trail::new(way, color, k, &self.picture.bounds());
        let old = std::mem::replace(&mut self.trail, new);
        // One part around each: many small ones cost more to tell of than they save.
        for t in [old.around(), self.trail.around()].into_iter().flatten() {
            self.changed(t);
        }
    }

    /// Attaches the picture, for the next commit. False when the compositor has all buffers; it gives one back soon.
    pub fn attach<D>(&mut self, onto: &wl_surface::WlSurface, qh: &QueueHandle<D>) -> std::io::Result<bool>
    where
        D: Dispatch<wl_buffer::WlBuffer, Busy> + Dispatch<wl_shm_pool::WlShmPool, ()> + 'static,
    {
        let p = &self.picture;
        let free = self.buffers.iter().position(|b| !b.busy.load(Ordering::Relaxed));
        let i = match free {
            Some(i) => i,
            None if self.buffers.len() == MOST => return Ok(false),
            None => {
                self.buffers.push(Buffer::new(&self.shm, qh, p.w, p.h)?);
                self.buffers.len() - 1
            }
        };
        let b = &mut self.buffers[i];
        for r in b.old.drain(..) {
            for y in r.y..r.y + r.h {
                let from = (y * p.w + r.x) as usize;
                let row = &p.px[from..from + r.w as usize];
                // SAFETY: the mapping is as large as the picture, `r` lies inside it, and the compositor doesn't read
                // it now.
                unsafe { std::ptr::copy_nonoverlapping(row.as_ptr(), b.at.add(from), row.len()) };
            }
            // What this buffer missed is on the screen already, from another one, but saying so costs next to nothing.
            onto.damage_buffer(r.x, r.y, r.w, r.h);
        }
        // Every buffer was told of all of its pieces, and has the clean picture there now.
        // SAFETY: the mapping is as large as the picture, and the compositor doesn't read it now.
        self.trail.draw(unsafe { std::slice::from_raw_parts_mut(b.at, b.len) }, p.w as usize);
        b.busy.store(true, Ordering::Relaxed);
        onto.attach(Some(&b.buffer), 0, 0);
        Ok(true)
    }
}

impl Dispatch<wl_buffer::WlBuffer, Busy> for crate::App {
    fn event(
        _: &mut crate::App,
        _: &wl_buffer::WlBuffer,
        _: wl_buffer::Event,
        busy: &Busy,
        _: &wayland_client::Connection,
        _: &QueueHandle<crate::App>,
    ) {
        busy.store(false, Ordering::Relaxed);
    }
}
delegate_noop!(crate::App: ignore wl_shm::WlShm);
delegate_noop!(crate::App: wl_shm_pool::WlShmPool);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_way_stays_inside_what_is_said_to_change() {
        let all = Rect::new(0, 0, 200, 100);
        let p = |x: f32, y: f32| Point { x, y, t: 0.0 };
        let way = [p(20.0, 20.0), p(20.0, 20.0), p(90.0, 60.0), p(190.0, -30.0), p(260.0, 140.0)];
        let t = Trail::new(&way, 0xff12_3456, 2.0, &all);
        let mut px = vec![0xff00_0000u32; 200 * 100];
        t.draw(&mut px, 200);
        let at = |x: i32, y: i32| px[(y * 200 + x) as usize];
        assert_eq!((at(88, 59), at(150, 90)), (0xff12_3456, 0xff00_0000));
        // Every pixel, looked at without shortcuts, is as far from the way as it is drawn.
        for (x, y) in (0..100).flat_map(|y| (0..200).map(move |x| (x, y))) {
            let near = |much: f32| {
                move |(i, p): (usize, &[Point])| {
                    let (dx, dy, ax, ay) =
                        (p[1].x - p[0].x, p[1].y - p[0].y, x as f32 + 0.5 - p[0].x, y as f32 + 0.5 - p[0].y);
                    let part = ((ax * dx + ay * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0.0, 1.0);
                    (ax - dx * part).hypot(ay - dy * part) < 8.0 / 5.0 * (i as f32 + 1.0 + part) + much
                }
            };
            let drawn = at(x, y) != 0xff00_0000;
            assert!(drawn || !way.windows(2).enumerate().any(near(0.4)), "{x} {y} is missing");
            assert!(!drawn || way.windows(2).enumerate().any(near(0.51)), "{x} {y} is too much");
        }
        let around = t.around().unwrap();
        let covered = |x: i32, y: i32| around.has(x as f32, y as f32);
        assert!((0..100).all(|y| (0..200).all(|x| at(x, y) == 0xff00_0000 || covered(x, y))));
    }
}
