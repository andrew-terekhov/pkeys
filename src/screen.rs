// SPDX-License-Identifier: AGPL-3.0-or-later
//! The picture of the keys, in memory that the compositor reads. Only what changed is copied and sent.

use pshell_kit::draw::surface::{Rect, Surface};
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

pub struct Screen {
    shm: wl_shm::WlShm,
    pub picture: Surface,
    buffers: Vec<Buffer>,
}

impl Screen {
    pub fn new(shm: wl_shm::WlShm) -> Screen {
        Screen { shm, picture: Surface::new(1, 1), buffers: vec![] }
    }

    pub fn resize(&mut self, w: i32, h: i32) {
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
