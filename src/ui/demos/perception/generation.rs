use super::*;

fn lake(c: &mut Canvas, t: f32) {
    gradient(c, Rect(222, 264, 594, 148), 0x689cda, 0xffd59e);
    let drift = (13. * (TAU * t).sin()) as i32;
    for (x, y, r) in [
        (364 + drift, 292, 20),
        (727 + drift, 315, 17),
        (470 + drift, 321, 11),
    ] {
        for (u, v, w, h) in [
            (0, 0, 3 * r, r / 3),
            (r, 0, r, r * 2 / 3),
            (-r, 0, r * 4 / 5, r / 2),
        ] {
            c.oval(x + u, y + v, w, h, 0xffe5ce);
        }
    }
    for (radius, a) in [(52, 26), (45, 42), (37, 64)] {
        c.glass(
            Rect(598 - radius, 328 - radius, 2 * radius, 2 * radius),
            radius,
            0xffefae,
            a,
        );
    }
    c.oval(598, 328, 29, 29, 0xffedac);
    // Layers get darker towards the shore.
    for (x, y, w) in [
        (267, 320, 45),
        (378, 349, 62),
        (453, 304, 90),
        (507, 336, 83),
        (636, 338, 74),
        (723, 312, 93),
    ] {
        polygon(c, &[(x - w, 411), (x, y), (x + w, 411)], 0x7b86b6);
        polygon(c, &[(x, y), (x + w, 411), (x + 14, 411)], 0xb69ebb);
        polygon(
            c,
            &[
                (x - w / 4, y + (411 - y) / 4),
                (x, y),
                (x + w / 4, y + (411 - y) / 4),
                (x + 1, y + 14),
            ],
            0xffe4d5,
        );
    }
    for (i, col) in [0x556e9f, 0x3a5778, 0x203e5d].into_iter().enumerate() {
        for x in 222..816 {
            let u = (x - 515) as f32;
            let d = (u.abs() / 300.).powi(2);
            let y = (386. + i as f32 * 17. - d * 66.
                + (u * 0.038 + 2. * i as f32).sin() * 8.
                + (u * 0.017).cos() * 9.) as i32;
            if y < 413 {
                c.rect(x, y, 1, 413 - y, col);
            }
        }
    }
    for x in (230..807).step_by(8) {
        let d = (x - 514i32).abs();
        if d < 188 {
            continue;
        }
        let h = 16 + (hash(x, 2) % 22) as i32 + (d - 188) / 3;
        for j in [0, 8, 16] {
            polygon(
                c,
                &[(x, 405 - h + j), (x - 8, 425 - h + j), (x + 8, 425 - h + j)],
                0x193d59,
            );
        }
        c.rect(x - 1, 405 - h, 2, h + 8, 0x193d59);
    }
    gradient(c, Rect(222, 412, 594, 98), 0x66c1c4, 0x155d89);
    for i in 0..138 {
        let h = hash(i, 59);
        let x = 238 + (h % 534) as i32 + (10. * (TAU * t + i as f32).sin()) as i32;
        let y = 414 + (hash(i, 20) % 94) as i32;
        let col = if (x - 594).abs() < 50 - (y - 412) / 3 {
            0xffdb99
        } else {
            0x9befe2
        };
        c.tint(
            Rect(x, y, 6 + ((h >> 9) % 24) as i32, 2),
            col,
            47 + ((h >> 21) % 85) as i32,
        );
    }
    for (x, y) in [(295, 306), (315, 296), (688, 288)] {
        let pitch = (3. * (TAU * t * 3. + x as f32).sin()) as i32;
        for dx in [-6, 6] {
            c.stroke(x + drift, y, x + drift + dx, y - 2 - pitch, 2, 0x284965);
        }
    }
}

