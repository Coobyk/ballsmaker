//! BallsMaker — seeded geometric avatars as SVG. One regular shape
//! (circle, square, triangle, pentagon, hexagon, star, capsule,
//! diamond) in near-black on off-white, two stadium eye cut-outs.
//! Deterministic per seed, same seed same face.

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

const BODY: &str = "#0a0a0a";

/// Regular n-gon as a polygon points list around (c,c).
fn ngon(n: usize, c: f64, r: f64, rot: f64) -> String {
    (0..n)
        .map(|i| {
            let a = rot + i as f64 * std::f64::consts::TAU / n as f64;
            format!("{:.1},{:.1}", c + r * a.cos(), c + r * a.sin())
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// n-gon element; stroke trick rounds the corners by `cr`.
fn poly(pts: String, cr: f64) -> String {
    format!(
        "<polygon points='{pts}' fill='{BODY}' stroke='{BODY}' \
         stroke-width='{:.1}' stroke-linejoin='round'/>",
        cr * 2.0
    )
}

/// Render a BallsMaker avatar at `size`×`size`, return SVG bytes.
/// Near-black shape on off-white, two stadium eye cut-outs.
pub fn render(seed: u64, size: u32) -> Result<Vec<u8>> {
    render_opts(seed, size, None, true)
}

/// [`render`] with knobs: `hue` = bg hue in degrees (None →
/// off-white), `eyes` = draw the eye pair (false → body only, for
/// live compositing of cursor-tracking eyes).
pub fn render_opts(
    seed: u64,
    size: u32,
    hue: Option<f64>,
    eyes: bool,
) -> Result<Vec<u8>> {
    if size == 0 {
        return Err(PfpError::Other("pfp: size 0".into()));
    }
    let mut rng = Rng(seed.max(1));
    let s = size as f64;
    let c = s * 0.5;
    let bgc = match hue {
        Some(h) => {
            let (r, g, b) = hsl(h, 0.62, 0.5);
            format!("#{r:02x}{g:02x}{b:02x}")
        }
        None => "#f9f9f9".into(),
    };

    // seeded extent ~52–70% of the canvas, and a small tilt so even
    // symmetric shapes feel less rigid
    let r = s * rng.range(0.52, 0.7) / 2.0;
    let tilt = rng.range(-0.12, 0.12);
    let up = -std::f64::consts::FRAC_PI_2 + tilt;
    let cr = r * 0.09; // corner rounding for polygons

    let body = match rng.u(8) {
        0 => format!("<circle cx='{c:.1}' cy='{c:.1}' r='{r:.1}' fill='{BODY}'/>"),
        1 => {
            let d = r * 1.9;
            format!(
                "<rect x='{:.1}' y='{:.1}' width='{d:.1}' height='{d:.1}' \
                 rx='{:.1}' fill='{BODY}'/>",
                c - d / 2.0,
                c - d / 2.0,
                r * 0.2
            )
        }
        // circumradius scaled so the bbox lands near 2r
        2 => poly(ngon(3, c, r * 1.16, up), cr), // triangle
        3 => poly(ngon(5, c, r * 1.05, up), cr), // pentagon
        4 => poly(ngon(6, c, r, tilt), cr),      // hexagon, flat-top
        5 => poly(star(c, r * 1.1, up), cr),     // 5-point star
        6 => {
            let (w, h) = (r * 1.25, r * 2.0);
            format!(
                "<rect x='{:.1}' y='{:.1}' width='{w:.1}' height='{h:.1}' \
                 rx='{:.1}' fill='{BODY}'/>",
                c - w / 2.0,
                c - h / 2.0,
                w / 2.0
            )
        }
        _ => poly(ngon(4, c, r * 1.41, tilt), cr), // diamond
    };

    let mut svg = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 {size} {size}'>\
         <rect width='{size}' height='{size}' fill='{bgc}'/>{body}"
    );
    if eyes {
        // stadium cut-outs — rect with rx = w/2, painted bg colour
        let (gap, ew, eh, ey) = (s * 0.085, s * 0.04, s * 0.06, s * 0.5);
        for ex in [c - gap / 2.0, c + gap / 2.0] {
            svg += &format!(
                "<rect x='{:.1}' y='{:.1}' width='{ew:.1}' height='{eh:.1}' \
                 rx='{:.1}' fill='{bgc}'/>",
                ex - ew / 2.0,
                ey - eh / 2.0,
                ew / 2.0
            );
        }
    }
    svg += "</svg>";
    Ok(svg.into_bytes())
}

/// 5-point star points list around (c,c), outer r, inner 0.45·r.
fn star(c: f64, r: f64, rot: f64) -> String {
    (0..10)
        .map(|i| {
            let rr = if i % 2 == 0 { r } else { r * 0.45 };
            let a = rot + i as f64 * std::f64::consts::TAU / 10.0;
            format!("{:.1},{:.1}", c + rr * a.cos(), c + rr * a.sin())
        })
        .collect::<Vec<_>>()
        .join(" ")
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
    fn renders_svg() {
        let svg = render(42, 256).unwrap();
        assert!(svg.starts_with(b"<svg"));
        assert!(svg.len() > 200);
    }

    #[test]
    fn deterministic_per_seed() {
        assert_eq!(render(7, 128).unwrap(), render(7, 128).unwrap());
        assert_ne!(render(7, 128).unwrap(), render(8, 128).unwrap());
    }
}
