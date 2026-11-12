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

/// Tangent points where a fillet circle of radius `f` touches two
/// bump circles — the fillet sits on the far side of the pair from
/// `inward` (a point inside the shape), tangent externally to both,
/// so the outline dips smoothly between bumps instead of creasing.
fn valley(
    c1: (f64, f64),
    r1: f64,
    c2: (f64, f64),
    r2: f64,
    f: f64,
    inward: (f64, f64),
) -> ((f64, f64), (f64, f64)) {
    let (dx, dy) = (c2.0 - c1.0, c2.1 - c1.1);
    let d = dx.hypot(dy);
    let a = ((r1 + f).powi(2) - (r2 + f).powi(2) + d * d) / (2.0 * d);
    let h = ((r1 + f).powi(2) - a * a).sqrt();
    let (ux, uy) = (dx / d, dy / d);
    let (px, py) = (c1.0 + a * ux, c1.1 + a * uy);
    // fillet centre is one of two intersections of circles (c1,r1+f)
    // and (c2,r2+f) — take the one farther from the shape interior
    let (v1, v2) = ((px - h * uy, py + h * ux), (px + h * uy, py - h * ux));
    let d1 = (v1.0 - inward.0).hypot(v1.1 - inward.1);
    let d2 = (v2.0 - inward.0).hypot(v2.1 - inward.1);
    let v = if d1 > d2 { v1 } else { v2 };
    let t = |cc: (f64, f64), rr: f64| {
        (cc.0 + (v.0 - cc.0) * rr / (rr + f), cc.1 + (v.1 - cc.1) * rr / (rr + f))
    };
    (t(c1, r1), t(c2, r2))
}

/// Cloud — a flat baseline with four bumps on top, joined by
/// concave fillet arcs so every transition stays smooth. The two
/// outer bumps sit tangent to the baseline.
pub(crate) fn cloud(c: f64, r: f64, tilt: f64) -> String {
    let bumps = [
        ((-0.68, 0.17), 0.35),
        ((-0.38, -0.17), 0.46),
        ((0.16, -0.22), 0.58),
        ((0.58, 0.04), 0.48),
    ];
    let (f, base) = (0.07, 0.52); // valley radius, baseline y
    let k = r / 1.06; // raw outline spans about ±1.06
    let (cs, sn) = (tilt.cos(), tilt.sin());
    let p = |x: f64, y: f64| {
        let (x, y) = (x * k, (y + 0.14) * k); // bbox centre is ~0.14 up
        (c + x * cs - y * sn, c + x * sn + y * cs)
    };
    // (t on left bump, t on right bump) per gap between neighbours
    let joins: Vec<_> = bumps
        .windows(2)
        .map(|w| valley(w[0].0, w[0].1, w[1].0, w[1].1, f, (0.0, base)))
        .collect();
    let (bl, br) = (p(bumps[0].0 .0, base), p(bumps[3].0 .0, base));
    let (fk, mut d) = (f * k, format!("M{:.1},{:.1}L{:.1},{:.1}", bl.0, bl.1, br.0, br.1));
    // over the top, right to left: bump arc, then fillet into the
    // next valley
    for i in (0..4).rev() {
        let brk = bumps[i].1 * k;
        let to = if i == 0 {
            bl
        } else {
            p(joins[i - 1].1 .0, joins[i - 1].1 .1)
        };
        d += &format!("A{brk:.1},{brk:.1} 0 0 0 {:.1},{:.1}", to.0, to.1);
        if i > 0 {
            let t = p(joins[i - 1].0 .0, joins[i - 1].0 .1);
            d += &format!("A{fk:.1},{fk:.1} 0 0 1 {:.1},{:.1}", t.0, t.1);
        }
    }
    d + "Z"
}