fn boat(c: &mut Canvas, x: i32, y: i32, t: f32) {
    for i in 0..13 {
        let wave = (6. * (TAU * t * 2. + i as f32 * 2.).sin()) as i32;
        let w = 50 - i * 3;
        c.tint(
            Rect(x - w + wave, y + 12 + i * 3, w, 2),
            0xffeca8,
            110 - i * 6,
        );
        c.tint(Rect(x + wave, y + 12 + i * 3, w, 2), 0xff8965, 124 - i * 6);
    }
    for i in 0..3 {
        let tail = x - 118 + (8. * (TAU * t * 3. + i as f32).cos()) as i32;
        c.stroke(tail, y + 10 + i * 3, x - 18, y + 9 + i * 2, 2, 0xa4e3d4)
    }
    c.stroke(x, y - 103, x, y, 4, 0x193653);
    c.stroke(x - 56, y - 7, x, y - 7, 3, 0x193653);
    polygon(
        c,
        &[(x - 4, y - 92), (x - 58, y - 10), (x - 4, y - 10)],
        0xfff7de,
    );
    polygon(
        c,
        &[(x - 10, y - 69), (x - 39, y - 10), (x - 20, y - 10)],
        0xf9dcbc,
    );
    polygon(
        c,
        &[(x + 5, y - 79), (x + 5, y - 11), (x + 53, y - 11)],
        0xde4a41,
    );
    polygon(
        c,
        &[(x + 5, y - 79), (x + 34, y - 11), (x + 53, y - 11)],
        0xff7c54,
    );
    let flag = (3. * (TAU * t * 4.).sin()) as i32;
    polygon(
        c,
        &[(x, y - 103), (x - 27, y - 97 + flag), (x, y - 91)],
        0xfe5848,
    );
    polygon(
        c,
        &[
            (x - 62, y - 3),
            (x + 68, y - 3),
            (x + 51, y + 12),
            (x - 47, y + 12),
        ],
        0x173450,
    );
    c.stroke(x - 62, y - 3, x + 67, y - 3, 4, 0xffddb0);
    for dx in [-23, -8, 7, 22] {
        c.oval(x + dx, y + 5, 3, 3, AMBER);
    }
    c.stroke(x + 47, y + 12, x + 70, y + 9, 2, 0xebf8e6);
}

pub(super) fn narrator(c: &mut Canvas, arch: usize, t: f32, p: f32) {
    c.round(Rect(215, 257, 608, 260), 14, 0x385573);
    lake(c, t);
    let x = 510 - (101. * (TAU * t).cos()) as i32;
    let y = 458 + (2. * (TAU * t * 3.).sin()) as i32;
    boat(c, x, y, t);
    focus(c, Rect(x - 71, y - 111, 147, 131), PAPER);
    // The caption is grounded in two details of the illustrated video.
    if arch == 2 {
        focus(c, Rect(686, 420, 100, 48), SEA);
    }
    c.text(225, 536, 2, "Video", TEXT);
    c.round(Rect(302, 543, 508, 5), 2, 0x385573);
    if p > 0. {
        c.round(Rect(302, 543, (508. * p) as i32, 5), 2, SEA);
    }
    pulse(c, 302 + (508. * p) as i32, 545, SEA);
    arrow(c, 837, 894, 396, ease(0.1, 0.34, p));

    c.text(924, 287, 4, "Generated caption", SOFT);
    let lines = [
        ("A boat with", TEXT),
        ("a red sail", CORAL),
        ("crosses a lake.", SEA),
    ];
    for (i, (s, col)) in lines.into_iter().enumerate() {
        let at = 0.17 + i as f32 * 0.22;
        let n = ((p - at) / 0.22 * s.len() as f32).clamp(0., s.len() as f32) as usize;
        let y = 337 + 49 * i as i32;
        if n > 0 {
            c.text(923, y, 7, &s[..n], col);
        }
        if n < s.len() && p >= at && p < at + 0.22 {
            c.rect(926 + width(7, &s[..n]), y + 4, 3, 36, SEA);
        }
        if n == 0 && p < at {
            c.round(Rect(926, y + 24, width(7, s), 6), 3, 0x355170);
        }
    }
    if p >= 0.85 {
        c.stroke(925, 518, 931, 524, 3, SEA);
        c.stroke(931, 524, 943, 511, 3, SEA);
        c.text(956, 507, 2, "Matches visible details", SOFT);
    }
}

