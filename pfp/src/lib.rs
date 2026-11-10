//! BallsMaker — seeded metaball-blob avatars. Rust port of
//! ballsmaker.pages.dev: scatter 4–7 balls, blur, hard alpha-threshold
//! (the "goo" filter) so they fuse into one blob, then drop auto-placed
//! capsule eyes on it. Deterministic per seed, so `:::pfp:::` and
//! `verity bot pfp --seed` reproduce exactly.

use thiserror::Error;

type Result<T> = std::result::Result<T, PfpError>;

#[derive(Debug, Error)]
pub enum PfpError {
    #[error("{0}")]
    Other(String),
}

impl From<PfpError> for std::io::Error {
    fn from(e: PfpError) -> Self {
        std::io::Error::new(std::io::ErrorKind::Other, e.to_string())
    }
}
use tiny_skia::*;

/// xorshift64* — small, fast, plenty for art.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }
    fn f(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + self.f() * (hi - lo)
    }
    fn u(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

/// HSL → 8-bit RGB. Hues wrap, s/l clamp.
fn hsl(h: f64, s: f64, l: f64) -> (u8, u8, u8) {
    let h = h.rem_euclid(360.0) / 60.0;
    let s = s.clamp(0.0, 1.0);
    let l = l.clamp(0.0, 1.0);
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - (h % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r, g, b) = match h as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    (
        ((r + m) * 255.0) as u8,
        ((g + m) * 255.0) as u8,
        ((b + m) * 255.0) as u8,
    )
}

/// One horizontal + vertical box-blur pass on an alpha buffer.
fn box_blur(a: &mut [u8], w: usize, h: usize, r: usize, tmp: &mut [u8]) {
    let n = 2 * r + 1;
    for y in 0..h {
        let row = y * w;
        let mut acc: u32 = 0;
        for x in 0..w {
            let add = a[row + (x + r).min(w - 1)] as u32;
            let sub = if x > r { a[row + x - r - 1] as u32 } else { 0 };
            acc += add;
            acc = acc.saturating_sub(sub);
            tmp[row + x] = (acc / n as u32) as u8;
        }
    }
    for x in 0..w {
        let mut acc: u32 = 0;
        for y in 0..h {
            let add = tmp[(y + r).min(h - 1) * w + x] as u32;
            let sub = if y > r {
                tmp[(y - r - 1) * w + x] as u32
            } else {
                0
            };
            acc += add;
            acc = acc.saturating_sub(sub);
            a[y * w + x] = (acc / n as u32) as u8;
        }
    }
}

/// Render a BallsMaker blob at `size`×`size`, return PNG bytes.
/// Black goo blob, white stadium eyes, white bg.
pub fn render(seed: u64, size: u32) -> Result<Vec<u8>> {
    render_opts(seed, size, None, true)
}

/// [`render`] with knobs: `hue` = bg hue in degrees (None → white),
/// `small` = the optional small-ball layer of the scatter.
pub fn render_opts(
    seed: u64,
    size: u32,
    hue: Option<f64>,
    small: bool,
) -> Result<Vec<u8>> {
    let mut rng = Rng(seed.max(1));
    let s = size as f32;
    let k = s / 900.0; // the original canvas is 900×900
    let w = size as usize;

    // Scatter → goo → validate, rerolling until every ball fuses into
    // ONE blob that fully covers the fixed eyes — islands and
    // floating eyes are invalid. The rng keeps drawing across
    // attempts, so a seed always lands on the same accepted scatter.
    // The disc fallback is unreachable in practice.
    let cover = (0..32)
        .find_map(|_| attempt(&mut rng, s, k, w, small))
        .unwrap_or_else(|| centered_disc(w));

    // 4. Composite: off-white #f9f9f9 bg or a vivid hue → Grok's
    //    near-black #0a0a0a blob (lerped, not multiplied to #000).
    let mut px = Pixmap::new(size, size)
        .ok_or_else(|| PfpError::Other("pfp: pixmap alloc failed".into()))?;
    let (br_, bg_, bb_) = match hue {
        Some(h) => hsl(h, 0.62, 0.5),
        None => (249, 249, 249),
    };
    px.fill(Color::from_rgba8(br_, bg_, bb_, 255));
    const BODY: (u16, u16, u16) = (10, 10, 10); // #0a0a0a
    for (i, cov) in cover.iter().enumerate() {
        let c = *cov as u16;
        if c == 0 {
            continue;
        }
        // lerp bg → body at coverage c
        let dst = px.pixels()[i];
        px.pixels_mut()[i] = PremultipliedColorU8::from_rgba(
            ((dst.red() as u16 * (255 - c) + BODY.0 * c) / 255) as u8,
            ((dst.green() as u16 * (255 - c) + BODY.1 * c) / 255) as u8,
            ((dst.blue() as u16 * (255 - c) + BODY.2 * c) / 255) as u8,
            dst.alpha(),
        )
        .unwrap_or(dst);
    }

    // 5. Eyes — Grok Bot spec: two capsule cut-outs leaning `\`
    //    ~24° off vertical (tops to the upper-left, parallel), sat
    //    above the midline with an up-right gaze; the right eye is
    //    narrower (~0.72×) like it's on a sphere's edge. Cut-outs,
    //    so they're painted in the bg colour, not white.
    let gap = s * 0.085;
    let esz = s * 0.04;
    let eh = esz * 2.4;
    let ey = s * 0.46;
    let ecx = s * 0.51;
    let mut eye = Paint::default();
    eye.set_color_rgba8(br_, bg_, bb_, 255);
    eye.anti_alias = true;
    for (ex, wm) in [(ecx - gap / 2.0, 1.0f32), (ecx + gap / 2.0, 0.72)] {
        let ew = esz * wm;
        let half = (eh - ew) / 2.0;
        // stadium in local space (rect + two cap discs), rotated
        // -24° about the eye centre for the `\` lean
        let mut pb = PathBuilder::new();
        if let Some(rect) = Rect::from_xywh(-ew / 2.0, -half, ew, half * 2.0) {
            pb.push_rect(rect);
        }
        pb.push_circle(0.0, -half, ew / 2.0);
        pb.push_circle(0.0, half, ew / 2.0);
        if let Some(p) = pb
            .finish()
            .and_then(|p| p.transform(Transform::from_rotate(-24.0)))
            .and_then(|p| p.transform(Transform::from_translate(ex, ey)))
        {
            px.fill_path(&p, &eye, FillRule::Winding, Transform::identity(), None);
        }
    }

    px.encode_png()
        .map_err(|e| PfpError::Other(format!("pfp: png encode: {e}")))
}

/// One scatter+render attempt. Returns the coverage mask only when
/// the goo fuses into a single connected blob that fully covers both
/// fixed eyes — the two invariants of a valid BallsMaker face.
fn attempt(rng: &mut Rng, s: f32, k: f32, w: usize, small: bool) -> Option<Vec<u8>> {
    let mw = w * 2;

    // 1. Ball scatter — exactly one big ball near the centre, then
    //    2–3 medium balls hugging it (capped at 0.7× the big ball so
    //    they stay bumps, not rival lobes), then (optionally, and
    //    only on top of ≥2 mediums) 2–3 small balls hugging a small
    //    ball or the big one. Every child centres inside its parent
    //    but pokes well past the rim, so all balls touch and the
    //    goo can't form islands — or perfect circles.
    let (bx, by) = (
        s * 0.5 + (rng.f() as f32 - 0.5) * 70.0 * k,
        s * 0.5 + (rng.f() as f32 - 0.5) * 70.0 * k,
    );
    let big_r = rng.range(100.0, 150.0) as f32 * k;
    let mut balls = vec![(bx, by, big_r)];
    let n_med = (2 + rng.u(2)) as usize;
    for _ in 0..n_med {
        balls.push(child_ball(rng, bx, by, big_r, 60.0, (big_r as f64 * 0.7).min(100.0)));
    }
    if small && n_med >= 2 {
        // twos or threes — never a lonely one
        for _ in 0..2 + rng.u(2) {
            // centre inside a small ball when one exists, else the
            // big one — same hugging rule as the mediums
            let (px, py, pr) = if balls.len() > 1 + n_med {
                balls[1 + n_med + rng.u((balls.len() - 1 - n_med) as u64) as usize]
            } else {
                balls[0]
            };
            balls.push(child_ball(rng, px, py, pr, 30.0, (pr as f64).min(55.0)));
        }
    }
    // Seeded size target — blobs read roughly uniform but not
    // identical, ~50–72% of the canvas.
    let target = rng.range(0.5, 0.72) as f32;

    // 2. Alpha mask at 2× — white circles → 3× box blur ≈ Gaussian
    //    (radius 42 at 900px — 1.5× the site's blur 28, for extra
    //    goo fusion) → hard threshold at 0.5.
    let mut alpha = vec![0u8; mw * mw];
    {
        let mut px = Pixmap::new(mw as u32, mw as u32)?;
        let mut paint = Paint::default();
        paint.set_color_rgba8(255, 255, 255, 255);
        paint.anti_alias = false;
        for &(x, y, r) in &balls {
            let mut pb = PathBuilder::new();
            pb.push_circle(x * 2.0, y * 2.0, r * 2.0);
            if let Some(p) = pb.finish() {
                px.fill_path(&p, &paint, FillRule::Winding, Transform::identity(), None);
            }
        }
        for (i, p) in px.pixels().iter().enumerate() {
            alpha[i] = p.alpha();
        }
    }
    let mut tmp = vec![0u8; mw * mw];
    let br = (42.0 * k).max(4.0) as usize;
    for _ in 0..3 {
        box_blur(&mut alpha, mw, mw, br, &mut tmp);
    }

    // 3a. Threshold → largest connected component via flood fill.
    //    bc == total means every ball fused into one island.
    let mut total = 0u64;
    for y in 0..mw {
        for x in 0..mw {
            let on = alpha[y * mw + x] >= 128;
            alpha[y * mw + x] = if on { 255 } else { 0 };
            total += on as u64;
        }
    }
    let mut vis = vec![0u8; mw * mw];
    let mut stack: Vec<u32> = Vec::new();
    let (mut bc, mut bsx, mut bsy) = (0u64, 0u64, 0u64);
    let (mut bx0, mut bx1, mut by0, mut by1) = (0usize, 0usize, 0usize, 0usize);
    for i in 0..mw * mw {
        if alpha[i] == 0 || vis[i] != 0 {
            continue;
        }
        let (mut cc, mut csx, mut csy) = (0u64, 0u64, 0u64);
        let (mut cx0, mut cx1, mut cy0, mut cy1) = (mw, 0usize, mw, 0usize);
        stack.push(i as u32);
        vis[i] = 1;
        while let Some(p) = stack.pop() {
            let p = p as usize;
            let (px, py) = (p % mw, p / mw);
            cc += 1;
            csx += px as u64;
            csy += py as u64;
            cx0 = cx0.min(px);
            cx1 = cx1.max(px);
            cy0 = cy0.min(py);
            cy1 = cy1.max(py);
            macro_rules! n {
                ($q:expr) => {
                    let q = $q;
                    if alpha[q] != 0 && vis[q] == 0 {
                        vis[q] = 1;
                        stack.push(q as u32);
                    }
                };
            }
            if px > 0 {
                n!(p - 1);
            }
            if px + 1 < mw {
                n!(p + 1);
            }
            if py > 0 {
                n!(p - mw);
            }
            if py + 1 < mw {
                n!(p + mw);
            }
        }
        if cc > bc {
            (bc, bsx, bsy) = (cc, csx, csy);
            (bx0, bx1, by0, by1) = (cx0, cx1, cy0, cy1);
        }
    }
    if bc == 0 || bc != total {
        return None; // empty, or islands — invalid
    }

    // 3b. Resample centred on the centroid at a normalized scale —
    //     `target` varies per seed so blobs vary in size.
    let (ccx, ccy) = (bsx as f32 / bc as f32, bsy as f32 / bc as f32);
    let extent = ((bx1 - bx0).max(by1 - by0) as f32).max(1.0);
    let scale = (mw as f32 * target / extent).clamp(0.4, 2.5);
    let mut mask = vec![0u8; mw * mw];
    for y in 0..mw {
        for x in 0..mw {
            // Offset from canvas centre shrinks by `scale`, blowing
            // small blobs up and shrinking big ones down to the
            // seeded target extent.
            let ax = ccx + (x as f32 - mw as f32 / 2.0) / scale;
            let ay = ccy + (y as f32 - mw as f32 / 2.0) / scale;
            let (x0, y0) = (ax.floor() as i64, ay.floor() as i64);
            let (fx, fy) = (ax - x0 as f32, ay - y0 as f32);
            let g = |gx: i64, gy: i64| -> f32 {
                if gx >= 0 && gy >= 0 && (gx as usize) < mw && (gy as usize) < mw {
                    alpha[gy as usize * mw + gx as usize] as f32
                } else {
                    0.0
                }
            };
            let v = (g(x0, y0) * (1.0 - fx) + g(x0 + 1, y0) * fx) * (1.0 - fy)
                + (g(x0, y0 + 1) * (1.0 - fx) + g(x0 + 1, y0 + 1) * fx) * fy;
            mask[y * mw + x] = if v >= 128.0 { 255 } else { 0 };
        }
    }
    if !eyes_covered(&mask, mw) {
        return None; // eyes would float — invalid
    }

    // 3c. Downsample 2× → soft coverage edge.
    let mut cover = vec![0u8; w * w];
    for y in 0..w {
        for x in 0..w {
            let i = y * 2 * mw + x * 2;
            cover[y * w + x] = ((mask[i] as u16
                + mask[i + 1] as u16
                + mask[i + mw] as u16
                + mask[i + mw + 1] as u16)
                / 4) as u8;
        }
    }
    Some(cover)
}

/// Child ball hugging a parent: centre inside the parent (d < pr)
/// and rim well past its edge — d ∈ (pr − 0.65·r, pr) puts 35–100%
/// of the child's radius outside, so bumps actually read instead of
/// melting into a near-circle under the blur.
fn child_ball(rng: &mut Rng, px: f32, py: f32, pr: f32, lo: f64, hi: f64) -> (f32, f32, f32) {
    let r = rng.range(lo, hi.max(lo)) as f32;
    let a = rng.range(0.0, std::f64::consts::TAU) as f32;
    let d_min = (pr - 0.65 * r).max(0.0);
    let d = d_min + rng.f() as f32 * (pr - d_min);
    (px + a.cos() * d, py + a.sin() * d, r)
}

/// Do the tilted stadium eyes land fully on the blob? Checked in 2×
/// mask space by mapping each pixel back into the eye's local frame
/// (inverse of the −24° rotation used to draw them).
fn eyes_covered(mask: &[u8], mw: usize) -> bool {
    let mwf = mw as f32;
    let (ecx, ey) = (0.51 * mwf, 0.46 * mwf);
    let gap = 0.0425 * mwf;
    let hh = 0.048 * mwf; // esz·2.4/2 in mask units
    let (cos, sin) = (24f32.to_radians().cos(), 24f32.to_radians().sin());
    for (ecx, hw) in [(ecx - gap, 0.02 * mwf), (ecx + gap, 0.0144 * mwf)] {
        let ch = hh - hw;
        let r = (hh + 1.0) as i64;
        let (cx, cy) = (ecx as i64, ey as i64);
        for y in (cy - r).max(0)..(cy + r).min(mw as i64) {
            for x in (cx - r).max(0)..(cx + r).min(mw as i64) {
                // world → local: rotate by +24° about the eye centre
                let (dx, dy) = (x as f32 - ecx, y as f32 - ey);
                let (ax, ay) = (
                    (dx * cos - dy * sin).abs(),
                    (dx * sin + dy * cos).abs(),
                );
                let inside = ax <= hw
                    && (ay <= ch || ax * ax + (ay - ch) * (ay - ch) <= hw * hw);
                if inside && mask[y as usize * mw + x as usize] != 255 {
                    return false;
                }
            }
        }
    }
    true
}

/// Unconditional fallback: a centred disc. Always one component
/// covering the eyes.
fn centered_disc(w: usize) -> Vec<u8> {
    let r = 0.3 * w as f32;
    let c = w as f32 * 0.5;
    let mut cover = vec![0u8; w * w];
    for y in 0..w {
        for x in 0..w {
            let (dx, dy) = (x as f32 - c, y as f32 - c);
            cover[y * w + x] = if dx * dx + dy * dy <= r * r { 255 } else { 0 };
        }
    }
    cover
}

/// Stable seed for a bot name — same name, same face, unless an
/// explicit seed overrides it.
pub fn name_seed(name: &str) -> u64 {
    // FNV-1a
    let mut h: u64 = 0xcbf29ce484222325;
    for b in name.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_png() {
        let png = render(42, 256).unwrap();
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        assert!(png.len() > 500);
    }

    #[test]
    fn deterministic_per_seed() {
        assert_eq!(render(7, 128).unwrap(), render(7, 128).unwrap());
        assert_ne!(render(7, 128).unwrap(), render(8, 128).unwrap());
    }
}
