//! Display Case: the screen is the glass front of a deep case with a
//! mechanical watch inside. The page tells us where your eyes are; we
//! project the scene for exactly that spot, so it looks like a window.

mod face;
mod scene;
mod watch;

use scene::{Out, Painter, Window};

pub const DEPTH: f32 = 2.2; // how deep the case goes behind the screen

struct State {
    input: Vec<u8>,
    gray: Vec<u8>,
    cascade: Option<face::Cascade>,
    memory: Vec<Vec<[f32; 4]>>,
    mem_i: usize,
    face: [f32; 8],
    out: Out,
    info: [f32; 8],
}

static mut STATE: Option<State> = None;

fn st() -> &'static mut State {
    // single-threaded wasm: one global state
    unsafe {
        let s = &mut *core::ptr::addr_of_mut!(STATE);
        if s.is_none() {
            *s = Some(State {
                input: Vec::new(),
                gray: Vec::new(),
                cascade: None,
                memory: vec![Vec::new(); 5],
                mem_i: 0,
                face: [0.0; 8],
                out: Out { tris: Vec::new(), lines: Vec::new(), glass: Vec::new() },
                info: [0.0; 8],
            });
        }
        s.as_mut().unwrap()
    }
}

/// Reserve `n` bytes for the page to copy a frame or a file into.
#[no_mangle]
pub extern "C" fn dc_input(n: usize) -> *mut u8 {
    let s = st();
    s.input.resize(n, 0);
    s.input.as_mut_ptr()
}

/// Read the face model from the input buffer. Returns 1 when it is ready.
#[no_mangle]
pub extern "C" fn dc_load_faces(n: usize) -> i32 {
    let s = st();
    let n = n.min(s.input.len());
    s.cascade = face::Cascade::parse(&s.input[..n]);
    s.cascade.is_some() as i32
}

/// Look for a face in the RGBA frame in the input buffer.
/// Results: [found, x, y, size, score] with x, y, size as fractions of the frame.
#[no_mangle]
pub extern "C" fn dc_find_face(w: i32, h: i32) -> i32 {
    let s = st();
    let (wu, hu) = (w.max(1) as usize, h.max(1) as usize);
    if s.input.len() < wu * hu * 4 {
        return 0;
    }
    let cascade = match &s.cascade {
        Some(c) => c,
        None => return 0,
    };
    s.gray.resize(wu * hu, 0);
    for i in 0..wu * hu {
        let r = s.input[4 * i] as u32;
        let g = s.input[4 * i + 1] as u32;
        let b = s.input[4 * i + 2] as u32;
        s.gray[i] = ((2 * r + 7 * g + b) / 10) as u8;
    }
    let minsize = (h as f32 * 0.12).max(20.0);
    let dets = cascade.scan(&s.gray, w, h, minsize);
    s.memory[s.mem_i] = dets;
    s.mem_i = (s.mem_i + 1) % s.memory.len();
    let all: Vec<[f32; 4]> = s.memory.iter().flatten().copied().collect();
    let clusters = face::cluster(all);
    s.face[0] = 0.0;
    if let Some(best) = clusters.first() {
        if best[3] > 25.0 {
            s.face = [1.0, best[1] / w as f32, best[0] / h as f32, best[2] / h as f32, best[3], 0.0, 0.0, 0.0];
            return 1;
        }
    }
    0
}

#[no_mangle]
pub extern "C" fn dc_face() -> *const f32 {
    st().face.as_ptr()
}

/// Build one frame for a canvas of `w` x `h` pixels seen from eye (ex, ey, ez)
/// in screen units (the screen is 2 units tall). `secs` is local time of day.
/// `flip` runs from 0 (dial toward you) to 1 (caseback toward you).
#[no_mangle]
pub extern "C" fn dc_frame(w: f32, h: f32, ex: f32, ey: f32, ez: f32, secs: f64, flip: f32) -> i32 {
    let s = st();
    let aspect = (w / h.max(1.0)).clamp(0.3, 4.0);
    let win = Window::new(aspect, [ex, ey, ez.max(0.5)], DEPTH);
    s.out.tris.clear();
    s.out.lines.clear();
    s.out.glass.clear();
    let pose = watch::pose(secs);
    {
        let mut p = Painter::new(&win, &mut s.out);
        let (hw, hh) = Window::half(aspect);
        draw_case(&mut p, hw, hh);
        // the watch rests on a cushion, leaning back a little
        let scale_y = 0.05;
        p.set_model([0.0, scale_y, -1.15], -0.12);
        // turning over: a smooth half turn, and the watch shrinks a little
        // mid-turn so its strap never touches the walls
        let u = flip.clamp(0.0, 1.0);
        let turn = core::f32::consts::PI * u * u * (3.0 - 2.0 * u);
        p.set_turn(turn, 1.0 - 0.14 * turn.sin());
        watch::draw(&mut p, &pose);
        watch::draw_back(&mut p, &pose);
        draw_glass(&mut p, hw, hh, ex, ey);
    }
    s.info = [pose.hour, pose.minute, pose.second, pose.balance, pose.escape, 0.0, 0.0, 0.0];
    (s.out.tris.len() / 8) as i32
}