// Product plate for the diffusion example. Cache the curved headband and
// shaded ear cups once, then reveal their detail at several resolutions.
fn headphones() -> Canvas {
    let mut c = Canvas::new(274, 202);
    gradient(&mut c, Rect(0, 0, 274, 157), 0xffd4ad, 0xffab87);
    gradient(&mut c, Rect(0, 157, 274, 45), 0xffc098, 0xee8e75);
    for (w, h, col) in [(98, 10, 0xef9b7b), (79, 8, 0xd78366), (63, 6, 0xb56754)] {
        c.oval(141, 179, w, h, col);
    }
    for (radius, thick, col) in [
        (72, 22, 0x143b50),
        (75, 15, 0x107477),
        (77, 10, 0x15b6ad),
        (80, 3, 0x65edcf),
    ] {
        let pos = |i: f32| {
            (
                137 + (radius as f32 * (i * PI / 48.).cos()).round() as i32,
                99 - (radius as f32 * (i * PI / 48.).sin()).round() as i32,
            )
        };
        for i in 0..48 {
            let (x, y) = pos(i as f32);
            let (u, v) = pos(i as f32 + 1.);
            c.stroke(x, y, u, v, thick, col);
        }
    }
    for side in [-1, 1] {
        let x = 137 + side * 73;
        c.round(Rect(x - 9, 82, 18, 49), 8, 0x356071);
        c.rect(x - 6, 85, 11, 37, 0xb5dddf);
        c.rect(x - 4, 87, 3, 33, 0xf9ffff);
        c.round(Rect(x - 11, 76, 22, 18), 6, 0x176473);
        c.rect(x - 10, 78, 20, 3, 0x47cfc0);
        c.round(Rect(x - 12, 99, 24, 34), 9, 0x149892);
        c.oval(x, 114, 7, 7, 0x185169);
        c.oval(x - 1, 112, 4, 4, 0x98d5cd);
        let mut cup = |offset: i32, r: i32, h: i32, col: Color| {
            for j in -h..=h {
                let w = (r as f32 * (1. - (j as f32 / h as f32).powi(2)).sqrt()).round() as i32;
                let u = 137 + side * (59 - offset - j / 4);
                c.rect(u - w, 143 + j, 2 * w + 1, 1, col)
            }
        };
        for (offset, r, h, col) in [
            (10, 22, 37, 0x102940),
            (12, 18, 33, 0x23415a),
            (16, 12, 30, 0x38627a),
            (19, 7, 19, 0x172d44),
            (2, 17, 37, 0x092439),
            (-3, 16, 36, 0x8cdad1),
            (-7, 17, 35, 0x087278),
            (-11, 16, 32, 0x11a29d),
            (-14, 14, 30, 0x36cabb),
            (-16, 12, 25, 0x19aaa6),
            (-17, 10, 22, 0x0c8f94),
        ] {
            cup(offset, r, h, col);
        }
        c.stroke(x + side * 9, 124, x + side * 11, 132, 3, 0x9cf6d9);
    }
    c
}

