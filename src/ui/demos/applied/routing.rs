use super::*;

fn block(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, roof: Color) {
    c.round(Rect(x + 5, y + 9, w, h + 2), 4, 0x1d434e);
    c.round(Rect(x, y + 8, w, h), 4, shade(roof, INK, 0.5));
    for j in (x + 5..x + w - 3).step_by(11) {
        c.rect(j, y + h + 2, 5, 3, 0xffdaa3);
    }
    c.round(Rect(x, y, w, h), 4, roof);
    c.round(Rect(x + 3, y + 3, w - 6, h - 6), 3, shade(roof, INK, 0.17));
    c.rect(x + 6, y + 6, w - 12, 2, shade(roof, PAPER, 0.5));
    for j in 0..(w / 30) {
        c.round(
            Rect(x + 7 + 18 * j, y + 10, 13, 8),
            2,
            shade(roof, INK, 0.53),
        );
        c.rect(x + 9 + 18 * j, y + 11, 9, 2, ICE);
    }
}

fn tree(c: &mut Canvas, x: i32, y: i32) {
    c.oval(x + 2, y + 7, 10, 7, 0x1a4347);
    c.oval(x, y, 10, 10, 0x1a816c);
    c.oval(x - 1, y - 4, 8, 8, 0x54bb76);
    c.oval(x - 4, y - 7, 4, 3, 0x90d994);
}

fn van(c: &mut Canvas, (x, y): Point, angle: f32) {
    // Van seen from overhead. Wheels, windscreen and headlamps turn with
    // the road while the parcel symbol stays centered on the roof.
    let (sin, cos) = angle.sin_cos();
    let part = |c: &mut Canvas, u: i32, v: i32, w: i32, h: i32, col: Color| {
        let rotate = |(a, b): (i32, i32)| {
            (
                x + (a as f32 * cos - b as f32 * sin).round() as i32,
                y + (a as f32 * sin + b as f32 * cos).round() as i32,
            )
        };
        let r = 2.min(w / 3).min(h / 3);
        let points = [
            (u + r, v),
            (u + w - r, v),
            (u + w, v + r),
            (u + w, v + h - r),
            (u + w - r, v + h),
            (u + r, v + h),
            (u, v + h - r),
            (u, v + r),
        ];
        polygon(c, &points.map(rotate), col);
    };
    c.oval(
        x + 2,
        y + 5,
        14 + (9. * cos.abs()) as i32,
        14 + (9. * sin.abs()) as i32,
        0x14283d,
    );
    for j in [-15, 8] {
        part(c, j, -14, 8, 28, 0x101e32);
    }
    part(c, -22, -11, 44, 22, AMBER);
    part(c, 7, -10, 8, 20, INK);
    part(c, 9, -8, 5, 15, 0x3e789e);
    part(c, -21, -10, 26, 20, TEXT);
    part(c, -14, -6, 12, 12, 0xde8d42);
    part(c, -9, -6, 3, 12, 0xffdd93);
    for j in [-9, 5] {
        part(c, 18, j, 5, 5, PAPER);
    }
}

fn drive(c: &mut Canvas, trace: &[Point], t: f32) {
    // Measure distance along the road so the van only stops to reroute.
    let length = |pair: &[Point]| {
        let (a, b) = (pair[0], pair[1]);
        ((a.0 - b.0).abs() + (a.1 - b.1).abs()) as f32
    };
    let total = trace.windows(2).map(length).sum::<f32>();
    let distance = 127. * ease(0., 0.17, t) + (total - 127.) * ease(0.28, 0.76, t);
    let point_at = |mut d: f32| {
        for (i, segment) in trace.windows(2).enumerate() {
            let len = length(segment);
            if d <= len {
                let (a, b) = (segment[0], segment[1]);
                return (i, (lerp(a.0, b.0, d / len), lerp(a.1, b.1, d / len)));
            }
            d -= len;
        }
        (trace.len() - 2, *trace.last().unwrap())
    };
    let (i, pos) = point_at(distance);
    for segment in trace[..=i].windows(2) {
        line(c, segment[0], segment[1], 3, TEXT);
    }
    line(c, trace[i], pos, 3, TEXT);
    // Sample the road at both axles to round turns and rotate the cab.
    let radius = distance.min(total - distance).clamp(0., 18.);
    let (_, a) = point_at(distance - radius);
    let (_, b) = point_at(distance + radius);
    // Use the long-standing double precision symbol across Linux runtimes.
    let angle = f64::from(b.1 - a.1).atan2(f64::from(b.0 - a.0)) as f32;
    van(
        c,
        ((a.0 + 2 * pos.0 + b.0) / 4, (a.1 + 2 * pos.1 + b.1) / 4),
        angle,
    );
}

