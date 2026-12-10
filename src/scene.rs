//! The scene: a glass case seen through the screen, with a watch inside.
//! Everything is built as triangles in world space, lit, and projected with
//! an off-axis (window) projection so the screen behaves like a pane of glass.

use core::f32::consts::PI;
const TAU: f32 = 2.0 * PI;

pub type V3 = [f32; 3];
pub type Rgba = [f32; 4];

fn sub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn add(a: V3, b: V3) -> V3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn dot(a: V3, b: V3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn norm(a: V3) -> V3 {
    let l = dot(a, a).sqrt();
    if l < 1e-9 { [0.0, 0.0, 1.0] } else { [a[0] / l, a[1] / l, a[2] / l] }
}

/// Window projection: the screen is the rectangle [-hw, hw] x [-hh, hh]
/// on the plane z = 0, and the eye sits at `eye` in front of it (z > 0).
pub struct Window {
    pub eye: V3,
    m00: f32, m02: f32, m11: f32, m12: f32, m22: f32, m23: f32,
}

impl Window {
    /// Half width and half height of the screen in scene units: the shorter
    /// side always spans 2 units, so the watch fits on tall phone screens too.
    pub fn half(aspect: f32) -> (f32, f32) {
        if aspect >= 1.0 { (aspect, 1.0) } else { (1.0, 1.0 / aspect) }
    }
    pub fn new(aspect: f32, eye: V3, depth: f32) -> Window {
        let (hw, hh) = Window::half(aspect);
        let n = 0.05f32;
        let f = eye[2] + depth + 2.0;
        let ez = eye[2].max(0.2);
        let l = (-hw - eye[0]) * n / ez;
        let r = (hw - eye[0]) * n / ez;
        let b = (-hh - eye[1]) * n / ez;
        let t = (hh - eye[1]) * n / ez;
        Window {
            eye,
            m00: 2.0 * n / (r - l),
            m02: (r + l) / (r - l),
            m11: 2.0 * n / (t - b),
            m12: (t + b) / (t - b),
            m22: -(f + n) / (f - n),
            m23: -2.0 * f * n / (f - n),
        }
    }
    pub fn clip(&self, p: V3) -> [f32; 4] {
        let v = sub(p, self.eye);
        [
            self.m00 * v[0] + self.m02 * v[2],
            self.m11 * v[1] + self.m12 * v[2],
            self.m22 * v[2] + self.m23,
            -v[2],
        ]
    }
}

pub struct Out {
    pub tris: Vec<f32>,
    pub lines: Vec<f32>,
    pub glass: Vec<f32>,
}

const LIGHT: V3 = [-0.45, 0.75, 0.5];

pub struct Painter<'a> {
    pub win: &'a Window,
    pub out: &'a mut Out,
    // model transform for watch-local coordinates
    origin: V3,
    cos_t: f32,
    sin_t: f32,
    // turn about the watch's own vertical axis, and a size factor
    cos_s: f32,
    sin_s: f32,
    scale: f32,
}

fn push(buf: &mut Vec<f32>, c: [f32; 4], col: Rgba) {
    buf.extend_from_slice(&c);
    buf.extend_from_slice(&col);
}

impl<'a> Painter<'a> {
    pub fn new(win: &'a Window, out: &'a mut Out) -> Self {
        Painter { win, out, origin: [0.0; 3], cos_t: 1.0, sin_t: 0.0, cos_s: 1.0, sin_s: 0.0, scale: 1.0 }
    }
    pub fn set_model(&mut self, origin: V3, tilt: f32) {
        self.origin = origin;
        self.cos_t = tilt.cos();
        self.sin_t = tilt.sin();
    }
    /// Turn the watch about its vertical axis (0 = dial toward you, PI =
    /// back toward you) and scale it about its centre.
    pub fn set_turn(&mut self, angle: f32, scale: f32) {
        self.cos_s = angle.cos();
        self.sin_s = angle.sin();
        self.scale = scale;
    }
    /// watch-local point to world point (turned, then tilted back about the x axis)
    pub fn w(&self, p: V3) -> V3 {
        let (px, py, pz) = (p[0] * self.scale, p[1] * self.scale, p[2] * self.scale);
        let x = px * self.cos_s + pz * self.sin_s;
        let z0 = -px * self.sin_s + pz * self.cos_s;
        let y = py * self.cos_t - z0 * self.sin_t;
        let z = py * self.sin_t + z0 * self.cos_t;
        add(self.origin, [x, y, z])
    }

    fn shade(&self, a: V3, b: V3, c: V3, col: Rgba, shine: f32) -> Rgba {
        let mut n = norm(cross(sub(b, a), sub(c, a)));
        let to_eye = norm(sub(self.win.eye, a));
        if dot(n, to_eye) < 0.0 {
            n = [-n[0], -n[1], -n[2]];
        }
        let l = norm(LIGHT);
        let d = dot(n, l).max(0.0);
        let h = norm(add(l, to_eye));
        let s = dot(n, h).max(0.0).powf(24.0) * shine;
        let k = 0.32 + 0.68 * d;
        [
            (col[0] * k + s).min(1.0),
            (col[1] * k + s).min(1.0),
            (col[2] * k + s).min(1.0),
            col[3],
        ]
    }