#[no_mangle]
pub extern "C" fn dc_tris() -> *const f32 { st().out.tris.as_ptr() }
#[no_mangle]
pub extern "C" fn dc_tris_len() -> i32 { (st().out.tris.len() / 8) as i32 }
#[no_mangle]
pub extern "C" fn dc_lines() -> *const f32 { st().out.lines.as_ptr() }
#[no_mangle]
pub extern "C" fn dc_lines_len() -> i32 { (st().out.lines.len() / 8) as i32 }
#[no_mangle]
pub extern "C" fn dc_glass() -> *const f32 { st().out.glass.as_ptr() }
#[no_mangle]
pub extern "C" fn dc_glass_len() -> i32 { (st().out.glass.len() / 8) as i32 }
/// [hour, minute, second, balance, escape] angles of the last frame
#[no_mangle]
pub extern "C" fn dc_info() -> *const f32 { st().info.as_ptr() }

fn draw_case(p: &mut Painter, a: f32, h: f32) {
    let d = -DEPTH;
    let wall = [0.10, 0.11, 0.12, 1.0];
    let back = [0.07, 0.08, 0.09, 1.0];
    let floor = [0.14, 0.13, 0.12, 1.0];
    p.quad_world([-a, -h, d], [a, -h, d], [a, h, d], [-a, h, d], back, 0.0);
    p.quad_world([-a, -h, 0.0], [a, -h, 0.0], [a, -h, d], [-a, -h, d], floor, 0.0);
    p.quad_world([-a, h, 0.0], [a, h, 0.0], [a, h, d], [-a, h, d], wall, 0.0);
    p.quad_world([-a, -h, 0.0], [-a, h, 0.0], [-a, h, d], [-a, -h, d], wall, 0.0);
    p.quad_world([a, -h, 0.0], [a, h, 0.0], [a, h, d], [a, -h, d], wall, 0.0);
    // a faint grid on every inside wall makes the depth easy to read
    let g = [0.18, 0.55, 0.30, 1.0];
    let e = 0.004;
    let steps = 11;
    for i in 0..=steps {
        let z = d * i as f32 / steps as f32;
        p.line_world([-a + e, -h + e, z], [a - e, -h + e, z], g);
        p.line_world([-a + e, h - e, z], [a - e, h - e, z], g);
        p.line_world([-a + e, -h + e, z], [-a + e, h - e, z], g);
        p.line_world([a - e, -h + e, z], [a - e, h - e, z], g);
    }
    let nx = (a * 4.0).round() as i32;
    for i in 0..=nx {
        let x = -a + 2.0 * a * i as f32 / nx as f32;
        p.line_world([x, -h + e, 0.0], [x, -h + e, d], g);
        p.line_world([x, h - e, 0.0], [x, h - e, d], g);
        p.line_world([x, -h, d + e], [x, h, d + e], g);
    }
    for j in 0..=8 {
        let y = -h + 2.0 * h * j as f32 / 8.0;
        p.line_world([-a + e, y, 0.0], [-a + e, y, d], g);
        p.line_world([a - e, y, 0.0], [a - e, y, d], g);
        p.line_world([-a, y, d + e], [a, y, d + e], g);
    }
    // cushion the watch rests on
    let c = [0.32, 0.08, 0.10, 1.0];
    let (x0, x1, y0, y1, z0, z1) = (-0.42, 0.42, -h, -0.62, -1.75, -0.95);
    p.quad_world([x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0], [0.40, 0.10, 0.12, 1.0], 0.1);
    p.quad_world([x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1], c, 0.1);
    p.quad_world([x0, y0, z1], [x0, y1, z1], [x0, y1, z0], [x0, y0, z0], c, 0.1);
    p.quad_world([x1, y0, z1], [x1, y1, z1], [x1, y1, z0], [x1, y0, z0], c, 0.1);
    // small label card on the floor
    let k = [0.85, 0.83, 0.76, 1.0];
    p.quad_world([0.55, -h + 0.001, -0.55], [1.0, -h + 0.001, -0.55], [1.0, -h + 0.001, -0.85], [0.55, -h + 0.001, -0.85], k, 0.0);
    for r in 0..3 {
        let z = -0.62 - 0.07 * r as f32;
        let len = if r == 0 { 0.38 } else { 0.28 - 0.06 * r as f32 };
        p.line_world([0.6, -h + 0.003, z], [0.6 + len, -h + 0.003, z], [0.2, 0.2, 0.2, 1.0]);
    }
}