fn streets(c: &mut Canvas, t: f32) {
    slab(c, Rect(215, 256, 645, 303), 0x28595e);
    c.rect(531, 258, 58, 300, 0x167aa7);
    for j in 0..18 {
        let x = 540 + (j * 17) % 29;
        let y = 261 + (15 * j + lerp(0, 31, t)) % 290;
        c.round(Rect(x, y, 14, 2), 1, 0x48a3c4);
    }
    for x in [292, 442, 671, 797] {
        c.rect(x - 21, 258, 42, 300, 0x6a8595);
        c.rect(x - 17, 258, 34, 300, 0x2f445f);
        for j in (264..552).step_by(18) {
            c.rect(x, j, 2, 9, 0x8ba4b8);
        }
    }
    for y in [310, 408, 505] {
        c.rect(216, y - 21, 642, 42, 0x6a8595);
        c.rect(216, y - 17, 642, 34, 0x2f445f);
        for i in (221..853).step_by(18) {
            c.rect(i, y, 9, 2, 0x8ba4b8);
        }
        for x in [292, 442, 671, 797] {
            c.rect(x - 18, y - 21, 36, 42, 0x2f445f);
            for j in -2..=2 {
                c.rect(x - 26, y + j * 6, 5, 3, 0x9cbaca);
            }
        }
        for side in [-19, 17] {
            c.round(Rect(522, y + side, 76, 3), 1, 0xe3c197);
        }
    }
    for j in 0..2 {
        let y = 338 + j * 97;
        block(c, 225, y, 37, 32, 0xc18c7a);
        block(c, 321, y, 49, 31, if j == 0 { 0xe3966d } else { 0x8b9ad4 });
        block(c, 471, y, 47, 31, 0x80b9c3);
        block(c, 598, y, 41, 32, 0xe5af7b);
        block(c, 704, y, 43, 32, 0x8bb4d2);
        for x in [386, 406, 761, 834] {
            tree(c, x, y + 15 + (x * 3 + j * 8) % 21);
        }
    }
    for x in [245, 336, 394, 488, 617, 709, 743, 837] {
        tree(c, x, 274);
        tree(c, x - 3, 540);
    }
    for (x, y, w, h, color) in [
        (330, 298, 20, 10, 0xf09580),
        (750, 317, 20, 10, 0x9cb6dc),
        (282, 352, 10, 20, 0x77cdb8),
        (800, 459, 10, 20, 0xffda7a),
        (590, 492, 20, 10, 0x82b9ee),
        (320, 511, 20, 10, 0xe79974),
    ] {
        c.round(Rect(x, y, w, h), 4, color);
        c.round(Rect(x + 3, y + 2, w - 6, h - 4), 3, 0x305070);
    }
}

pub(super) fn dispatch(c: &mut Canvas, arch: usize, t: f32) {
    streets(c, t);
    let blocked = t >= 0.17;
    let north = arch == 1;
    let y = if north { 310 } else { 505 };
    let trace = [
        (285, 408),
        (442, 408),
        (442, y),
        (671, y),
        (671, 408),
        (799, 408),
    ];
    // Two plausible detours around a closed crossing. Neither crosses the
    // river anywhere except at an existing bridge.
    for road in [310, 505] {
        let color = if road == y && t > 0.28 {
            JADE
        } else {
            0x648cab
        };
        let route = [(442, 408), (442, road), (671, road), (671, 408)];
        for pair in route.windows(2) {
            line(c, pair[0], pair[1], 5, color);
        }
    }
    for x in (452..660).step_by(18) {
        c.rect(x, 405, 12, 6, if blocked { PEACH } else { JADE });
    }
    line(c, trace[0], trace[1], 6, JADE);
    line(c, trace[4], trace[5], 6, JADE);
    if blocked {
        for x in [546, 568] {
            c.rect(x, 402, 5, 22, DEEP);
        }
        c.round(Rect(537, 397, 45, 17), 3, TEXT);
        for x in [540, 553, 566] {
            c.stroke(x, 411, x + 7, 400, 6, 0xd6433e);
        }
        c.round(Rect(508, 351, 104, 32), 9, 0xa52e31);
        c.center(560, 356, 2, "Closed", TEXT);
    }
    // A drop pin at the destination, with a parcel truck following the path.
    c.oval(799, 407, 12, 4, DEEP);
    polygon(c, &[(782, 376), (816, 376), (799, 404)], MAUVE);
    c.oval(799, 370, 19, 19, MAUVE);
    c.oval(799, 370, 10, 10, INK);
    if t > 0.75 {
        check(c, 799, 370, JADE);
    } else {
        c.oval(799, 370, 4, 4, TEXT);
    }
    drive(c, &trace, t);

    c.text(891, 263, 5, "Cross the river", TEXT);
    c.text(
        892,
        299,
        2,
        [
            "Check route times",
            "Use the first open bridge",
            "Compare complete trips",
        ][arch.min(2)],
        SOFT,
    );
    let detour = if north { 1 } else { 2 };
    for (j, (title, minutes)) in [("Central", 7), ("North", 14), ("South", 11)]
        .into_iter()
        .enumerate()
    {
        let row = 337 + 55 * j as i32;
        let closed = blocked && j == 0;
        let chosen = if !blocked {
            j == 0
        } else {
            t >= 0.28 && j == detour
        };
        let tint = if closed {
            PEACH
        } else if chosen {
            JADE
        } else {
            SOFT
        };
        c.round(
            Rect(888, row, 331, 46),
            10,
            if chosen { 0x154d51 } else { PANEL_BLUE },
        );
        c.oval(912, row + 23, 11, 11, tint);
        if closed {
            for k in [-5, 5] {
                c.stroke(907, row + 23 - k, 917, row + 23 + k, 3, INK);
            }
        } else if chosen {
            check(c, 912, row + 23, INK);
        } else {
            c.oval(912, row + 23, 8, 8, PANEL_BLUE);
        }
        c.text(935, row + 11, 3, title, TEXT);
        let price = if closed {
            "Closed".to_owned()
        } else {
            format!("{minutes} min")
        };
        c.right(1201, row + 11, 3, &price, tint);
    }
    let status = if t < 0.17 {
        "En route"
    } else if t < 0.28 {
        "Road closed"
    } else if t < 0.75 {
        "Taking a detour"
    } else {
        "Parcel delivered"
    };
    c.fit(
        891,
        518,
        329,
        5,
        status,
        if (0.17..0.28).contains(&t) {
            PEACH
        } else {
            JADE
        },
    );
}
