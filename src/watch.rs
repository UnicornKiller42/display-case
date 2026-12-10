//! The watch: a skeleton mechanical movement that keeps the real time.
//! The balance swings 2.5 times a second (5 beats a second); every beat
//! the escape wheel lets the train move one small step.

use crate::scene::{Gear, Painter, Rgba};
use core::f32::consts::PI;
const TAU: f32 = 2.0 * PI;

const STEEL: Rgba = [0.78, 0.80, 0.83, 1.0];
const CASE: Rgba = [0.82, 0.83, 0.86, 1.0];
const BRASS: Rgba = [0.86, 0.68, 0.30, 1.0];
const GOLD: Rgba = [0.93, 0.78, 0.40, 1.0];
const PLATE: Rgba = [0.50, 0.52, 0.56, 1.0];
const RUBY: Rgba = [0.85, 0.10, 0.18, 1.0];
const BLUE: Rgba = [0.18, 0.30, 0.72, 1.0];
const DIAL: Rgba = [0.92, 0.90, 0.84, 1.0];
const INK: Rgba = [0.10, 0.10, 0.12, 1.0];
const HAND: Rgba = [0.96, 0.96, 0.98, 1.0];
const LUME: Rgba = [0.75, 1.0, 0.80, 1.0];
const LEATHER: Rgba = [0.40, 0.22, 0.12, 1.0];

/// Positions of the hands and wheels at a moment, all angles in radians.
#[derive(Clone, Copy, Default)]
pub struct Pose {
    pub hour: f32,    // clockwise from 12
    pub minute: f32,  // clockwise from 12
    pub second: f32,  // clockwise from 12, steps 5 times a second
    pub balance: f32, // balance wheel rotation
    pub fork: f32,    // pallet fork rock
    pub escape: f32,
    pub fourth: f32,
    pub third: f32,
    pub center: f32,
    pub barrel: f32,
}

const BEATS_PER_SEC: f64 = 5.0;

fn ease(x: f32) -> f32 {
    // the train snaps forward quickly at the start of each beat
    let k = (x / 0.18).clamp(0.0, 1.0);
    1.0 - (1.0 - k) * (1.0 - k)
}

pub fn pose(secs_of_day: f64) -> Pose {
    let t = secs_of_day.rem_euclid(86400.0);
    let beats = t * BEATS_PER_SEC;
    let beat = beats.floor();
    let frac = (beats - beat) as f32;
    let stepped = (beat as f32 % 300.0) + ease(frac); // beats within the current minute
    let second = TAU * stepped / 300.0;
    let minute = TAU * ((t % 3600.0) / 3600.0) as f32;
    let hour = TAU * ((t % 43200.0) / 43200.0) as f32;
    // balance: zero crossing on every beat
    let phase = ((t * BEATS_PER_SEC / 2.0).fract() * std::f64::consts::TAU) as f32;
    let balance = 4.2 * phase.sin();
    let sign = if (beat as i64) % 2 == 0 { 1.0 } else { -1.0 };
    let fork = 0.16 * sign * (2.0 * ease(frac) - 1.0);
    let escape = -TAU * (((beat % 40.0) as f32 + ease(frac)) / 40.0);
    // on the dial the wheel turns clockwise; in math angles that is negative
    let fourth = -second;
    let center = -minute;
    let third = -center * (R_CENTER / P_THIRD);
    let barrel = -center * (P_CENTER / R_BARREL);
    Pose { hour, minute, second, balance, fork, escape, fourth, third, center, barrel }
}

const R_CENTER: f32 = 0.20;
const P_CENTER: f32 = 0.03;
const R_BARREL: f32 = 0.19;
const P_THIRD: f32 = 0.034;
const R_THIRD: f32 = 0.15;
const P_FOURTH: f32 = 0.0147;
const R_FOURTH: f32 = 0.11;
const P_ESCAPE: f32 = 0.0147;
const R_ESCAPE: f32 = 0.07;
const R_BALANCE: f32 = 0.13;

