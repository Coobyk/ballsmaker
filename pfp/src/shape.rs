//! Shape outlines as SVG path strings — pure math, no raster.

/// Filled circle as two arcs.
pub(crate) fn circle(c: f64, r: f64) -> String {
    format!(
        "M{:.1},{:.1}A{:.1},{:.1} 0 1,0 {:.1},{:.1}A{:.1},{:.1} 0 1,0 {:.1},{:.1}Z",
        c - r, c, r, r, c + r, c, r, r, c - r, c
    )
}

/// Regular n-gon as vertices around (c,c).
pub(crate) fn ngon(n: usize, c: f64, r: f64, rot: f64) -> Vec<(f64, f64)> {
    (0..n)
        .map(|i| {
            let a = rot + i as f64 * std::f64::consts::TAU / n as f64;
            (c + r * a.cos(), c + r * a.sin())
        })
        .collect()
}

/// 5-point star vertices around (c,c), outer r, inner 0.56·r.
pub(crate) fn star(c: f64, r: f64, rot: f64) -> Vec<(f64, f64)> {
    (0..10)
        .map(|i| {
            let rr = if i % 2 == 0 { r } else { r * 0.56 };
            let a = rot + i as f64 * std::f64::consts::TAU / 10.0;
            (c + rr * a.cos(), c + rr * a.sin())
        })
        .collect()
}

/// Recenter a vertex loop on its bounding-box centre, scale it to
/// radius `r`, rotate `rot` and place it at (c,c).
fn normalize(pts: &[(f64, f64)], c: f64, r: f64, rot: f64) -> Vec<(f64, f64)> {
    let (mut min, mut max) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
    for p in pts {
        min = (min.0.min(p.0), min.1.min(p.1));
        max = (max.0.max(p.0), max.1.max(p.1));
    }
    let (cx, cy) = ((min.0 + max.0) / 2.0, (min.1 + max.1) / 2.0);
    let k = r / ((max.0 - min.0) / 2.0).max((max.1 - min.1) / 2.0);
    let (cs, sn) = (rot.cos(), rot.sin());
    pts.iter()
        .map(|&(x, y)| {
            let (x, y) = ((x - cx) * k, (y - cy) * k);
            (c + x * cs - y * sn, c + x * sn + y * cs)
        })
        .collect()
}

/// Classic parametric heart, sampled and normalized.
pub(crate) fn heart(c: f64, r: f64, rot: f64) -> Vec<(f64, f64)> {
    let pts: Vec<(f64, f64)> = (0..32)
        .map(|i| {
            let t = i as f64 * std::f64::consts::TAU / 32.0;
            (
                16.0 * t.sin().powi(3),
                -(13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos()
                    - (4.0 * t).cos()),
            )
        })
        .collect();
    normalize(&pts, c, r, rot)
}

/// Puffy cloud — a bumpy vertex loop, eased rounds the bumps and
/// pinches the joins.
pub(crate) fn cloud(c: f64, r: f64, rot: f64) -> Vec<(f64, f64)> {
    let pts: Vec<(f64, f64)> = vec![
        (-0.85, 0.55), // bottom-left
        (0.85, 0.55),  // bottom-right
        (1.0, 0.2),    // right side
        (0.85, -0.15), // right bump
        (0.55, -0.3),  //
        (0.3, -0.55),  // big bump right
        (0.0, -0.7),   // big bump top
        (-0.3, -0.6),  // big bump left
        (-0.55, -0.4), // left bump
        (-0.9, -0.15), //
        (-1.0, 0.2),   // left side
    ];
    normalize(&pts, c, r, rot)
}

/// Greek cross — 8 convex tips, 4 reflex inner corners.
pub(crate) fn plus(c: f64, r: f64, rot: f64) -> Vec<(f64, f64)> {
    let a = 1.0 / 3.0;
    let pts: Vec<(f64, f64)> = vec![
        (a, -1.0),
        (a, -a),
        (1.0, -a),
        (1.0, a),
        (a, a),
        (a, 1.0),
        (-a, 1.0),
        (-a, a),
        (-1.0, a),
        (-1.0, -a),
        (-a, -a),
        (-a, -1.0),
    ];
    normalize(&pts, c, r, rot)
}

/// Crescent moon — the sliver between two circles: an outer arc
/// bulging left and an inner arc carving in from the right, meeting
/// at two tips. Fat enough to carry a face: `k` picks the inner
/// circle's centre so the carve stays shallow.
pub(crate) fn crescent(c: f64, r: f64, rot: f64) -> Vec<(f64, f64)> {
    let alpha: f64 = 0.9; // tips sit at ±alpha, opening to the right
    let k = 0.63; // inner circle centre-x; radius follows from the tips
    let s = (k - alpha.cos()).hypot(alpha.sin());
    let mut pts: Vec<(f64, f64)> = (0..=16)
        .map(|i| {
            let a = alpha + i as f64 * (std::f64::consts::TAU - 2.0 * alpha) / 16.0;
            (a.cos(), a.sin())
        })
        .collect();
    // inner arc picks up where the outer ended — top tip back to
    // bottom tip through the inner circle's left point. `a0` is
    // the tips' angle seen from its centre
    let a0 = alpha.sin().atan2(alpha.cos() - k);
    for i in 0..10 {
        let a = -a0 - i as f64 * (std::f64::consts::TAU - 2.0 * a0) / 9.0;
        pts.push((k + s * a.cos(), s * a.sin()));
    }
    normalize(&pts, c, r, rot)
}

/// Rounded-top rectangle — two straights joined by a semicircle
/// top, tilted `tilt` radians about (c,c).
pub(crate) fn arch(c: f64, w: f64, h: f64, tilt: f64) -> String {
    let r = w / 2.0;
    let y0 = w / 2.0 - h / 2.0;
    let (cs, sn) = (tilt.cos(), tilt.sin());
    let rot = |x: f64, y: f64| (c + x * cs - y * sn, c + x * sn + y * cs);
    let (bl, br) = (rot(-r, h / 2.0), rot(r, h / 2.0));
    let (tl, tr) = (rot(-r, y0), rot(r, y0));
    format!(
        "M{:.1},{:.1}L{:.1},{:.1}A{r:.1},{r:.1} 0 0 1 {:.1},{:.1}L{:.1},{:.1}Z",
        bl.0, bl.1, tl.0, tl.1, tr.0, tr.1, br.0, br.1
    )
}

/// Stadium outline — two straights joined by two true semicircle
/// arcs, tilted `tilt` radians about (c,c).
pub(crate) fn capsule(c: f64, w: f64, h: f64, tilt: f64) -> String {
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

/// Closed path through a vertex loop — straight edges, corners
/// eased by a broad cubic bend rather than a tight circular arc.
/// `tr` is a single corner reach applied everywhere: each corner
/// steps `tr` along both edges (clamped to half the edge), so all
/// corners span the same distance regardless of angle — a sharp
/// tip and an obtuse corner read equally rounded. Handles run
/// `h = t·q` back along the edges — q ≈ 0.55 is a circle arc,
/// higher eases in longer and bends later. Reflex corners (star
/// valleys) can't take an inscribed fillet, so they scoop with a
/// quadratic instead.
pub(crate) fn eased(v: &[(f64, f64)], tr: f64, q: f64) -> String {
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
            // valleys get a fixed 25%-edge scoop — reflex corners
            // can't take an inscribed fillet, and proportioning the
            // scoop to the edge keeps them consistent with the
            // convex rounding regardless of corner angle
            (la * 0.25).min(lb * 0.25)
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
