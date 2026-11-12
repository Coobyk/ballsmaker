//! BallsMaker — seeded geometric avatars as SVG. One regular shape
//! (circle, square, triangle, pentagon, hexagon, star, capsule,
//! diamond) in ink or a seeded colour, on a light or dark field, two
//! stadium eye cut-outs. Deterministic per seed, same seed same face.

mod color;
mod rng;
mod shape;

use rng::Rng;

/// What paints the shape. `Ink` is monochrome, `Auto` draws a hue
/// from the seed, `Hue` pins one in degrees.
#[derive(Clone, Copy)]
pub enum Fill {
    Auto,
    Ink,
    Hue(f64),
}

// Look constants — the whole silhouette + palette tuning lives here.
const EXTENT: f64 = 0.31;
const CORNER_REACH: f64 = 0.27; // corner span along each edge, ×r
const CORNER_BEND: f64 = 0.65; // cubic handle length, ×reach
const CHROMA: f64 = 0.22;
const LIGHT_L: f64 = 0.62;
const DARK_L: f64 = 0.72;

// Eye layout, fractions of the canvas — also emitted as data-eye-*
// attributes so the site's DOM eyes read them from the SVG itself.
const EYE_GAP: f64 = 0.11;
const EYE_W: f64 = 0.065;
const EYE_H: f64 = 0.16;
const EYE_Y: f64 = 0.50;
const N_SHAPES: u64 = 13; // one arm per match branch below

/// Render a BallsMaker avatar at `size`×`size`, return SVG bytes.
/// Seeded colour, eyes drawn, light field.
pub fn render(seed: u64, size: u32) -> Vec<u8> {
    render_opts(seed, size, Fill::Auto, true, false)
}