pub struct Layout {
    pub barrel: (f32, f32),
    pub third: (f32, f32),
    pub fourth: (f32, f32),
    pub escape: (f32, f32),
    pub fork: (f32, f32),
    pub balance: (f32, f32),
}

pub fn layout() -> Layout {
    let polar = |o: (f32, f32), d: f32, a: f32| (o.0 + d * a.cos(), o.1 + d * a.sin());
    let barrel = polar((0.0, 0.0), R_BARREL + P_CENTER, 2.35);
    let third = polar((0.0, 0.0), R_CENTER + P_THIRD, -0.42);
    let fourth = polar(third, R_THIRD + P_FOURTH, -2.25);
    let escape = polar(fourth, R_FOURTH + P_ESCAPE, -0.25);
    let balance = (0.31, -0.07);
    let fork = ((escape.0 + balance.0) / 2.0 + 0.01, (escape.1 + balance.1) / 2.0);
    Layout { barrel, third, fourth, escape, fork, balance }
}

fn hand_dir(a: f32) -> (f32, f32) {
    (a.sin(), a.cos())
}

pub fn draw(p: &mut Painter, pose: &Pose) {
    let lay = layout();

    // ---- case ----
    p.disk(0.0, 0.0, -0.13, 0.66, 72, [0.6, 0.61, 0.64, 1.0], 0.4); // caseback
    p.band(0.0, 0.0, -0.13, 0.07, 0.66, 72, CASE, 1.0); // case side
    p.ring(0.0, 0.0, 0.07, 0.56, 0.66, 72, CASE, 1.0); // bezel
    p.band(0.0, 0.0, -0.10, 0.07, 0.56, 72, [0.7, 0.71, 0.74, 1.0], 0.5); // inner wall
    // crown at 3 o'clock, with knurled edge
    let crown_y = 0.0;
    let crown_z = -0.03;
    let n = 18;
    for i in 0..n {
        let a0 = TAU * i as f32 / n as f32;
        let a1 = TAU * (i + 1) as f32 / n as f32;
        let r0 = if i % 2 == 0 { 0.055 } else { 0.05 };
        let q = |x: f32, a: f32, r: f32| [x, crown_y + r * a.cos(), crown_z + r * a.sin()];
        p.quad(q(0.69, a0, r0), q(0.69, a1, r0), q(0.78, a1, r0), q(0.78, a0, r0), CASE, 0.9);
        p.tri(q(0.78, 0.0, 0.0), q(0.78, a0, r0), q(0.78, a1, r0), CASE, 0.9);
    }
    p.block([0.64, -0.025, -0.055], [0.70, 0.025, -0.005], STEEL, 0.6); // stem tube
    // lugs and strap
    for sy in [1.0f32, -1.0] {
        for sx in [1.0f32, -1.0] {
            let x0 = sx * 0.17;
            let x1 = sx * 0.25;
            let (y0, y1) = if sy > 0.0 { (0.58, 0.80) } else { (-0.80, -0.58) };
            p.block([x0.min(x1), y0, -0.11], [x0.max(x1), y1, 0.02], CASE, 1.0);
        }
        let path: [(f32, f32); 7] = [
            (0.74, -0.05),
            (0.90, -0.10),
            (1.02, -0.22),
            (1.08, -0.40),
            (1.05, -0.58),
            (0.95, -0.72),
            (0.80, -0.80),
        ];
        for k in 0..path.len() - 1 {
            let (ya, za) = path[k];
            let (yb, zb) = path[k + 1];
            p.quad([-0.165, sy * ya, za], [0.165, sy * ya, za], [0.165, sy * yb, zb], [-0.165, sy * yb, zb], LEATHER, 0.15);
        }
        // stitches
        for k in 0..path.len() - 1 {
            let (ya, za) = path[k];
            let (yb, zb) = path[k + 1];
            for sx in [-0.14f32, 0.14] {
                p.line([sx, sy * ya, za + 0.003], [sx, sy * yb, zb + 0.003], [0.85, 0.75, 0.55, 1.0]);
            }
        }
    }

    // ---- movement ----
    p.disk(0.0, 0.0, -0.10, 0.56, 72, PLATE, 0.35); // main plate
    // decorative circular graining on the plate
    for k in 1..9 {
        let r = 0.06 * k as f32;
        let m = 64;
        for i in 0..m {
            let a0 = TAU * i as f32 / m as f32;
            let a1 = TAU * (i + 1) as f32 / m as f32;
            p.line(
                [r * a0.cos(), r * a0.sin(), -0.098],
                [r * a1.cos(), r * a1.sin(), -0.098],
                [0.60, 0.62, 0.66, 1.0],
            );
        }
    }

    let mut barrel = Gear::new(lay.barrel.0, lay.barrel.1, -0.035, R_BARREL, 72, 0, BRASS);
    barrel.thick = 0.05;
    p.gear(&barrel, pose.barrel);
    p.ring(lay.barrel.0, lay.barrel.1, -0.034, 0.05, 0.15, 48, [0.75, 0.6, 0.28, 1.0], 0.5);
    // barrel arbor ratchet
    let mut ratchet = Gear::new(lay.barrel.0, lay.barrel.1, -0.03, 0.06, 24, 0, STEEL);
    ratchet.thick = 0.006;
    p.gear(&ratchet, pose.barrel * 3.0);

    let mut centre = Gear::new(0.0, 0.0, -0.06, R_CENTER, 64, 4, GOLD);
    p.gear(&centre, pose.center);
    centre = Gear::new(0.0, 0.0, -0.045, P_CENTER, 12, 0, STEEL);
    centre.thick = 0.02;
    p.gear(&centre, pose.center);

    let third = Gear::new(lay.third.0, lay.third.1, -0.05, R_THIRD, 56, 5, GOLD);
    p.gear(&third, pose.third);
    let mut tp = Gear::new(lay.third.0, lay.third.1, -0.035, P_THIRD, 10, 0, STEEL);
    tp.thick = 0.02;
    p.gear(&tp, pose.third);

    let fourth = Gear::new(lay.fourth.0, lay.fourth.1, -0.068, R_FOURTH, 60, 4, GOLD);
    p.gear(&fourth, pose.fourth);
    let mut fp = Gear::new(lay.fourth.0, lay.fourth.1, -0.05, P_FOURTH, 8, 0, STEEL);
    fp.thick = 0.02;
    p.gear(&fp, pose.fourth);

    // escape wheel with hooked teeth
    let mut esc = Gear::new(lay.escape.0, lay.escape.1, -0.04, R_ESCAPE, 20, 5, STEEL);
    esc.r_root = R_ESCAPE * 0.8;
    esc.r_tip = R_ESCAPE * 1.08;
    p.gear(&esc, pose.escape);

    // pallet fork: a rocking lever between escape wheel and balance
    let (fx, fy) = lay.fork;
    let fa = pose.fork + 0.55;
    let arm = |len: f32, a: f32| (fx + len * a.cos(), fy + len * a.sin());
    p.bar(arm(0.0, fa), arm(0.09, fa), 0.018, 0.01, -0.025, 0.006, STEEL, 0.8);
    p.bar(arm(0.0, fa), arm(-0.05, fa), 0.02, 0.012, -0.025, 0.006, STEEL, 0.8);
    let pa = arm(-0.05, fa);
    p.bar(pa, (pa.0 + 0.04 * (fa + 1.7).cos(), pa.1 + 0.04 * (fa + 1.7).sin()), 0.01, 0.008, -0.025, 0.006, RUBY, 0.9);
    p.bar(pa, (pa.0 + 0.04 * (fa - 1.7).cos(), pa.1 + 0.04 * (fa - 1.7).sin()), 0.01, 0.008, -0.025, 0.006, RUBY, 0.9);

    // balance wheel with timing screws and a breathing hairspring
    let (bx, by) = lay.balance;
    let ba = pose.balance;
    let zb = 0.0;
    p.ring(bx, by, zb, R_BALANCE * 0.88, R_BALANCE, 48, GOLD, 0.9);
    p.band(bx, by, zb - 0.016, zb, R_BALANCE, 48, BRASS, 0.6);
    for s in 0..3 {
        let a = ba + TAU * s as f32 / 3.0;
        p.bar((bx, by), (bx + R_BALANCE * 0.9 * a.cos(), by + R_BALANCE * 0.9 * a.sin()), 0.014, 0.012, zb, 0.008, GOLD, 0.9);
    }
    for s in 0..12 {
        let a = ba + TAU * s as f32 / 12.0;
        let (sx, sy) = (bx + R_BALANCE * 1.04 * a.cos(), by + R_BALANCE * 1.04 * a.sin());
        p.disk(sx, sy, zb - 0.003, 0.009, 8, GOLD, 1.0);
    }
    let coils = 9.0;
    let breathe = 1.0 + 0.05 * (ba / 4.2);
    let m = 220;
    let mut prev = (bx, by);
    for i in 0..=m {
        let u = i as f32 / m as f32;
        let r = (0.012 + 0.07 * u) * breathe;
        let a = ba * 0.15 + TAU * coils * u;
        let pt = (bx + r * a.cos(), by + r * a.sin());
        if i > 0 {
            p.line([prev.0, prev.1, zb + 0.004], [pt.0, pt.1, zb + 0.004], [0.30, 0.42, 0.85, 1.0]);
        }
        prev = pt;
    }

    // bridges over the train and the balance cock
    p.bar((0.50, 0.18), (bx, by), 0.09, 0.05, 0.02, 0.012, PLATE, 0.6);
    for (x, y, z) in [
        (lay.third.0, lay.third.1, -0.011),
        (lay.fourth.0, lay.fourth.1, -0.009),
        (bx, by, 0.021),
        (lay.escape.0, lay.escape.1, -0.035),
        (fx, fy, -0.02),
    ] {
        p.disk(x, y, z + 0.0015, 0.016, 14, RUBY, 1.0);
        p.disk(x, y, z + 0.002, 0.006, 10, [0.98, 0.5, 0.55, 1.0], 1.0);
    }
    // blued screws with slots
    for (x, y, z) in [(-0.42, -0.24, -0.009), (-0.37, 0.32, -0.011), (0.48, 0.17, 0.021), (-0.12, 0.42, -0.03)] {
        p.disk(x, y, z + 0.001, 0.022, 16, BLUE, 1.0);
        p.bar((x - 0.018, y - 0.006), (x + 0.018, y + 0.006), 0.006, 0.006, z + 0.002, 0.0, INK, 0.0);
    }

    // ---- skeleton dial ----
    let zd = 0.03;
    p.ring(0.0, 0.0, zd, 0.46, 0.56, 96, DIAL, 0.3);
    for i in 0..60 {
        let a = TAU * i as f32 / 60.0;
        let (s, c) = (a.sin(), a.cos());
        let (r0, wd) = if i % 5 == 0 { (0.475, 0.022) } else { (0.52, 0.006) };
        p.bar((r0 * s, r0 * c), (0.55 * s, 0.55 * c), wd, wd, zd + 0.001, 0.0, INK, 0.1);
    }
    // small seconds ring around the fourth wheel arbor
    let (sx, sy) = lay.fourth;
    p.ring(sx, sy, zd - 0.004, 0.075, 0.095, 48, DIAL, 0.3);
    for i in 0..12 {
        let a = TAU * i as f32 / 12.0;
        let (s, c) = (a.sin(), a.cos());
        p.bar((sx + 0.078 * s, sy + 0.078 * c), (sx + 0.093 * s, sy + 0.093 * c), 0.004, 0.004, zd - 0.003, 0.0, INK, 0.0);
    }

    // ---- hands ----
    let (hs, hc) = hand_dir(pose.hour);
    p.bar((-0.07 * hs, -0.07 * hc), (0.31 * hs, 0.31 * hc), 0.05, 0.018, 0.045, 0.006, HAND, 1.0);
    p.bar((0.08 * hs, 0.08 * hc), (0.27 * hs, 0.27 * hc), 0.022, 0.01, 0.0465, 0.0, LUME, 0.3);
    let (ms, mc) = hand_dir(pose.minute);
    p.bar((-0.09 * ms, -0.09 * mc), (0.48 * ms, 0.48 * mc), 0.036, 0.01, 0.055, 0.006, HAND, 1.0);
    p.bar((0.10 * ms, 0.10 * mc), (0.43 * ms, 0.43 * mc), 0.014, 0.006, 0.0565, 0.0, LUME, 0.3);
    let (ss, sc) = hand_dir(pose.second);
    p.bar((sx - 0.02 * ss, sy - 0.02 * sc), (sx + 0.085 * ss, sy + 0.085 * sc), 0.006, 0.003, 0.04, 0.002, BLUE, 1.0);
    p.disk(sx, sy, 0.041, 0.01, 12, BLUE, 1.0);
    p.disk(0.0, 0.0, 0.058, 0.026, 16, HAND, 1.0);
}

