// SPDX-License-Identifier: AGPL-3.0-or-later
//! The graphics chip draws the keys. Every frame is one call: a list of boxes, each a rounded piece of steel or a
//! picture out of one texture that holds the letters. The processor only draws a letter the first time.
//!
//! The loading of EGL is that of `src/screen/gpu.rs` of pShell, and the steel is `draw/steel.rs` of pshell-kit as
//! a shader.

use pshell_kit::draw::surface::Surface;
use std::collections::HashMap;
use std::ffi::{CStr, c_char, c_int, c_uint, c_void};
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_client::{Connection, Proxy};

type Ptr = *mut c_void;

macro_rules! functions {
    ($name:ident, $lib:literal, { $($f:ident = $sym:literal: fn($($a:ty),*) $(-> $r:ty)?;)* }) => {
        struct $name { $($f: unsafe extern "C" fn($($a),*) $(-> $r)?),* }
        impl $name {
            fn load() -> Result<$name, String> {
                // SAFETY: a system library, opened by its name; it is never closed.
                let lib = unsafe { libc::dlopen($lib.as_ptr(), libc::RTLD_NOW | libc::RTLD_GLOBAL) };
                if lib.is_null() {
                    return Err(format!("no {}", $lib.to_string_lossy()));
                }
                $(
                    // SAFETY: the library is open, and the name ends with a zero.
                    let $f = unsafe { libc::dlsym(lib, $sym.as_ptr()) };
                    if $f.is_null() {
                        return Err(format!("no {}", $sym.to_string_lossy()));
                    }
                )*
                // SAFETY: these are the signatures that the library's headers give for these names.
                Ok(unsafe { $name { $($f: std::mem::transmute::<Ptr, unsafe extern "C" fn($($a),*) $(-> $r)?>($f)),* } })
            }
        }
    };
}

functions!(Way, c"libwayland-egl.so.1", {
    create = c"wl_egl_window_create": fn(Ptr, c_int, c_int) -> Ptr;
    resize = c"wl_egl_window_resize": fn(Ptr, c_int, c_int, c_int, c_int);
});

functions!(Egl, c"libEGL.so.1", {
    display = c"eglGetPlatformDisplay": fn(c_uint, Ptr, *const isize) -> Ptr;
    initialize = c"eglInitialize": fn(Ptr, *mut c_int, *mut c_int) -> c_uint;
    api = c"eglBindAPI": fn(c_uint) -> c_uint;
    configs = c"eglChooseConfig": fn(Ptr, *const c_int, *mut Ptr, c_int, *mut c_int) -> c_uint;
    attribute = c"eglGetConfigAttrib": fn(Ptr, Ptr, c_int, *mut c_int) -> c_uint;
    context = c"eglCreateContext": fn(Ptr, Ptr, Ptr, *const c_int) -> Ptr;
    window = c"eglCreateWindowSurface": fn(Ptr, Ptr, Ptr, *const c_int) -> Ptr;
    current = c"eglMakeCurrent": fn(Ptr, Ptr, Ptr, Ptr) -> c_uint;
    interval = c"eglSwapInterval": fn(Ptr, c_int) -> c_uint;
    swap = c"eglSwapBuffers": fn(Ptr, Ptr) -> c_uint;
    error = c"eglGetError": fn() -> c_int;
});

functions!(Gl, c"libGLESv2.so.2", {
    get_string = c"glGetString": fn(c_uint) -> *const c_char;
    error = c"glGetError": fn() -> c_uint;
    shader = c"glCreateShader": fn(c_uint) -> c_uint;
    source = c"glShaderSource": fn(c_uint, c_int, *const *const c_char, *const c_int);
    compile = c"glCompileShader": fn(c_uint);
    shader_state = c"glGetShaderiv": fn(c_uint, c_uint, *mut c_int);
    shader_log = c"glGetShaderInfoLog": fn(c_uint, c_int, *mut c_int, *mut c_char);
    program = c"glCreateProgram": fn() -> c_uint;
    attach = c"glAttachShader": fn(c_uint, c_uint);
    link = c"glLinkProgram": fn(c_uint);
    program_state = c"glGetProgramiv": fn(c_uint, c_uint, *mut c_int);
    use_program = c"glUseProgram": fn(c_uint);
    uniform = c"glGetUniformLocation": fn(c_uint, *const c_char) -> c_int;
    set3 = c"glUniform3f": fn(c_int, f32, f32, f32);
    textures = c"glGenTextures": fn(c_int, *mut c_uint);
    bind = c"glBindTexture": fn(c_uint, c_uint);
    store = c"glPixelStorei": fn(c_uint, c_int);
    parameter = c"glTexParameteri": fn(c_uint, c_uint, c_int);
    image = c"glTexImage2D": fn(c_uint, c_int, c_int, c_int, c_int, c_int, c_uint, c_uint, *const c_void);
    part = c"glTexSubImage2D": fn(c_uint, c_int, c_int, c_int, c_int, c_int, c_uint, c_uint, *const c_void);
    buffers = c"glGenBuffers": fn(c_int, *mut c_uint);
    bind_buffer = c"glBindBuffer": fn(c_uint, c_uint);
    data = c"glBufferData": fn(c_uint, isize, *const c_void, c_uint);
    pointer = c"glVertexAttribPointer": fn(c_uint, c_int, c_uint, u8, c_int, *const c_void);
    divisor = c"glVertexAttribDivisor": fn(c_uint, c_uint);
    enable_pointer = c"glEnableVertexAttribArray": fn(c_uint);
    enable = c"glEnable": fn(c_uint);
    disable = c"glDisable": fn(c_uint);
    blend = c"glBlendFunc": fn(c_uint, c_uint);
    viewport = c"glViewport": fn(c_int, c_int, c_int, c_int);
    colour = c"glClearColor": fn(f32, f32, f32, f32);
    clear = c"glClear": fn(c_uint);
    draw = c"glDrawArraysInstanced": fn(c_uint, c_int, c_int, c_int);
});