    /// world-space triangle
    pub fn tri_world(&mut self, a: V3, b: V3, c: V3, col: Rgba, shine: f32) {
        let s = self.shade(a, b, c, col, shine);
        let (ca, cb, cc) = (self.win.clip(a), self.win.clip(b), self.win.clip(c));
        push(&mut self.out.tris, ca, s);
        push(&mut self.out.tris, cb, s);
        push(&mut self.out.tris, cc, s);
    }
    pub fn quad_world(&mut self, a: V3, b: V3, c: V3, d: V3, col: Rgba, shine: f32) {
        self.tri_world(a, b, c, col, shine);
        self.tri_world(a, c, d, col, shine);
    }
    pub fn line_world(&mut self, a: V3, b: V3, col: Rgba) {
        let (ca, cb) = (self.win.clip(a), self.win.clip(b));
        push(&mut self.out.lines, ca, col);
        push(&mut self.out.lines, cb, col);
    }
    pub fn glass_world(&mut self, a: V3, b: V3, c: V3, col: Rgba) {
        for p in [a, b, c] {
            let cp = self.win.clip(p);
            push(&mut self.out.glass, cp, col);
        }
    }

    /// see-through triangle in watch-local coords (drawn after everything solid)
    pub fn glass(&mut self, a: V3, b: V3, c: V3, col: Rgba) {
        let (a, b, c) = (self.w(a), self.w(b), self.w(c));
        self.glass_world(a, b, c, col);
    }

    // ---- watch-local helpers ----
    pub fn tri(&mut self, a: V3, b: V3, c: V3, col: Rgba, shine: f32) {
        let (a, b, c) = (self.w(a), self.w(b), self.w(c));
        self.tri_world(a, b, c, col, shine);
    }
    pub fn quad(&mut self, a: V3, b: V3, c: V3, d: V3, col: Rgba, shine: f32) {
        self.tri(a, b, c, col, shine);
        self.tri(a, c, d, col, shine);
    }
    pub fn line(&mut self, a: V3, b: V3, col: Rgba) {
        let (a, b) = (self.w(a), self.w(b));
        self.line_world(a, b, col);
    }

    pub fn disk(&mut self, cx: f32, cy: f32, z: f32, r: f32, n: usize, col: Rgba, shine: f32) {
        let c = [cx, cy, z];
        for i in 0..n {
            let a0 = TAU * i as f32 / n as f32;
            let a1 = TAU * (i + 1) as f32 / n as f32;
            self.tri(c, [cx + r * a0.cos(), cy + r * a0.sin(), z], [cx + r * a1.cos(), cy + r * a1.sin(), z], col, shine);
        }
    }
    pub fn ring(&mut self, cx: f32, cy: f32, z: f32, r0: f32, r1: f32, n: usize, col: Rgba, shine: f32) {
        for i in 0..n {
            let a0 = TAU * i as f32 / n as f32;
            let a1 = TAU * (i + 1) as f32 / n as f32;
            let (c0, s0, c1, s1) = (a0.cos(), a0.sin(), a1.cos(), a1.sin());
            self.quad(
                [cx + r0 * c0, cy + r0 * s0, z],
                [cx + r1 * c0, cy + r1 * s0, z],
                [cx + r1 * c1, cy + r1 * s1, z],
                [cx + r0 * c1, cy + r0 * s1, z],
                col,
                shine,
            );
        }
    }
    pub fn band(&mut self, cx: f32, cy: f32, z0: f32, z1: f32, r: f32, n: usize, col: Rgba, shine: f32) {
        for i in 0..n {
            let a0 = TAU * i as f32 / n as f32;
            let a1 = TAU * (i + 1) as f32 / n as f32;
            let (c0, s0, c1, s1) = (a0.cos(), a0.sin(), a1.cos(), a1.sin());
            self.quad(
                [cx + r * c0, cy + r * s0, z0],
                [cx + r * c1, cy + r * s1, z0],
                [cx + r * c1, cy + r * s1, z1],
                [cx + r * c0, cy + r * s0, z1],
                col,
                shine,
            );
        }
    }
    /// flat box in local coords, from (x0,y0,z0) to (x1,y1,z1)
    pub fn block(&mut self, lo: V3, hi: V3, col: Rgba, shine: f32) {
        let [x0, y0, z0] = lo;
        let [x1, y1, z1] = hi;
        self.quad([x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1], col, shine);
        self.quad([x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1], col, shine);
        self.quad([x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1], col, shine);
        self.quad([x0, y0, z0], [x0, y1, z0], [x0, y1, z1], [x0, y0, z1], col, shine);
        self.quad([x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1], col, shine);
    }
    /// a flat bar of width `wd` from point a to point b (local xy), front at z, depth t
    pub fn bar(&mut self, a: (f32, f32), b: (f32, f32), wd0: f32, wd1: f32, z: f32, t: f32, col: Rgba, shine: f32) {
        let dx = b.0 - a.0;
        let dy = b.1 - a.1;
        let l = (dx * dx + dy * dy).sqrt().max(1e-6);
        let (nx, ny) = (-dy / l, dx / l);
        let p0 = [a.0 + nx * wd0 / 2.0, a.1 + ny * wd0 / 2.0];
        let p1 = [b.0 + nx * wd1 / 2.0, b.1 + ny * wd1 / 2.0];
        let p2 = [b.0 - nx * wd1 / 2.0, b.1 - ny * wd1 / 2.0];
        let p3 = [a.0 - nx * wd0 / 2.0, a.1 - ny * wd0 / 2.0];
        let f = |p: [f32; 2], zz: f32| [p[0], p[1], zz];
        self.quad(f(p0, z), f(p1, z), f(p2, z), f(p3, z), col, shine);
        if t > 0.0 {
            let zb = z - t;
            let edge = [col[0] * 0.7, col[1] * 0.7, col[2] * 0.7, col[3]];
            for (u, v) in [(p0, p1), (p1, p2), (p2, p3), (p3, p0)] {
                self.quad(f(u, z), f(v, z), f(v, zb), f(u, zb), edge, shine);
            }
        }
    }