// ---------------------------------------------------------------------
// The back of the watch: a screw-down caseback with a see-through window.
// Everything here sits at z < -0.13 in watch coordinates, so it is hidden
// behind the solid caseback until the watch is turned over. Heights are
// measured up from the floor of the window, toward whoever looks at the back.

const BACK_FLOOR: f32 = -0.145;
const BACK_TOP: f32 = -0.215;
const WINDOW_R: f32 = 0.50;

fn bz(h: f32) -> f32 {
    BACK_FLOOR - h
}

pub fn draw_back(p: &mut Painter, pose: &Pose) {
    let lay = layout();
    let dark: Rgba = [0.17, 0.18, 0.21, 1.0];
    let polished = [0.86, 0.87, 0.90, 1.0];

    // ---- screw-down caseback ring ----
    p.ring(0.0, 0.0, BACK_TOP, WINDOW_R, 0.64, 72, CASE, 1.0);
    p.band(0.0, 0.0, -0.13, BACK_TOP, 0.64, 72, CASE, 1.0);
    p.band(0.0, 0.0, BACK_FLOOR, BACK_TOP, WINDOW_R, 72, [0.55, 0.56, 0.60, 1.0], 0.5);
    // engraved ticks around the ring, and six screws
    for i in 0..60 {
        let a = TAU * i as f32 / 60.0;
        let (s, c) = (a.sin(), a.cos());
        let r0 = if i % 5 == 0 { 0.595 } else { 0.612 };
        p.line([r0 * c, r0 * s, BACK_TOP - 0.002], [0.635 * c, 0.635 * s, BACK_TOP - 0.002], INK);
    }
    for i in 0..6 {
        let a = TAU * (i as f32 + 0.5) / 6.0;
        let (x, y) = (0.552 * a.cos(), 0.552 * a.sin());
        p.disk(x, y, BACK_TOP - 0.001, 0.022, 16, STEEL, 1.0);
        let (sx, sy) = (a.cos(), a.sin());
        p.bar((x - 0.017 * sy, y + 0.017 * sx), (x + 0.017 * sy, y - 0.017 * sx), 0.006, 0.006, BACK_TOP - 0.002, 0.0, INK, 0.0);
    }

    // ---- the movement, seen from behind ----
    p.disk(0.0, 0.0, BACK_FLOOR, WINDOW_R, 72, [0.21, 0.23, 0.27, 1.0], 0.4);
    // Geneva stripes across the plate
    for i in -11i32..=11 {
        let y = i as f32 * 0.043;
        let half = (WINDOW_R * WINDOW_R - y * y).max(0.0).sqrt() - 0.012;
        p.line([-half, y, BACK_FLOOR - 0.002], [half, y, BACK_FLOOR - 0.002], [0.36, 0.39, 0.45, 1.0]);
    }

    // barrel with its ratchet wheel
    let mut barrel = Gear::new(lay.barrel.0, lay.barrel.1, bz(0.050), R_BARREL, 72, 0, BRASS);
    barrel.thick = -0.03;
    p.gear(&barrel, pose.barrel);
    p.ring(lay.barrel.0, lay.barrel.1, bz(0.0505), 0.05, 0.15, 48, [0.75, 0.6, 0.28, 1.0], 0.5);
    let mut ratchet = Gear::new(lay.barrel.0, lay.barrel.1, bz(0.060), 0.06, 24, 0, STEEL);
    ratchet.thick = -0.008;
    p.gear(&ratchet, pose.barrel * 3.0);

    // centre wheel, third wheel, fourth wheel
    let mut centre = Gear::new(0.0, 0.0, bz(0.030), R_CENTER, 64, 4, GOLD);
    centre.thick = -0.012;
    p.gear(&centre, pose.center);
    let mut cp = Gear::new(0.0, 0.0, bz(0.046), P_CENTER, 12, 0, STEEL);
    cp.thick = -0.016;
    p.gear(&cp, pose.center);

    let mut third = Gear::new(lay.third.0, lay.third.1, bz(0.040), R_THIRD, 56, 5, GOLD);
    third.thick = -0.012;
    p.gear(&third, pose.third);
    let mut tp = Gear::new(lay.third.0, lay.third.1, bz(0.056), P_THIRD, 10, 0, STEEL);
    tp.thick = -0.016;
    p.gear(&tp, pose.third);

    let mut fourth = Gear::new(lay.fourth.0, lay.fourth.1, bz(0.028), R_FOURTH, 60, 4, GOLD);
    fourth.thick = -0.012;
    p.gear(&fourth, pose.fourth);
    let mut fp = Gear::new(lay.fourth.0, lay.fourth.1, bz(0.044), P_FOURTH, 8, 0, STEEL);
    fp.thick = -0.016;
    p.gear(&fp, pose.fourth);

    // escape wheel and pallet fork
    let mut esc = Gear::new(lay.escape.0, lay.escape.1, bz(0.052), R_ESCAPE, 20, 5, STEEL);
    esc.r_root = R_ESCAPE * 0.8;
    esc.r_tip = R_ESCAPE * 1.08;
    esc.thick = -0.01;
    p.gear(&esc, pose.escape);
    let (fx, fy) = lay.fork;
    let fa = pose.fork + 0.55;
    let arm = |len: f32, a: f32| (fx + len * a.cos(), fy + len * a.sin());
    let zf = bz(0.036);
    p.bar(arm(0.0, fa), arm(0.09, fa), 0.018, 0.01, zf, 0.0, STEEL, 0.8);
    p.bar(arm(0.0, fa), arm(-0.05, fa), 0.02, 0.012, zf, 0.0, STEEL, 0.8);
    let pa = arm(-0.05, fa);
    p.bar(pa, (pa.0 + 0.04 * (fa + 1.7).cos(), pa.1 + 0.04 * (fa + 1.7).sin()), 0.01, 0.008, zf - 0.001, 0.0, RUBY, 0.9);
    p.bar(pa, (pa.0 + 0.04 * (fa - 1.7).cos(), pa.1 + 0.04 * (fa - 1.7).sin()), 0.01, 0.008, zf - 0.001, 0.0, RUBY, 0.9);

    // balance wheel and hairspring, the star of the show
    let (bx, by) = lay.balance;
    let ba = pose.balance;
    let zb = bz(0.064);
    p.ring(bx, by, zb, R_BALANCE * 0.88, R_BALANCE, 48, GOLD, 0.9);
    for s in 0..3 {
        let a = ba + TAU * s as f32 / 3.0;
        p.bar((bx, by), (bx + R_BALANCE * 0.9 * a.cos(), by + R_BALANCE * 0.9 * a.sin()), 0.014, 0.012, zb - 0.001, 0.0, GOLD, 0.9);
    }
    for s in 0..12 {
        let a = ba + TAU * s as f32 / 12.0;
        p.disk(bx + R_BALANCE * 1.0 * a.cos(), by + R_BALANCE * 1.0 * a.sin(), zb - 0.002, 0.009, 8, polished, 1.0);
    }
    let breathe = 1.0 + 0.05 * (ba / 4.2);
    let m = 220;
    let mut prev = (bx, by);
    for i in 0..=m {
        let u = i as f32 / m as f32;
        let r = (0.012 + 0.07 * u) * breathe;
        let a = ba * 0.15 + TAU * 9.0 * u;
        let pt = (bx + r * a.cos(), by + r * a.sin());
        if i > 0 {
            p.line([prev.0, prev.1, zb - 0.003], [pt.0, pt.1, zb - 0.003], [0.35, 0.50, 0.95, 1.0]);
        }
        prev = pt;
    }

    // bridges: a polished bar with a dark edge so it reads as a raised part
    let bridge = |p: &mut Painter, a: (f32, f32), b: (f32, f32), w: f32| {
        p.bar(a, b, w + 0.014, w + 0.014, bz(0.088), 0.0, dark, 0.2);
        p.bar(a, b, w, w, bz(0.094), 0.0, polished, 1.0);
    };
    bridge(p, (-0.40, 0.30), lay.barrel, 0.06);
    bridge(p, lay.third, lay.fourth, 0.036);
    bridge(p, (0.0, 0.0), lay.third, 0.036);
    bridge(p, (0.50, 0.19), (bx, by), 0.06);
    for (x, y) in [(0.0, 0.0), lay.barrel, lay.third, lay.fourth, (bx, by)] {
        p.disk(x, y, bz(0.098), 0.017, 14, RUBY, 1.0);
        p.disk(x, y, bz(0.099), 0.006, 10, [0.98, 0.5, 0.55, 1.0], 1.0);
    }
    for (x, y) in [(-0.40, 0.30), (0.50, 0.19), (0.17, -0.38), (-0.30, -0.18)] {
        p.disk(x, y, bz(0.098), 0.022, 16, BLUE, 1.0);
        p.bar((x - 0.018, y - 0.006), (x + 0.018, y + 0.006), 0.006, 0.006, bz(0.100), 0.0, INK, 0.0);
    }

    // ---- the window: faint glass with a bright edge and a reflection ----
    let gz = BACK_TOP - 0.004;
    let n = 48;
    for i in 0..n {
        let a0 = TAU * i as f32 / n as f32;
        let a1 = TAU * (i + 1) as f32 / n as f32;
        let (c0, s0, c1, s1) = (WINDOW_R * a0.cos(), WINDOW_R * a0.sin(), WINDOW_R * a1.cos(), WINDOW_R * a1.sin());
        p.glass([0.0, 0.0, gz], [c0, s0, gz], [c1, s1, gz], [0.6, 0.85, 1.0, 0.05]);
        p.line([c0, s0, gz], [c1, s1, gz], [0.75, 0.9, 1.0, 1.0]);
    }
    let streak = [1.0, 1.0, 1.0, 0.07];
    p.glass([-0.30, 0.34, gz], [-0.18, 0.40, gz], [0.12, -0.30, gz], streak);
    p.glass([-0.30, 0.34, gz], [0.12, -0.30, gz], [0.00, -0.36, gz], streak);
}
