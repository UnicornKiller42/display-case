//! Face finder: a small port of the pico object detector
//! (Nenad Markus, MIT license, see assets/facefinder-LICENSE.txt).
//! It scans a grayscale frame with a cascade of tiny decision trees
//! and returns the strongest face as (row, col, size).

pub struct Cascade {
    tdepth: usize,
    ntrees: usize,
    tcodes: Vec<i8>,
    tpreds: Vec<f32>,
    thresh: Vec<f32>,
}

fn rd_i32(b: &[u8], p: usize) -> i32 {
    i32::from_le_bytes([b[p], b[p + 1], b[p + 2], b[p + 3]])
}
fn rd_f32(b: &[u8], p: usize) -> f32 {
    f32::from_le_bytes([b[p], b[p + 1], b[p + 2], b[p + 3]])
}

impl Cascade {
    pub fn parse(bytes: &[u8]) -> Option<Cascade> {
        if bytes.len() < 16 {
            return None;
        }
        let mut p = 8;
        let tdepth = rd_i32(bytes, p) as usize;
        p += 4;
        let ntrees = rd_i32(bytes, p) as usize;
        p += 4;
        if tdepth == 0 || tdepth > 12 || ntrees == 0 || ntrees > 10000 {
            return None;
        }
        let leaves = 1usize << tdepth;
        let mut tcodes = Vec::with_capacity(ntrees * 4 * leaves);
        let mut tpreds = Vec::with_capacity(ntrees * leaves);
        let mut thresh = Vec::with_capacity(ntrees);
        for _ in 0..ntrees {
            let n = 4 * leaves - 4;
            if p + n + 4 * leaves + 4 > bytes.len() {
                return None;
            }
            tcodes.extend_from_slice(&[0, 0, 0, 0]);
            tcodes.extend(bytes[p..p + n].iter().map(|&b| b as i8));
            p += n;
            for _ in 0..leaves {
                tpreds.push(rd_f32(bytes, p));
                p += 4;
            }
            thresh.push(rd_f32(bytes, p));
            p += 4;
        }
        Some(Cascade { tdepth, ntrees, tcodes, tpreds, thresh })
    }

    fn classify(&self, r: i32, c: i32, s: i32, px: &[u8], w: i32, h: i32) -> f32 {
        let r = r * 256;
        let c = c * 256;
        let leaves = 1usize << self.tdepth;
        let mut root = 0usize;
        let mut o = 0.0f32;
        let get = |rr: i32, cc: i32| -> u8 {
            let y = (rr >> 8).clamp(0, h - 1);
            let x = (cc >> 8).clamp(0, w - 1);
            px[(y * w + x) as usize]
        };
        for i in 0..self.ntrees {
            let mut idx = 1usize;
            for _ in 0..self.tdepth {
                let t = &self.tcodes[root + 4 * idx..root + 4 * idx + 4];
                let a = get(r + t[0] as i32 * s, c + t[1] as i32 * s);
                let b = get(r + t[2] as i32 * s, c + t[3] as i32 * s);
                idx = 2 * idx + (a <= b) as usize;
            }
            o += self.tpreds[leaves * i + idx - leaves];
            if o <= self.thresh[i] {
                return -1.0;
            }
            root += 4 * leaves;
        }
        o - self.thresh[self.ntrees - 1]
    }

    /// Returns all raw detections as (row, col, size, score).
    pub fn scan(&self, px: &[u8], w: i32, h: i32, minsize: f32) -> Vec<[f32; 4]> {
        let mut dets = Vec::new();
        let maxsize = (w.min(h)) as f32;
        let mut scale = minsize;
        while scale <= maxsize {
            let step = ((0.1 * scale) as i32).max(1);
            let offset = (scale / 2.0 + 1.0) as i32;
            let s = scale as i32;
            let mut r = offset;
            while r <= h - offset {
                let mut c = offset;
                while c <= w - offset {
                    let q = self.classify(r, c, s, px, w, h);
                    if q > 0.0 {
                        dets.push([r as f32, c as f32, scale, q]);
                    }
                    c += step;
                }
                r += step;
            }
            scale *= 1.1;
        }
        dets
    }
}

fn iou(a: &[f32; 4], b: &[f32; 4]) -> f32 {
    let over_r = ((a[0] + a[2] / 2.0).min(b[0] + b[2] / 2.0) - (a[0] - a[2] / 2.0).max(b[0] - b[2] / 2.0)).max(0.0);
    let over_c = ((a[1] + a[2] / 2.0).min(b[1] + b[2] / 2.0) - (a[1] - a[2] / 2.0).max(b[1] - b[2] / 2.0)).max(0.0);
    over_r * over_c / (a[2] * a[2] + b[2] * b[2] - over_r * over_c)
}

/// Groups overlapping detections and returns the clusters, best first.
pub fn cluster(mut dets: Vec<[f32; 4]>) -> Vec<[f32; 4]> {
    dets.sort_by(|a, b| b[3].partial_cmp(&a[3]).unwrap_or(core::cmp::Ordering::Equal));
    let mut used = vec![false; dets.len()];
    let mut out = Vec::new();
    for i in 0..dets.len() {
        if used[i] {
            continue;
        }
        let (mut r, mut c, mut s, mut q, mut n) = (0.0, 0.0, 0.0, 0.0, 0.0);
        for j in i..dets.len() {
            if !used[j] && iou(&dets[i], &dets[j]) > 0.2 {
                used[j] = true;
                r += dets[j][0];
                c += dets[j][1];
                s += dets[j][2];
                q += dets[j][3];
                n += 1.0;
            }
        }
        if n > 0.0 {
            out.push([r / n, c / n, s / n, q]);
        }
    }
    out.sort_by(|a, b| b[3].partial_cmp(&a[3]).unwrap_or(core::cmp::Ordering::Equal));
    out
}
