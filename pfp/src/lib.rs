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

    // seeded extent ~52–70% of the canvas, a small tilt so even
    // symmetric shapes feel less rigid, and a corner radius that
    // decides how melted the silhouette is
    let r = s * rng.range(0.52, 0.7) / 2.0;
    let tilt = rng.range(-0.15, 0.15);
    let up = -std::f64::consts::FRAC_PI_2 + tilt;
    let rho = r * rng.range(0.22, 0.55);

    // each shape emitted straight as path math — arcs for circle /
    // capsule, circular-fillet corners for the polygon family
    let path = match rng.u(8) {
        0 => format!(
            "M{:.1},{:.1}A{r:.1},{r:.1} 0 1,0 {:.1},{:.1}A{r:.1},{r:.1} 0 1,0 {:.1},{:.1}Z",
            c - r, c, c + r, c, c - r, c
        ),
        1 => rounded(&ngon(4, c, r * 1.35, std::f64::consts::FRAC_PI_4 + tilt), rho), // square
        2 => rounded(&ngon(3, c, r * 1.16, up), rho),         // triangle
        3 => rounded(&ngon(5, c, r * 1.05, up), rho),         // pentagon
        4 => rounded(&ngon(6, c, r, tilt), rho),              // hexagon
        5 => rounded(&star(c, r * 1.1, up), rho * 0.8),       // star
        6 => capsule_path(c, r * 1.25, r * 2.0, tilt),        // capsule
        _ => rounded(&ngon(4, c, r * 1.41, tilt), rho),       // diamond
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

/// Closed path through a vertex loop with rounded corners. Convex
/// vertices get near-circular fillets: tangent points at distance
/// t = ρ/tan(α/2) along each edge, then a cubic approximating the
/// inscribed arc (handle k = 4/3·ρ·tan(β/4), β = π−α). Reflex
/// vertices (star valleys) get a quadratic scoop through the
/// vertex. Convexity is decided against the loop's winding so it
/// works for any vertex order.
fn rounded(v: &[(f64, f64)], rho: f64) -> String {
    let n = v.len();
    let area2: f64 = (0..n)
        .map(|i| v[i].0 * v[(i + 1) % n].1 - v[(i + 1) % n].0 * v[i].1)
        .sum();
    let mut d = String::new();
    for i in 0..n {
        let (px, py) = v[i];
        let (ax, ay) = v[(i + n - 1) % n];
        let (bx, by) = v[(i + 1) % n];
        let (la, lb) = ((ax - px).hypot(ay - py), (bx - px).hypot(by - py));
        let (ux, uy) = ((ax - px) / la, (ay - py) / la);
        let (wx, wy) = ((bx - px) / lb, (by - py) / lb);
        let alpha = (ux * wx + uy * wy).clamp(-1.0, 1.0).acos();
        let t = (rho / (alpha / 2.0).tan().max(0.05))
            .min(la * 0.5)
            .min(lb * 0.5);
        let (t1x, t1y) = (px + ux * t, py + uy * t);
        let (t2x, t2y) = (px + wx * t, py + wy * t);
        d += &if i == 0 {
            format!("M{t1x:.1},{t1y:.1}")
        } else {
            format!("L{t1x:.1},{t1y:.1}")
        };
        if (ux * wy - uy * wx) * area2 < 0.0 {
            let re = t * (alpha / 2.0).tan();
            let k = 4.0 / 3.0 * re * ((std::f64::consts::PI - alpha) / 4.0).tan();
            d += &format!(
                "C{:.1},{:.1} {:.1},{:.1} {:.1},{:.1}",
                t1x - ux * k,
                t1y - uy * k,
                t2x - wx * k,
                t2y - wy * k,
                t2x,
                t2y
            );
        } else {
            d += &format!("Q{px:.1},{py:.1} {t2x:.1},{t2y:.1}");
        }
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
