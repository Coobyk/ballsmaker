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
        // high bits only — xorshift's low bits have tiny periods
        // (draw 5 mod 8 only yields {0,1,6,7})
        (self.next() >> 33) % n
    }
}

/// OKLCH → 8-bit sRGB — perceptually uniform lightness and
/// chroma, so every hue reads equally saturated and bright.
fn oklch(l: f64, c: f64, h: f64) -> (u8, u8, u8) {
    let (a, b) = (c * h.to_radians().cos(), c * h.to_radians().sin());
    let (lp, mp, sp) = (
        l + 0.3963377774 * a + 0.2158037573 * b,
        l - 0.1055613458 * a - 0.0638541729 * b,
        l - 0.0894841775 * a - 1.2914855480 * b,
    );
    let (ll, mm, ss) = (lp.powi(3), mp.powi(3), sp.powi(3));
    let lin = (
        4.0767416621 * ll - 3.3077115913 * mm + 0.2309699292 * ss,
        -1.2684380046 * ll + 2.6097574011 * mm - 0.3413193965 * ss,
        -0.0041960863 * ll - 0.7034186147 * mm + 1.7076147010 * ss,
    );
    let gam = |x: f64| -> u8 {
        let x = if x <= 0.0031308 {
            12.92 * x
        } else {
            1.055 * x.powf(1.0 / 2.4) - 0.055
        };
        (x.clamp(0.0, 1.0) * 255.0).round() as u8
    };
    (gam(lin.0), gam(lin.1), gam(lin.2))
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

/// 5-point star vertices around (c,c), outer r, inner 0.56·r.
fn star(c: f64, r: f64, rot: f64) -> Vec<(f64, f64)> {
    (0..10)
        .map(|i| {
            let rr = if i % 2 == 0 { r } else { r * 0.56 };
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
    render_opts(seed, size, -1.0, true, false)
}

/// [`render`] with knobs: `hue >= 0` paints the shape that colour,
/// `-1` picks a seeded colour per avatar, `-2` forces monochrome
/// ink. `eyes` = draw the eye pair (false → body only, for live
/// compositing of cursor-tracking eyes). `dark` inverts the
/// palette — light shape on near-black.
pub fn render_opts(
    seed: u64,
    size: u32,
    hue: f64,
    eyes: bool,
    dark: bool,
) -> Result<Vec<u8>> {
    if size == 0 {
        return Err(PfpError::Other("pfp: size 0".into()));
    }
    let mut rng = Rng(seed.max(1));
    let s = size as f64;
    let c = s * 0.5;
    let (bgc, inkc) = if dark { ("#101014", "#f4f4ef") } else { ("#f9f9f9", BODY) };

    // fixed extent ~62% of the canvas, and a small tilt so even
    // symmetric shapes feel less rigid
    let r = s * 0.31;
    let tilt = rng.range(-0.15, 0.15);
    let up = -std::f64::consts::FRAC_PI_2 + tilt;
    let t = r * 0.27; // one corner reach, same for every avatar
    let q = 0.65;

    // each shape emitted straight as path math — arcs for circle /
    // capsule, straight edges + eased corner curves for the
    // polygon family
    let path = match rng.u(8) {
        0 => format!(
            "M{:.1},{:.1}A{rc:.1},{rc:.1} 0 1,0 {:.1},{:.1}A{rc:.1},{rc:.1} 0 1,0 {:.1},{:.1}Z",
            c - r * 1.1,
            c,
            c + r * 1.1,
            c,
            c - r * 1.1,
            c,
            rc = r * 1.1
        ),
        1 => eased(&ngon(4, c, r * 1.45, std::f64::consts::FRAC_PI_4 + tilt), t, q), // square
        2 => eased(&ngon(3, c, r * 1.3, up), t, q),         // triangle
        3 => eased(&ngon(5, c, r * 1.18, up), t, q),        // pentagon
        4 => eased(&ngon(6, c, r * 1.12, tilt), t, q),      // hexagon
        5 => eased(&star(c, r * 1.22, up), t, q),           // star
        6 => capsule_path(c, r * 1.4, r * 2.2, tilt),         // capsule
        _ => eased(&ngon(4, c, r * 1.41, tilt), t, q),      // diamond
    };

    // colour drawn after the shape pick so the shape never
    // depends on the colour mode
    let body = if hue > -1.5 {
        let h = if hue >= 0.0 { hue } else { rng.range(0.0, 360.0) };
        let (r, g, b) = oklch(if dark { 0.72 } else { 0.62 }, 0.22, h);
        format!("#{r:02x}{g:02x}{b:02x}")
    } else {
        inkc.into()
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

/// Closed path through a vertex loop — straight edges, corners
/// eased by a broad cubic bend rather than a tight circular arc.
/// `tr` is a single corner reach applied everywhere: each corner
/// steps `tr` along both edges (clamped to half the edge), so all
/// corners span the same distance regardless of angle — a sharp
/// tip and an obtuse corner read equally rounded. Handles run
/// `h = t·q` back along the edges — q ≈ 0.55 is a circle arc,
/// higher eases in longer and bends later. Reflex corners (star
/// valleys) scoop with a quadratic.
fn eased(v: &[(f64, f64)], tr: f64, q: f64) -> String {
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
        let reflex = (ux * wy - uy * wx) * area2 > 0.0;
        let t = if reflex {
            // valley: a scoop comparable to the convex rounding
            (la * 0.4).min(lb * 0.4)
        } else {
            tr.min(la * 0.5).min(lb * 0.5)
        };
        let (t1x, t1y) = (px + ux * t, py + uy * t);
        let (t2x, t2y) = (px + wx * t, py + wy * t);
        d += &if i == 0 {
            format!("M{t1x:.1},{t1y:.1}")
        } else {
            format!("L{t1x:.1},{t1y:.1}")
        };
        if !reflex {
            let h = t * q;
            d += &format!(
                "C{:.1},{:.1} {:.1},{:.1} {:.1},{:.1}",
                t1x - ux * h,
                t1y - uy * h,
                t2x - wx * h,
                t2y - wy * h,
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