fn draw_glass(p: &mut Painter, a: f32, h: f32, ex: f32, ey: f32) {
    // the pane itself, very faint
    let tint = [0.6, 0.8, 0.9, 0.035];
    p.glass_world([-a, -h, 0.0], [a, -h, 0.0], [a, h, 0.0], tint);
    p.glass_world([-a, -h, 0.0], [a, h, 0.0], [-a, h, 0.0], tint);
    // a reflected light streak that slides the other way when you move
    let shift = -0.35 * ex;
    let lift = -0.2 * ey;
    for (off, wd, al) in [(0.0f32, 0.22f32, 0.07f32), (0.34, 0.06, 0.05)] {
        let x0 = -a * 0.55 + shift + off;
        let col = [1.0, 1.0, 1.0, al];
        let b = [x0 - 0.5 + lift, -h, 0.001];
        let c = [x0 - 0.5 + wd + lift, -h, 0.001];
        let d = [x0 + 0.5 + wd + lift, h, 0.001];
        let e = [x0 + 0.5 + lift, h, 0.001];
        p.glass_world(b, c, d, col);
        p.glass_world(b, d, e, col);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hands_follow_time() {
        // 03:00:00 -> hour hand at a quarter turn, minute at 12, second at 12
        let p = watch::pose(3.0 * 3600.0);
        assert!((p.hour - core::f32::consts::FRAC_PI_2).abs() < 1e-4);
        assert!(p.minute.abs() < 1e-4);
        assert!(p.second.abs() < 1e-4);
        // 10:30:15
        let p = watch::pose(10.0 * 3600.0 + 30.0 * 60.0 + 15.0);
        let tau = 2.0 * core::f32::consts::PI;
        assert!((p.minute - tau * (30.25 / 60.0)).abs() < 1e-3);
        assert!((p.second - tau * 0.25).abs() < 1e-3);
    }

    #[test]
    fn centre_eye_is_symmetric() {
        let w = Window::new(1.5, [0.0, 0.0, 3.0], DEPTH);
        let l = w.clip([-1.5, 0.0, 0.0]);
        let r = w.clip([1.5, 0.0, 0.0]);
        assert!((l[0] / l[3] + 1.0).abs() < 1e-4);
        assert!((r[0] / r[3] - 1.0).abs() < 1e-4);
        // points on the screen plane stay put when the eye moves
        let w2 = Window::new(1.5, [1.0, 0.5, 2.0], DEPTH);
        let c = w2.clip([1.5, 1.0, 0.0]);
        assert!((c[0] / c[3] - 1.0).abs() < 1e-4 && (c[1] / c[3] - 1.0).abs() < 1e-4);
    }

    #[test]
    fn frame_has_geometry() {
        let n = dc_frame(1200.0, 800.0, 0.3, 0.1, 3.0, 45000.0, 0.0);
        assert!(n > 1000);
        let m = dc_frame(1200.0, 800.0, 0.3, 0.1, 3.0, 45000.0, 1.0);
        assert!(m > 1000);
    }

    #[test]
    fn turning_over_shows_the_back() {
        let win = Window::new(1.5, [0.0, 0.0, 3.2], DEPTH);
        let mut out = Out { tris: Vec::new(), lines: Vec::new(), glass: Vec::new() };
        let mut p = Painter::new(&win, &mut out);
        p.set_model([0.0, 0.0, -1.0], 0.0);
        // dial side: the dial is nearer to you than the caseback
        assert!(p.w([0.0, 0.0, 0.05])[2] > p.w([0.0, 0.0, -0.2])[2]);
        // after a half turn the caseback is the near side, and the crown swaps sides
        p.set_turn(core::f32::consts::PI, 1.0);
        assert!(p.w([0.0, 0.0, -0.2])[2] > p.w([0.0, 0.0, 0.05])[2]);
        assert!(p.w([0.7, 0.0, 0.0])[0] < -0.69);
    }
}
