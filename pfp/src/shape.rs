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

/// Cloud — a flat baseline with four overlapping circle bumps on
/// top. The side bumps sit tangent to the baseline so the bottom
/// corners stay smooth; deep overlaps keep the joins between bumps
/// as soft creases rather than dents.
pub(crate) fn cloud(c: f64, r: f64, tilt: f64) -> String {
    let k = r; // raw outline spans ±1.0
    let (cs, sn) = (tilt.cos(), tilt.sin());
    let p = |x: f64, y: f64| {
        let (x, y) = (x * k, (y + 0.085) * k); // bbox centre is ~0.085 up
        (c + x * cs - y * sn, c + x * sn + y * cs)
    };
    // bumps: (-0.62,0.14) r .38, (-0.22,-0.14) r .55, (0.3,-0.12)
    // r .48, (0.62,0.14) r .38 — baseline y .52 tangent to the
    // two outer bumps; points below are the upper circle–circle
    // intersections where the outline switches bumps
    let (bl, br) = (p(-0.62, 0.52), p(0.62, 0.52));
    let (i1, i2, i3) = (p(0.772, -0.209), p(0.126, -0.567), p(-0.766, -0.211));
    let (r4, r3, r2, r1) = (0.38 * k, 0.48 * k, 0.55 * k, 0.38 * k);
    format!(
        "M{:.1},{:.1}L{:.1},{:.1}\
         A{r4:.1},{r4:.1} 0 0 0 {:.1},{:.1}\
         A{r3:.1},{r3:.1} 0 0 0 {:.1},{:.1}\
         A{r2:.1},{r2:.1} 0 0 0 {:.1},{:.1}\
         A{r1:.1},{r1:.1} 0 0 0 {:.1},{:.1}Z",
        bl.0, bl.1, br.0, br.1, i1.0, i1.1, i2.0, i2.1, i3.0, i3.1, bl.0, bl.1
    )
}

/// Chunky plus — flat arm tips with a circular corner radius and
/// scooped inner corners, generated per quadrant around the centre.
/// Fat arms + square tips keep it reading as a cross, not a clover.
pub(crate) fn plus(c: f64, r: f64, tilt: f64) -> String {
    let (a, rt, q) = (0.4, 0.24, 0.3); // arm half-width, tip radius, inner scoop
    let (cs, sn) = (tilt.cos(), tilt.sin());
    let p = |x: f64, y: f64| {
        let (x, y) = (x * r, y * r);
        (c + x * cs - y * sn, c + x * sn + y * cs)
    };
    let (kr, mut d) = (rt * r, String::new());
    for k in 0..4 {
        // local frame: the arm points up (-y); rotate per quadrant
        let rc = |x: f64, y: f64| match k {
            0 => p(x, y),
            1 => p(-y, x),
            2 => p(-x, -y),
            _ => p(y, -x),
        };
        let (te, c1) = (rc(a - rt, -1.0), rc(a, rt - 1.0));
        let (se, sc, qe) = (rc(a, -a - q), rc(a, -a), rc(a + q, -a));
        let (ge, c2) = (rc(1.0 - rt, -a), rc(1.0, rt - a));
        if k == 0 {
            let m = rc(rt - a, -1.0);
            d += &format!("M{:.1},{:.1}", m.0, m.1);
        }
        d += &format!(
            "L{:.1},{:.1}A{kr:.1},{kr:.1} 0 0 1 {:.1},{:.1}L{:.1},{:.1}\
             Q{:.1},{:.1} {:.1},{:.1}L{:.1},{:.1}A{kr:.1},{kr:.1} 0 0 1 {:.1},{:.1}",
            te.0, te.1, c1.0, c1.1, se.0, se.1, sc.0, sc.1, qe.0, qe.1, ge.0, ge.1, c2.0, c2.1
        );
    }
    d + "Z"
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
