//! BallsMaker — seeded geometric avatars as SVG. One regular shape
//! (circle, square, triangle, pentagon, hexagon, star, capsule,
//! diamond) in near-black — or one solid colour — on off-white, two
//! stadium eye cut-outs. Deterministic per seed, same seed same face.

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

/// Regular n-gon as vertices around (c,c).
fn ngon(n: usize, c: f64, r: f64, rot: f64) -> Vec<(f64, f64)> {
    (0..n)
        .map(|i| {
            let a = rot + i as f64 * std::f64::consts::TAU / n as f64;
            (c + r * a.cos(), c + r * a.sin())
        })
        .collect()
}

/// 5-point star vertices around (c,c), outer r, inner 0.45·r.
fn star(c: f64, r: f64, rot: f64) -> Vec<(f64, f64)> {
    (0..10)
        .map(|i| {
            let rr = if i % 2 == 0 { r } else { r * 0.45 };
            let a = rot + i as f64 * std::f64::consts::TAU / 10.0;
            (c + rr * a.cos(), c + rr * a.sin())
        })
        .collect()
}

/// Stadium (capsule) outline — two straights joined by two true
/// semicircle arcs, tilted `tilt` radians about (c,c).
fn capsule_path(c: f64, w: f64, h: f64, tilt: f64) -> String {
    let (r, ch) = (w / 2.0, (h - w) / 2.0);
    let (cs, sn) = (tilt.cos(), tilt.sin());
    let rot = |x: f64, y: f64| (c + x * cs - y * sn, c + x * sn + y * cs);
    let (lt, lb) = (rot(-r, -ch), rot(-r, ch));
    let (rb, rt) = (rot(r, ch), rot(r, -ch));
    format!(
        "M{:.1},{:.1}L{:.1},{:.1}A{r:.1},{r:.1} 0 0 0 {:.1},{:.1}\
         L{:.1},{:.1}A{r:.1},{r:.1} 0 0 0 {:.1},{:.1}Z",
        lt.0, lt.1, lb.0, lb.1, rb.0, rb.1, rt.0, rt.1, lt.0, lt.1
    )
}

/// Render a BallsMaker avatar at `size`×`size`, return SVG bytes.
/// Near-black shape on off-white, two stadium eye cut-outs.
pub fn render(seed: u64, size: u32) -> Result<Vec<u8>> {
    render_opts(seed, size, None, true)
}

/// [`render`] with knobs: `hue` paints the shape one solid colour
/// (None → near-black), `eyes` = draw the eye pair (false → body
/// only, for live compositing of cursor-tracking eyes). Background
/// is always off-white.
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
    let bgc = "#f9f9f9";
    let body = match hue {
        Some(h) => {
            let (r, g, b) = hsl(h, 0.72, 0.55);
            format!("#{r:02x}{g:02x}{b:02x}")
        }
        None => BODY.into(),
    };

    // seeded extent ~52–70% of the canvas, and a small tilt so even
    // symmetric shapes feel less rigid
    let r = s * rng.range(0.52, 0.7) / 2.0;
    let tilt = rng.range(-0.15, 0.15);
    let up = -std::f64::consts::FRAC_PI_2 + tilt;

    // each shape emitted straight as path math — arcs for circle /
    // capsule, one continuous bézier loop for the polygon family
    let path = match rng.u(8) {
        0 => format!(
            "M{:.1},{:.1}A{r:.1},{r:.1} 0 1,0 {:.1},{:.1}A{r:.1},{r:.1} 0 1,0 {:.1},{:.1}Z",
            c - r, c, c + r, c, c - r, c
        ),
        1 => blob(&ngon(4, c, r * 1.35, std::f64::consts::FRAC_PI_4 + tilt), &mut rng), // square
        2 => blob(&ngon(3, c, r * 1.16, up), &mut rng),       // triangle
        3 => blob(&ngon(5, c, r * 1.05, up), &mut rng),       // pentagon
        4 => blob(&ngon(6, c, r, tilt), &mut rng),            // hexagon
        5 => blob(&star(c, r * 1.1, up), &mut rng),           // star
        6 => capsule_path(c, r * 1.25, r * 2.0, tilt),        // capsule
        _ => blob(&ngon(4, c, r * 1.41, tilt), &mut rng),     // diamond
    };

    let mut svg = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 {size} {size}'>\
         <rect width='{size}' height='{size}' fill='{bgc}'/>\
         <path d='{path}' fill='{body}'/>"
    );
    if eyes {
        // stadium cut-outs — rect with rx = w/2, painted bg colour
        let (gap, ew, eh, ey) = (s * 0.09, s * 0.05, s * 0.12, s * 0.5);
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

/// Closed Catmull–Rom blob through a vertex loop — every vertex
/// plus a midpoint per edge become spline anchors (midpoints get a
/// tiny seeded nudge off the edge for organic wobble), emitted as
/// cubic Béziers with seeded tension. τ < 1 hugs the polygon,
/// τ > 1 melts it.
fn blob(v: &[(f64, f64)], rng: &mut Rng) -> String {
    let n = v.len();
    let tau = rng.range(0.85, 1.3) / 6.0;
    let mut a: Vec<(f64, f64)> = Vec::with_capacity(n * 2);
    for i in 0..n {
        let (x0, y0) = v[i];
        let (x1, y1) = v[(i + 1) % n];
        let (ex, ey) = (x1 - x0, y1 - y0);
        let el = ex.hypot(ey).max(1e-9);
        let j = rng.range(-0.05, 0.05) * el;
        a.push((x0, y0));
        a.push(((x0 + x1) / 2.0 - ey / el * j, (y0 + y1) / 2.0 + ex / el * j));
    }
    let m = a.len();
    let mut d = format!("M{:.1},{:.1}", a[0].0, a[0].1);
    for i in 0..m {
        let (p0, p1) = (a[i], a[(i + 1) % m]);
        let (pm, p2) = (a[(i + m - 1) % m], a[(i + 2) % m]);
        d += &format!(
            "C{:.1},{:.1} {:.1},{:.1} {:.1},{:.1}",
            p0.0 + (p1.0 - pm.0) * tau,
            p0.1 + (p1.1 - pm.1) * tau,
            p1.0 - (p2.0 - p0.0) * tau,
            p1.1 - (p2.1 - p0.1) * tau,
            p1.0,
            p1.1
        );
    }
    d + "Z"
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