/// [`render`] with knobs: `fill` chooses the shape paint, `eyes`
/// draws the eye pair (false → body only, for live compositing of
/// cursor-tracking eyes), `dark` inverts the palette — light shape
/// on near-black.
pub fn render_opts(seed: u64, size: u32, fill: Fill, eyes: bool, dark: bool) -> Vec<u8> {
    let size = size.clamp(8, 4096);
    let s = size as f64;
    let c = s * 0.5;
    let (bgc, inkc) = color::palette(dark);

    let mut rng = Rng::new(seed);
    let r = s * EXTENT;
    let tilt = rng.range(-0.15, 0.15);
    let up = -std::f64::consts::FRAC_PI_2 + tilt;
    let t = r * CORNER_REACH;

    let (path, eye_dx) = match rng.u(N_SHAPES) {
        0 => (shape::circle(c, r * 1.1), 0.0),
        // square gets the largest radius — at four corners, that's
        // what reads as "the same size" next to the others
        1 => (
            shape::eased(
                &shape::ngon(4, c, r * 1.45, std::f64::consts::FRAC_PI_4 + tilt),
                t,
                CORNER_BEND,
            ),
            0.0,
        ),
        2 => (shape::eased(&shape::ngon(3, c, r * 1.3, up), t, CORNER_BEND), 0.0), // triangle
        3 => (shape::eased(&shape::ngon(5, c, r * 1.18, up), t, CORNER_BEND), 0.0), // pentagon
        4 => (shape::eased(&shape::ngon(6, c, r * 1.12, tilt), t, CORNER_BEND), 0.0), // hexagon
        5 => (shape::eased(&shape::star(c, r * 1.22, up), t, CORNER_BEND), 0.0), // star
        6 => (shape::capsule(c, r * 1.4, r * 2.2, tilt), 0.0),
        7 => (shape::eased(&shape::ngon(4, c, r * 1.41, tilt), t, CORNER_BEND), 0.0), // diamond
        8 => (shape::eased(&shape::heart(c, r * 1.15, tilt), t, CORNER_BEND), 0.0),
        9 => (shape::eased(&shape::cloud(c, r * 1.3, tilt), t, CORNER_BEND), 0.0),
        10 => (shape::eased(&shape::plus(c, r * 1.15, tilt), t, CORNER_BEND), 0.0),
        // the moon's mass sits left of centre — slide the eyes onto it
        11 => (
            shape::eased(&shape::crescent(c, r * 1.1, tilt), t, CORNER_BEND),
            -r * 0.42,
        ),
        _ => (shape::arch(c, r * 1.3, r * 1.75, tilt), 0.0),
    };
    let eye_x = c + eye_dx;

    // colour drawn after the shape pick, so shape never depends on
    // fill — and the seeded hue is drawn unconditionally so every
    // fill mode consumes the same rng stream
    let seeded_hue = rng.range(0.0, 360.0);
    let body = match fill {
        Fill::Ink => inkc.to_owned(),
        f => {
            let h = match f {
                Fill::Hue(h) => h,
                _ => seeded_hue,
            };
            let (r, g, b) = color::oklch(if dark { DARK_L } else { LIGHT_L }, CHROMA, h);
            format!("#{r:02x}{g:02x}{b:02x}")
        }
    };

    let mut svg = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 {size} {size}' \
         data-eye-l='{:.2}%' data-eye-r='{:.2}%' data-eye-y='{:.2}%' \
         data-eye-w='{:.2}%' data-eye-h='{:.2}%' data-bg='{bgc}'>\
         <rect width='{size}' height='{size}' fill='{bgc}'/>\
         <path d='{path}' fill='{body}'/>",
        (eye_x / s - EYE_GAP / 2.0) * 100.0,
        (eye_x / s + EYE_GAP / 2.0) * 100.0,
        EYE_Y * 100.0,
        EYE_W * 100.0,
        EYE_H * 100.0,
    );
    if eyes {
        let (ew, eh, ey) = (s * EYE_W, s * EYE_H, s * EYE_Y);
        for ex in [eye_x - s * EYE_GAP / 2.0, eye_x + s * EYE_GAP / 2.0] {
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
    svg.into_bytes()
}

/// Stable seed for a name — same name, same face. FNV-1a over the
/// raw bytes; callers normalize (trim, case) before hashing.
pub fn name_seed(name: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in name {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn svg(seed: u64, fill: Fill, eyes: bool, dark: bool) -> String {
        String::from_utf8(render_opts(seed, 256, fill, eyes, dark)).unwrap()
    }

    fn path_d(s: &str) -> &str {
        let start = s.find("d='").unwrap() + 3;
        &s[start..start + s[start..].find('\'').unwrap()]
    }

    #[test]
    fn deterministic_per_seed() {
        assert_eq!(render(7, 128), render(7, 128));
        assert_ne!(render(7, 128), render(8, 128));
    }

    // Regression: low-bit sampling once made arms {2,3,4,5}
    // unreachable — triangles, pentagons, hexagons and stars
    // silently disappeared.
    #[test]
    fn every_shape_is_reachable() {
        let mut seen = HashSet::new();
        for seed in 0..500u64 {
            let s = svg(seed, Fill::Ink, false, false);
            let d = path_d(&s);
            let (a, q, c) = (
                d.matches('A').count(),
                d.matches('Q').count(),
                d.matches('C').count(),
            );
            seen.insert(if a > 0 {
                if !d.contains('L') {
                    "circle"
                } else if a == 1 {
                    "arch"
                } else {
                    "capsule"
                }
            } else if q > 0 {
                match (c, q) {
                    (5, 5) => "star",
                    (8, 4) => "plus",
                    (17, 10) => "crescent",
                    (15.., _) => "heart",
                    _ => "cloud",
                }
            } else if c == 4 {
                // square stands axis-aligned, diamond on a point:
                // the first point of a diamond's path sits far out
                // on x, close to centre on y
                let num = |s: &str| -> f64 {
                    s.chars()
                        .take_while(|ch| ch.is_ascii_digit() || *ch == '-' || *ch == '.')
                        .collect::<String>()
                        .parse()
                        .unwrap()
                };
                let (mx, my) = (num(&d[1..]), num(&d[d.find(',').unwrap() + 1..]));
                if (mx - 128.0).abs() > (my - 128.0).abs() * 2.0 {
                    "diamond"
                } else {
                    "square"
                }
            } else {
                match c {
                    3 => "triangle",
                    5 => "pentagon",
                    6 => "hexagon",
                    _ => "?",
                }
            });
        }
        assert_eq!(seen.len(), 13, "{seen:?}");
    }

    // Same regression, one level down: the shape draw must cover
    // all arms from every stream position it might be drawn at.
    #[test]
    fn shape_arm_is_fair() {
        for draws in 0..4 {
            let mut seen = HashSet::new();
            for seed in 0..1000u64 {
                let mut r = Rng::new(seed);
                for _ in 0..draws {
                    r.f();
                }
                seen.insert(r.u(N_SHAPES));
            }
            assert_eq!(seen.len(), N_SHAPES as usize, "biased at draw {draws}");
        }
    }

    #[test]
    fn dark_and_light_swap_palette() {
        assert!(svg(1, Fill::Ink, false, false).contains("data-bg='#f9f9f9'"));
        assert!(svg(1, Fill::Ink, false, true).contains("data-bg='#101014'"));
    }

    #[test]
    fn eyes_toggle() {
        assert_eq!(svg(1, Fill::Ink, true, false).matches("<rect").count(), 3);
        assert_eq!(svg(1, Fill::Ink, false, false).matches("<rect").count(), 1);
    }

    #[test]
    fn fill_modes() {
        let body_fill = |s: &str| {
            s.split("fill='").nth(2).unwrap().split('\'').next().unwrap().to_owned()
        };
        assert_eq!(body_fill(&svg(1, Fill::Ink, false, false)), "#0a0a0a");
        assert_eq!(
            body_fill(&svg(1, Fill::Hue(200.0), false, false)),
            body_fill(&svg(1, Fill::Hue(200.0), false, false))
        );
        // the seeded colour varies per seed
        let colours: HashSet<String> = (0..50)
            .map(|s| body_fill(&svg(s, Fill::Auto, false, false)))
            .collect();
        assert!(colours.len() > 1);
    }

    // The site reads eye geometry + bg from these attributes —
    // they're the contract, not decoration.
    #[test]
    fn publishes_eye_geometry() {
        let s = svg(1, Fill::Ink, false, false);
        for attr in ["data-eye-l", "data-eye-r", "data-eye-y", "data-eye-w", "data-eye-h", "data-bg"] {
            assert!(s.contains(attr), "missing {attr}");
        }
        assert!(s.contains("data-eye-l='44.50%'"), "eye layout drifted");
    }

    #[test]
    fn seeds_are_distinct() {
        assert_ne!(render(0, 128), render(1, 128));
    }

    #[test]
    fn clamps_size() {
        assert!(String::from_utf8(render(1, 0))
            .unwrap()
            .contains("viewBox='0 0 8 8'"));
    }

    // Golden vector — the bots' faces depend on this hash never
    // changing.
    #[test]
    fn name_seed_stable() {
        assert_eq!(name_seed(b"Verity"), 0xc279c5833470fb72);
        assert_ne!(name_seed(b"Verity"), name_seed(b"verity"));
    }
}