const TEXTURE: c_uint = 0x0de1;
const BYTE: c_uint = 0x1401;
const FLOAT: c_uint = 0x1406;
const ARRAY: c_uint = 0x8892;
/// The texture with the letters is this large both ways. It only holds how much of each pixel a letter covers.
const ATLAS: i32 = 2048;
const RED: c_uint = 0x1903;

const VERTEX: &CStr = c"#version 300 es
layout(location=0) in vec4 box; layout(location=1) in vec4 cut; layout(location=2) in vec4 form;
layout(location=3) in vec4 c0; layout(location=4) in vec4 c1; layout(location=5) in vec4 c2; layout(location=6) in vec4 shade;
uniform vec3 view;
out vec2 p; out vec2 uv; flat out vec2 size; flat out vec4 f; flat out vec4 a; flat out vec4 b; flat out vec4 c; flat out vec4 s;
void main() {
  vec2 q = vec2(gl_VertexID & 1, gl_VertexID >> 1);
  p = q * box.zw; uv = mix(cut.xy, cut.xy + cut.zw, q); size = box.zw; f = form; a = c0; b = c1; c = c2; s = shade;
  vec2 at = (box.xy + p + vec2(0.0, view.z)) / view.xy;
  gl_Position = vec4(at.x * 2.0 - 1.0, 1.0 - at.y * 2.0, 0.0, 1.0);
}";
/// `f`: the radius (below zero: a picture), how wide the edge is, how bright it is towards the light and away from it.
const FRAGMENT: &CStr = c"#version 300 es
precision highp float;
in vec2 p; in vec2 uv; flat in vec2 size; flat in vec4 f; flat in vec4 a; flat in vec4 b; flat in vec4 c; flat in vec4 s;
uniform sampler2D letters; out vec4 o;
void main() {
  if (f.x < 0.0) { o = a * texture(letters, uv).r; return; }
  vec2 slope = size * vec2(0.375, 0.927);
  float t = dot(p, vec2(0.375, 0.927)) / (slope.x + slope.y);
  vec4 face = t < 0.48 ? mix(a, b, t / 0.48) : mix(b, c, (t - 0.48) / 0.52);
  vec2 e = min(p, size - p), way = mix(vec2(1.0), vec2(-1.0), lessThan(p, size * 0.5));
  float r = min(f.x, min(size.x, size.y) * 0.5), inside; vec2 n;
  if (e.x < r && e.y < r) { vec2 d = r - e; float l = max(length(d), 0.001); inside = r - l; n = way * d / l; }
  else if (e.x < e.y) { inside = e.x; n = vec2(way.x, 0.0); }
  else { inside = e.y; n = vec2(0.0, way.y); }
  float to = dot(n, vec2(-0.42, -0.907)), edge = clamp(f.y - inside + 0.5, 0.0, 1.0);
  vec4 rim = to > 0.0 ? vec4(f.z * to * edge) : vec4(s.rgb, 1.0) * (f.w * -to * edge);
  o = (rim + face * (1.0 - rim.a)) * clamp(inside + 0.5, 0.0, 1.0);
}";

/// One thing to draw, as the shaders read it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Quad {
    pub at: [f32; 4],
    cut: [f32; 4],
    form: [f32; 4],
    colours: [[u8; 4]; 4],
}

/// Where a letter is in the texture.
#[derive(Clone, Copy)]
pub struct Glyph {
    cut: [f32; 4],
    pub w: i32,
    pub h: i32,
}

/// A colour of the kit, already multiplied with its alpha, as the shaders want it.
fn bytes(c: u32) -> [u8; 4] {
    let [b, g, r, a] = c.to_le_bytes();
    [r, g, b, a]
}