    /// A toothed wheel. `spokes == 0` draws a solid pinion.
    pub fn gear(&mut self, g: &Gear, angle: f32) {
        let teeth = g.teeth.max(6);
        let pitch = TAU / teeth as f32;
        let mut outline: Vec<(f32, f32)> = Vec::with_capacity(teeth * 4);
        for k in 0..teeth {
            let b = angle + k as f32 * pitch;
            outline.push((g.r_root, b));
            outline.push((g.r_tip, b + 0.15 * pitch));
            outline.push((g.r_tip, b + 0.42 * pitch));
            outline.push((g.r_root, b + 0.57 * pitch));
        }
        let (cx, cy, z, t) = (g.x, g.y, g.z, g.thick);
        let zb = z - t;
        let r_in = if g.spokes > 0 { g.r_root * 0.82 } else { 0.0 };
        let p = |r: f32, a: f32, zz: f32| [cx + r * a.cos(), cy + r * a.sin(), zz];
        let n = outline.len();
        let edge = [g.col[0] * 0.65, g.col[1] * 0.65, g.col[2] * 0.65, 1.0];
        for i in 0..n {
            let (ra, aa) = outline[i];
            let (rb, ab) = outline[(i + 1) % n];
            let ab = if i + 1 == n { ab + TAU } else { ab };
            // face
            if r_in > 0.0 {
                self.quad(p(r_in, aa, z), p(ra, aa, z), p(rb, ab, z), p(r_in, ab, z), g.col, 0.6);
            } else {
                self.tri([cx, cy, z], p(ra, aa, z), p(rb, ab, z), g.col, 0.6);
            }
            // outer wall
            self.quad(p(ra, aa, z), p(rb, ab, z), p(rb, ab, zb), p(ra, aa, zb), edge, 0.3);
        }
        if r_in > 0.0 {
            // inner wall of the rim
            let m = 48;
            for i in 0..m {
                let a0 = angle + TAU * i as f32 / m as f32;
                let a1 = angle + TAU * (i + 1) as f32 / m as f32;
                self.quad(p(r_in, a0, z), p(r_in, a1, z), p(r_in, a1, zb), p(r_in, a0, zb), edge, 0.2);
            }
            // spokes
            let hub = g.r_root * 0.22;
            for s in 0..g.spokes {
                let a = angle + TAU * s as f32 / g.spokes as f32 + 0.3;
                let wd = (g.r_root * 0.12).max(0.008);
                self.bar(
                    (cx + hub * a.cos(), cy + hub * a.sin()),
                    (cx + r_in * a.cos(), cy + r_in * a.sin()),
                    wd * 1.4,
                    wd,
                    z,
                    t,
                    g.col,
                    0.6,
                );
            }
            self.disk(cx, cy, z, hub, 20, g.col, 0.6);
            self.band(cx, cy, zb, z, hub, 20, edge, 0.2);
        }
    }
}

pub struct Gear {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub thick: f32,
    pub r_root: f32,
    pub r_tip: f32,
    pub teeth: usize,
    pub spokes: usize,
    pub col: Rgba,
}

impl Gear {
    pub fn new(x: f32, y: f32, z: f32, r: f32, teeth: usize, spokes: usize, col: Rgba) -> Gear {
        let tooth = (TAU * r / teeth as f32) * 0.55;
        Gear { x, y, z, thick: 0.012, r_root: r - tooth * 0.5, r_tip: r + tooth * 0.5, teeth, spokes, col }
    }
}
