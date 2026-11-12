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

/// Smooth heart — four cubics: notch → left lobe → bottom point →
/// right lobe → notch. Mirrored control points keep it symmetric
/// under tilt. `r` is the desired half-extent.
pub(crate) fn heart(c: f64, r: f64, tilt: f64) -> String {
    let k = r / 1.05; // raw curve spans about ±1.05
    let (cs, sn) = (tilt.cos(), tilt.sin());
    let p = |x: f64, y: f64| {
        let (x, y) = (x * k, (y + 0.02) * k);
        (c + x * cs - y * sn, c + x * sn + y * cs)
    };
    let (sx, sy) = p(0.0, -0.45);
    let mut d = format!("M{sx:.1},{sy:.1}");
    for ch in [
        (-0.55, -1.02), (-1.08, -0.78), (-1.0, -0.15),
        (-0.95, 0.5), (-0.55, 0.82), (0.0, 1.0),
        (0.55, 0.82), (0.95, 0.5), (1.0, -0.15),
        (1.08, -0.78), (0.55, -1.02), (0.0, -0.45),
    ]
    .chunks(3)
    {
        let (a, b, e) = (p(ch[0].0, ch[0].1), p(ch[1].0, ch[1].1), p(ch[2].0, ch[2].1));
        d += &format!("C{:.1},{:.1} {:.1},{:.1} {:.1},{:.1}", a.0, a.1, b.0, b.1, e.0, e.1);
    }
    d + "Z"
}

/// Cloud — a flat baseline with three overlapping circle bumps on
/// top. The side bumps sit tangent to the baseline so the bottom
/// corners stay smooth; where bumps intersect, the arc switch forms
/// the crease between them.
pub(crate) fn cloud(c: f64, r: f64, tilt: f64) -> String {
    let k = r / 0.97; // raw outline spans about ±0.97
    let (cs, sn) = (tilt.cos(), tilt.sin());
    let p = |x: f64, y: f64| {
        let (x, y) = (x * k, (y + 0.12) * k); // bbox centre is ~0.12 up
        (c + x * cs - y * sn, c + x * sn + y * cs)
    };
    // bump circles: left (-0.52,0.08) r .44, middle (0,-0.18) r .58,
    // right (0.55,0.10) r .42 — baseline y .52 tangent to the sides
    let (bl, br) = (p(-0.52, 0.52), p(0.55, 0.52));
    let (ir, il) = (p(0.563, -0.32), p(-0.552, -0.359));
    let (rr, mr, lr) = (0.42 * k, 0.58 * k, 0.44 * k);
    format!(
        "M{:.1},{:.1}L{:.1},{:.1}\
         A{rr:.1},{rr:.1} 0 0 0 {:.1},{:.1}\
         A{mr:.1},{mr:.1} 0 0 0 {:.1},{:.1}\
         A{lr:.1},{lr:.1} 0 0 0 {:.1},{:.1}Z",
        bl.0, bl.1, br.0, br.1, ir.0, ir.1, il.0, il.1, bl.0, bl.1
    )
}

/// Chunky plus — semicircle arm caps and scooped inner corners,
/// generated per quadrant around the centre.
pub(crate) fn plus(c: f64, r: f64, tilt: f64) -> String {
    let (a, q) = (0.33, 0.26); // arm half-width, inner-corner scoop
    let (cs, sn) = (tilt.cos(), tilt.sin());
    let p = |x: f64, y: f64| {
        let (x, y) = (x * r, y * r);
        (c + x * cs - y * sn, c + x * sn + y * cs)
    };
    let (ar, mut d) = (a * r, String::new());
    for k in 0..4 {
        // local frame: the arm points up (-y); rotate per quadrant
        let rc = |x: f64, y: f64| match k {
            0 => p(x, y),
            1 => p(-y, x),
            2 => p(-x, -y),
            _ => p(y, -x),
        };
        let (cs_, ce) = (rc(-a, a - 1.0), rc(a, a - 1.0));
        let (ee, sc, se) = (rc(a, q - a), rc(a, -a), rc(a + q, -a));
        let ge = rc(1.0 - a, -a);
        if k == 0 {
            d += &format!("M{:.1},{:.1}", cs_.0, cs_.1);
        }
        d += &format!(
            "A{ar:.1},{ar:.1} 0 0 1 {:.1},{:.1}L{:.1},{:.1}\
             Q{:.1},{:.1} {:.1},{:.1}L{:.1},{:.1}",
            ce.0, ce.1, ee.0, ee.1, sc.0, sc.1, se.0, se.1, ge.0, ge.1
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