impl Quad {
    /// A rounded piece with these colours from the light to its far end.
    pub fn piece(at: [f32; 4], radius: f32, face: [u32; 3], rim: (f32, f32, u32, f32)) -> Quad {
        let (width, lit, shade, dark) = rim;
        let [a, b, c] = face.map(bytes);
        let form = [radius, width, lit, dark];
        Quad { at, cut: [0.0; 4], form, colours: [a, b, c, bytes(shade)] }
    }
    pub fn flat(at: [f32; 4], radius: f32, c: u32) -> Quad {
        Quad::piece(at, radius, [c; 3], (-1.0, 0.0, 0, 0.0))
    }
    pub fn picture(g: Glyph, x: f32, y: f32, c: u32) -> Quad {
        // On whole pixels, so that it stays sharp.
        let at = [x.round(), y.round(), g.w as f32, g.h as f32];
        Quad { at, cut: g.cut, form: [-1.0, 0.0, 0.0, 0.0], colours: [bytes(c); 4] }
    }
}

pub struct Gpu {
    way: Way,
    egl: Egl,
    gl: Gl,
    display: Ptr,
    window: Ptr,
    surface: Ptr,
    view: c_int,
    pub name: String,
    size: (i32, i32),
    letters: HashMap<(char, u32), Glyph>,
    /// Where the next letter goes, and how tall the row there is.
    pen: (i32, i32, i32),
    /// Every letter of this size is there.
    pub warm: bool,
}

impl Gpu {
    /// It lives until the program ends, so nothing is ever given back.
    pub fn new(conn: &Connection, surface: &WlSurface, (w, h): (i32, i32)) -> Result<Gpu, String> {
        let (way, egl, gl) = (Way::load()?, Egl::load()?, Gl::load()?);
        let null = std::ptr::null_mut;
        // SAFETY: each call gets handles that the ones before it made, each checked first; lists end as EGL wants;
        // the connection and the surface live as long as the program.
        unsafe {
            let failed = |what: &str| format!("{what}: EGL error {:#x}", (egl.error)());
            let display = (egl.display)(0x31d8, conn.backend().display_ptr().cast(), std::ptr::null());
            if display.is_null() {
                return Err(failed("no display"));
            }
            let (mut major, mut minor) = (0, 0);
            if (egl.initialize)(display, &mut major, &mut minor) == 0 || (egl.api)(0x30a0) == 0 {
                return Err(failed("can't start"));
            }
            // Eight bits of each colour, for windows, OpenGL ES 3.
            #[rustfmt::skip]
            let ask = [0x3024, 8, 0x3023, 8, 0x3022, 8, 0x3021, 8, 0x3033, 4, 0x3040, 0x40, 0x3038];
            let (mut all, mut n) = ([null(); 64], 0);
            if (egl.configs)(display, ask.as_ptr(), all.as_mut_ptr(), 64, &mut n) == 0 {
                return Err(failed("no formats"));
            }
            let red = |c: &Ptr| {
                let mut v = 0;
                (egl.attribute)(display, *c, 0x3024, &mut v);
                v == 8
            };
            let config = all[..n.clamp(0, 64) as usize].iter().copied().find(red);
            let config = config.ok_or("no format with eight bits")?;
            let context = (egl.context)(display, config, null(), [0x3098, 3, 0x3038].as_ptr());
            if context.is_null() {
                return Err(failed("no OpenGL ES 3"));
            }
            let window = (way.create)(surface.id().as_ptr().cast(), w, h);
            if window.is_null() {
                return Err("no window".into());
            }
            let onto = (egl.window)(display, config, window, std::ptr::null());
            if onto.is_null() || (egl.current)(display, onto, onto, context) == 0 {
                return Err(failed("can't draw"));
            }
            // Never waits: a pressed key shows as soon as it can.
            (egl.interval)(display, 0);
            let name = CStr::from_ptr((gl.get_string)(0x1f01)).to_string_lossy().into_owned();
            let view = prepare(&gl)?;
            (gl.viewport)(0, 0, w, h);
            let (letters, pen) = (HashMap::new(), (0, 0, 0));
            Ok(Gpu {
                way,
                egl,
                gl,
                display,
                window,
                surface: onto,
                view,
                name,
                size: (w, h),
                letters,
                pen,
                warm: false,
            })
        }
    }

    pub fn resize(&mut self, w: i32, h: i32) {
        if self.size != (w, h) {
            self.size = (w, h);
            // SAFETY: the window is alive and the context current.
            unsafe {
                (self.way.resize)(self.window, w, h, 0, 0);
                (self.gl.viewport)(0, 0, w, h);
            }
        }
    }

    /// Letters of another size are needed: the old ones make room.
    pub fn forget(&mut self) {
        self.letters.clear();
        self.pen = (0, 0, 0);
        self.warm = false;
    }

