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
/// Faithful to ballsmaker.pages.dev: black goo blob, white stadium
/// eyes, white bg. `hue` swaps in a vivid background.
pub fn render(seed: u64, size: u32) -> Result<Vec<u8>> {
    render_opts(seed, size, None)
}

/// [`render`] with a knob: `hue` = bg hue in degrees (None → white).
pub fn render_opts(seed: u64, size: u32, hue: Option<f64>) -> Result<Vec<u8>> {
    let mut rng = Rng(seed.max(1));
    let s = size as f32;
    let k = s / 900.0; // the original canvas is 900×900

    // 1. Ball scatter — port of the site's randomBlob(): center ±120,
    //    4–7 balls at random angle/distance ≤170 (y squashed 0.75),
    //    radius 50–140.
    let cx = s * 0.5 + (rng.f() as f32 - 0.5) * 120.0 * k;
    let cy = s * 0.5 + (rng.f() as f32 - 0.5) * 120.0 * k;
    let n = 4 + rng.u(4);
    let mut balls = Vec::with_capacity(n as usize);
    for _ in 0..n {
        let a = rng.range(0.0, std::f64::consts::TAU) as f32;
        let d = rng.range(0.0, 170.0) as f32 * k;
        balls.push((
            cx + a.cos() * d,
            cy + a.sin() * d * 0.75,
            rng.range(50.0, 140.0) as f32 * k,
        ));
    }

    // 2. Alpha mask at 2× — white circles → 3× box blur ≈ Gaussian
    //    (radius 42 at 900px — 1.5× the site's blur 28, for extra
    //    goo fusion) → hard threshold at 0.5 → downsample 2× for
    //    smooth goo edges.
    let w = size as usize;
    let mw = w * 2;
    let mut alpha = vec![0u8; mw * mw];
    {
        let mut px = Pixmap::new((size * 2).max(1), (size * 2).max(1))
            .ok_or_else(|| PfpError::Other("pfp: pixmap alloc failed".into()))?;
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

    // 3. Threshold in supersampled space → largest connected
    //    component's centroid + extent (a stray unfused ball
    //    shouldn't drag the face off-centre — it just trails the main
    //    blob). The mask is resampled centred on that centroid at a
    //    normalized scale so every blob reads the same size at a
    //    glance; the 2× downsample keeps a soft coverage edge.
    for y in 0..mw {
        for x in 0..mw {
            alpha[y * mw + x] = if alpha[y * mw + x] >= 128 { 255 } else { 0 };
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
    if bc == 0 {
        return Err(PfpError::Other("pfp: empty blob".into()));
    }
    let (ccx, ccy) = (bsx as f32 / bc as f32, bsy as f32 / bc as f32);
    let extent = ((bx1 - bx0).max(by1 - by0) as f32).max(1.0);
    let scale = (mw as f32 * 0.6 / extent).clamp(0.4, 2.5);
    let mut mask = vec![0u8; mw * mw];
    for y in 0..mw {
        for x in 0..mw {
            // Resample around the centroid — the offset from canvas
            // centre shrinks by `scale`, blowing small blobs up and
            // shrinking big ones down to ~60% of the canvas.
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
    // 4. Composite: white bg (the site's default) or a vivid hue →
    //    pure-black blob, matching the export's fillStyle "#000".
    let mut px = Pixmap::new(size, size)
        .ok_or_else(|| PfpError::Other("pfp: pixmap alloc failed".into()))?;
    let (br_, bg_, bb_) = match hue {
        Some(h) => hsl(h, 0.62, 0.5),
        None => (255, 255, 255),
    };
    px.fill(Color::from_rgba8(br_, bg_, bb_, 255));
    for (i, cov) in cover.iter().enumerate() {
        let c = *cov as u16;
        if c == 0 {
            continue;
        }
        // black blob over bg at coverage c → bg * (1 - c/255)
        let dst = px.pixels()[i];
        px.pixels_mut()[i] = PremultipliedColorU8::from_rgba(
            (dst.red() as u16 * (255 - c) / 255) as u8,
            (dst.green() as u16 * (255 - c) / 255) as u8,
            (dst.blue() as u16 * (255 - c) / 255) as u8,
            dst.alpha(),
        )
        .unwrap_or(dst);
    }

    // 5. Eyes — a fixed-size stadium pair centered on the canvas.
    //    Same eyes on every render, so faces differ only in blob
    //    shape around them.
    let gap = s * 0.085;
    let esz = s * 0.04;
    let (ew, eh) = (esz, esz * 1.5);
    let ey = s * 0.5;
    let mut eye = Paint::default();
    eye.set_color_rgba8(255, 255, 255, 255);
    eye.anti_alias = true;
    for ex in [s * 0.5 - gap / 2.0, s * 0.5 + gap / 2.0] {
        // Eye capsule — a stadium (rect + two cap discs), matching the
        // site's roundRect. A plain oval reads egg-shaped, not right.
        let half = (eh - ew) / 2.0;
        if let Some(rect) = Rect::from_xywh(ex - ew / 2.0, ey - half, ew, half * 2.0) {
            let mut pb = PathBuilder::new();
            pb.push_rect(rect);
            if let Some(p) = pb.finish() {
                px.fill_path(&p, &eye, FillRule::Winding, Transform::identity(), None);
            }
        }
        for cy in [ey - half, ey + half] {
            let mut pb = PathBuilder::new();
            pb.push_circle(ex, cy, ew / 2.0);
            if let Some(p) = pb.finish() {
                px.fill_path(&p, &eye, FillRule::Winding, Transform::identity(), None);
            }
        }
    }

    px.encode_png()
        .map_err(|e| PfpError::Other(format!("pfp: png encode: {e}")))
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
