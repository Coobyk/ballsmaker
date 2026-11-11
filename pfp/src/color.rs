//! Palette + OKLCH → 8-bit sRGB. Perceptually uniform lightness and
//! chroma, so every hue reads equally saturated and bright.

/// (background, ink) for a theme.
pub(crate) fn palette(dark: bool) -> (&'static str, &'static str) {
    if dark {
        ("#101014", "#f4f4ef")
    } else {
        ("#f9f9f9", "#0a0a0a")
    }
}

pub(crate) fn oklch(l: f64, c: f64, h: f64) -> (u8, u8, u8) {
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