    /// The letter `c` at this size, which `make` draws in white the first time.
    pub fn letter(&mut self, c: char, size: f32, make: impl FnOnce() -> Surface) -> Glyph {
        let key = (c, size.to_bits());
        if let Some(g) = self.letters.get(&key) {
            return *g;
        }
        let s = make();
        let (mut x, mut y, mut tall) = self.pen;
        if x + s.w > ATLAS {
            (x, y, tall) = (0, y + tall, 0);
        }
        if y + s.h > ATLAS {
            eprintln!("no room for a letter");
            return Glyph { cut: [0.0; 4], w: 0, h: 0 };
        }
        let px: Vec<u8> = s.px.iter().map(|p| (p >> 24) as u8).collect();
        // SAFETY: the context is current, the texture bound, and `px` as large as was said.
        unsafe { (self.gl.part)(TEXTURE, 0, x, y, s.w, s.h, RED, BYTE, px.as_ptr().cast()) };
        // An empty column and row between them, or a neighbour could shine through.
        self.pen = (x + s.w + 1, y, tall.max(s.h + 1));
        let cut = [x, y, s.w, s.h].map(|v| v as f32 / ATLAS as f32);
        let g = Glyph { cut, w: s.w, h: s.h };
        self.letters.insert(key, g);
        g
    }

    /// Draws all of it, `down` pixels lower, and gives it to the compositor.
    pub fn show(&mut self, all: &[Quad], down: f32) -> Result<(), String> {
        let gl = &self.gl;
        // SAFETY: the context is current, and the list is copied before the call returns.
        unsafe {
            (gl.clear)(0x4000);
            (gl.set3)(self.view, self.size.0 as f32, self.size.1 as f32, down);
            (gl.data)(ARRAY, size_of_val(all) as isize, all.as_ptr().cast(), 0x88e0);
            (gl.draw)(5, 0, 4, all.len() as c_int);
            let e = (gl.error)();
            if e != 0 {
                return Err(format!("OpenGL error {e:#x}"));
            }
            if (self.egl.swap)(self.display, self.surface) == 0 {
                return Err(format!("can't show: EGL error {:#x}", (self.egl.error)()));
            }
        }
        Ok(())
    }
}

/// The program, the texture and the list, none of which ever changes again. Gives the place of `view`.
fn prepare(gl: &Gl) -> Result<c_int, String> {
    // SAFETY: the context is current, and every pointer is to something that outlives its call.
    unsafe {
        let program = (gl.program)();
        for (kind, text) in [(0x8b31, VERTEX), (0x8b30, FRAGMENT)] {
            let s = (gl.shader)(kind);
            (gl.source)(s, 1, &text.as_ptr(), std::ptr::null());
            (gl.compile)(s);
            let mut ok = 0;
            (gl.shader_state)(s, 0x8b81, &mut ok);
            if ok == 0 {
                let mut log = [0u8; 1024];
                (gl.shader_log)(s, 1024, std::ptr::null_mut(), log.as_mut_ptr().cast());
                return Err(format!("a shader doesn't compile: {}", String::from_utf8_lossy(&log)));
            }
            (gl.attach)(program, s);
        }
        (gl.link)(program);
        let mut ok = 0;
        (gl.program_state)(program, 0x8b82, &mut ok);
        if ok == 0 {
            return Err("the shaders don't fit together".into());
        }
        (gl.use_program)(program);
        let (mut texture, mut list) = (0, 0);
        (gl.textures)(1, &mut texture);
        (gl.bind)(TEXTURE, texture);
        for (k, v) in [(0x2802, 0x812f), (0x2803, 0x812f), (0x2801, 0x2601), (0x2800, 0x2601)] {
            (gl.parameter)(TEXTURE, k, v);
        }
        (gl.image)(TEXTURE, 0, 0x8229, ATLAS, ATLAS, 0, RED, BYTE, std::ptr::null());
        (gl.store)(0x0cf5, 1); // rows of any length
        (gl.buffers)(1, &mut list);
        (gl.bind_buffer)(ARRAY, list);
        let each = size_of::<Quad>() as c_int;
        for i in 0..7 {
            let (kind, whole, at) = if i < 3 { (FLOAT, 0, i * 16) } else { (BYTE, 1, 48 + (i - 3) * 4) };
            (gl.enable_pointer)(i);
            (gl.pointer)(i, 4, kind, whole, each, at as usize as *const c_void);
            (gl.divisor)(i, 1);
        }
        (gl.disable)(0x0bd0); // no dithering: colours stay as they are
        (gl.enable)(0x0be2);
        (gl.blend)(1, 0x0303);
        (gl.colour)(0.0, 0.0, 0.0, 0.0);
        Ok((gl.uniform)(program, c"view".as_ptr()))
    }
}