/// Daisy — six circle petals on a wide ring, joined by the same
/// concave fillets the cloud uses. Petals nearly tangent so the
/// valleys between them are deep and each petal stays distinct —
/// reads as a flower, not a scalloped circle.
pub(crate) fn flower(c: f64, r: f64, tilt: f64) -> String {
    const N: usize = 6;
    let (rho, pr, f) = (0.68, 0.5, 0.13); // ring radius, petal r, valley r
    let petals: Vec<(f64, f64)> = (0..N)
        .map(|i| {
            let a = tilt - std::f64::consts::FRAC_PI_2 + i as f64 * std::f64::consts::TAU / N as f64;
            (rho * a.cos(), rho * a.sin())
        })
        .collect();
    let joins: Vec<_> = (0..N)
        .map(|i| valley(petals[i], pr, petals[(i + 1) % N], pr, f, (0.0, 0.0)))
        .collect();
    let k = r / (rho + pr); // raw extent is the ring plus a petal
    let p = |x: f64, y: f64| (c + x * k, c + y * k);
    let (prk, fk) = (pr * k, f * k);
    let m = p(joins[N - 1].1 .0, joins[N - 1].1 .1);
    let mut d = format!("M{:.1},{:.1}", m.0, m.1);
    for j in joins.iter().take(N) {
        let (t, e) = (p(j.1 .0, j.1 .1), p(j.0 .0, j.0 .1));
        d += &format!(
            "A{prk:.1},{prk:.1} 0 0 1 {:.1},{:.1}\
             A{fk:.1},{fk:.1} 0 0 0 {:.1},{:.1}",
            e.0, e.1, t.0, t.1
        );
    }
    d + "Z"
}

/// Water drop — the classic emoji construction softened: the tip is
/// a small circle tangent to both side curves, and each side is a
/// cubic that leaves the tip along the tangent-line direction but
/// lands on the body circle past the geometric tangent point, so
/// the silhouette flows tip → side → body with no visible shoulder.
pub(crate) fn drop(c: f64, r: f64, tilt: f64) -> String {
    let (py, cy, rb, rt): (f64, f64, f64, f64) = (-0.8, 0.28, 0.62, 0.22);
    let (delta, uh, vh) = (30.0f64.to_radians(), 0.32, 0.45);
    let d = cy - py;
    let (sa, ca) = ((d * d - rb * rb).sqrt() / d, rb / d);
    let (tx, ty) = (rb * sa, cy - rb * ca); // natural tangent point
    // tip circle centre sits on the axis where its distance to each
    // tangent line equals rt — distance is ca·(y0 - py)
    let y0 = py + rt / ca;
    // tip-circle contact on the right tangent line
    let ll = (d * d - rb * rb).sqrt();
    let (ux, uy) = (tx / ll, (ty - py) / ll);
    let s = (y0 - py) * uy;
    let (cx_, cy_) = (ux * s, py + uy * s);
    // body attach: the tangent angle plus delta (past the tangent
    // point), so the cubic eases into the circle instead of landing
    let b = tx.atan2(cy - ty) + delta;
    let (bx, by) = (rb * b.sin(), cy - rb * b.cos());
    let t3 = (b.cos(), b.sin());
    // normalize on the real bbox: tip circle top to body bottom
    let (top, bot) = (y0 - rt, cy + rb);
    let ext = ((bot - top) / 2.0).max(rb);
    let off = (top + bot) / 2.0;
    let k = r / ext;
    let (cs, sn) = (tilt.cos(), tilt.sin());
    let p = |x: f64, y: f64| {
        let (x, y) = (x * k, (y - off) * k);
        (c + x * cs - y * sn, c + x * sn + y * cs)
    };
    let (clx, cly) = p(-cx_, cy_);
    let (crx, cry) = p(cx_, cy_);
    let c1 = p(cx_ + uh * ux, cy_ + uh * uy);
    let c2 = p(bx - vh * t3.0, by - vh * t3.1);
    let (brx, bry) = p(bx, by);
    let (blx, bly) = p(-bx, by);
    let c3 = p(-bx + vh * t3.0, by - vh * t3.1);
    let c4 = p(-cx_ - uh * ux, cy_ + uh * uy);
    let (rtk, rbk) = (rt * k, rb * k);
    let body_large = if b.to_degrees() < 90.0 { 1 } else { 0 };
    format!(
        "M{clx:.1},{cly:.1}A{rtk:.1},{rtk:.1} 0 0 1 {crx:.1},{cry:.1}\
         C{:.1},{:.1} {:.1},{:.1} {:.1},{:.1}\
         A{rbk:.1},{rbk:.1} 0 {body_large} 1 {blx:.1},{bly:.1}\
         C{:.1},{:.1} {:.1},{:.1} {clx:.1},{cly:.1}Z",
        c1.0, c1.1, c2.0, c2.1, brx, bry,
        c3.0, c3.1, c4.0, c4.1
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