fn denoise(c: &mut Canvas, x: i32, progress: f32, outline: bool) {
    use std::sync::LazyLock;
    static PLATE: LazyLock<Canvas> = LazyLock::new(headphones);
    static NOISE: LazyLock<Canvas> = LazyLock::new(|| fixed_sample(0., false));
    static SHAPE: LazyLock<Canvas> = LazyLock::new(|| fixed_sample(0.5, false));
    static GUIDE: LazyLock<Canvas> = LazyLock::new(|| fixed_sample(0., true));
    static GUIDED_SHAPE: LazyLock<Canvas> = LazyLock::new(|| fixed_sample(0.5, true));
    fn fixed_sample(p: f32, outline: bool) -> Canvas {
        let mut c = Canvas::new(PLATE.w, PLATE.h);
        reveal(&mut c, 0, 0, &PLATE, p, outline);
        c
    }
    // The first panel, the middle hold, the outcome and the loop dissolve
    // reuse the same four intermediate images and the original product.
    let source: &Canvas = match (progress, outline) {
        (0., false) => &NOISE,
        (0., true) => &GUIDE,
        (0.5, false) => &SHAPE,
        (0.5, true) => &GUIDED_SHAPE,
        (1., _) => &PLATE,
        _ => return reveal(c, x, 299, &PLATE, progress, outline),
    };
    for j in 0..source.h {
        let d = (12 - j.min(source.h - j - 1)).max(0);
        let inset = 12 - ((144 - d * d) as f32).sqrt() as i32;
        let from = (j * source.w + inset) as usize;
        let to = ((299 + j) * c.w + x + inset) as usize;
        let n = (source.w - 2 * inset) as usize;
        c.buf[to..to + n].copy_from_slice(&source.buf[from..from + n]);
    }
}
fn reveal(c: &mut Canvas, x: i32, y: i32, plate: &Canvas, progress: f32, outline: bool) {
    let w = plate.w;
    let h = plate.h;
    let reveal = ease(0., 1., progress);
    let detail = ease(0.44, 0.96, progress);
    let sway = (ease(0., 0.95, progress) * 118.) as i32;
    let alpha = (256. * reveal) as i32;
    let sharp = (256. * detail) as i32;
    for j in 0..h {
        let d = (12 - j.min(h - j - 1)).max(0);
        let inset = 12 - ((144 - d * d) as f32).sqrt() as i32;
        let row = ((y + j) * c.w + x) as usize;
        for i in inset..w - inset {
            let idx = (j * w + i) as usize;
            let target = plate.buf[idx];
            let coarse =
                plate.buf[((j / 8 * 8 + 4).min(h - 1) * w + (i / 8 * 8 + 4).min(w - 1)) as usize];
            let a = hash(i, j);
            let b = hash(i + 17, j + 73);
            let grain = mix(a, b, sway);
            let gray = (grain & 255) * 0x010101;
            let noise = mix(0x39405b, mix(gray, grain, 121), 188);
            let mut value = mix(noise, mix(coarse, target, sharp), alpha);
            if outline && i > 0 && j > 0 {
                let edge = (target & 255).abs_diff(plate.buf[idx - 1] & 255)
                    + (target & 255).abs_diff(plate.buf[idx - w as usize] & 255);
                if edge > 47 {
                    value = mix(TEXT, value, alpha);
                }
            }
            c.buf[row + i as usize] = value;
        }
    }
}

pub(super) fn diffusion(c: &mut Canvas, arch: usize, p: f32) {
    c.text(459, 257, 4, "Prompt", SEA);
    c.text(551, 254, 5, "Teal headphones on a peach backdrop", TEXT);
    let steps = if arch == 1 { 4 } else { 12 };
    for (i, x) in [235, 583, 931].into_iter().enumerate() {
        // Compare the starting noise, an earlier step and the latest sample
        // in chronological order. Hold the middle example at the halfway step.
        let stage = [0., (p * 0.72).min(0.5), p][i];
        let current = (steps as f32 * stage) as i32;
        denoise(c, x, stage, arch == 2);
        let name = match i {
            0 if arch == 2 => "Noise and outline",
            0 => "Starting noise",
            1 => "Find the shape",
            _ if current == steps => "Product mockup",
            _ => "Refine details",
        };
        legend(
            c,
            x + 137,
            name,
            &format!("Step {current} of {steps}"),
            [SOFT, AMBER, SEA][i],
        );
    }
    arrow(c, 522, 568, 399, ease(0., 0.5, p));
    arrow(c, 870, 916, 399, ease(0.5, 1., p));
}
