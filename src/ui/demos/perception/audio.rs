use super::*;

// Syllable-shaped energy peaks shared by the waveform, frequency bands
// and the output cursor. The silent gaps between words stay visible.
fn amplitude(u: f32, words: &[(f32, f32, &str)]) -> f32 {
    for &(a, b, _) in words {
        if (a..b).contains(&u) {
            let v = (u - a) / (b - a);
            return (v * PI).sin().sqrt() * (0.72 + 0.24 * (11. * v + a * 39.).cos());
        }
    }
    0.
}

fn waveform(c: &mut Canvas, rect: Rect, p: f32, words: &[(f32, f32, &str)], col: Color) {
    let Rect(x, y, w, h) = rect;
    c.rect(x, y + h / 2, w, 1, 0x426284);
    for i in 0..w / 4 {
        let u = (4 * i) as f32 / w as f32;
        let a = amplitude(u, words) * (0.62 + (hash(i, 37) >> 24) as f32 / 650.);
        let radius = 1 + ((h / 2) as f32 * a) as i32;
        c.round(
            Rect(x + 4 * i, y + h / 2 - radius, 3, 2 * radius),
            1,
            if u <= p {
                shade(col, TEXT, a * 0.45)
            } else {
                0x497293
            },
        );
    }
}

fn microphone(c: &mut Canvas, p: f32, energy: f32) {
    let x = 330;
    let glow = shade(BLUE, SEA, p);
    for k in 0..3 {
        let r = 78 + 10 * k + (4. * energy) as i32;
        c.glass(
            Rect(x - r, 360 - r, 2 * r, 2 * r),
            r,
            glow,
            11 + (energy * 9.) as i32,
        );
    }
    c.oval(x, 488, 69, 10, 0x09192b);
    c.oval(x, 483, 60, 9, 0x45678c);
    c.oval(x, 480, 60, 9, 0x90acbc);
    c.round(Rect(x - 10, 415, 20, 68), 5, 0x537288);
    c.rect(x - 7, 428, 6, 52, 0xafc9d6);
    for (y, thick, col) in [(4, 13, 0x2c5475), (0, 10, 0x8db2c8), (0, 4, 0xe0eef3)] {
        for i in 0..32 {
            let pos = |j: f32| {
                (
                    x + (63. * (PI * j / 32.).cos()) as i32,
                    372 + y + (60. * (PI * j / 32.).sin()) as i32,
                )
            };
            let (a, b) = pos(i as f32);
            let (d, e) = pos(i as f32 + 1.);
            c.stroke(a, b, d, e, thick, col);
        }
        for dx in [-63, 63] {
            c.stroke(x + dx, 347 + y, x + dx, 374 + y, thick, col);
        }
    }
    for dx in [-57, 57] {
        c.oval(x + dx, 353, 11, 11, 0x6d8da3);
        c.oval(x + dx, 351, 7, 7, 0xd6e6f5);
    }
    c.round(Rect(x - 48, 268, 96, 148), 46, 0x25587b);
    c.round(Rect(x - 48, 264, 96, 146), 46, 0xd6f2fa);
    c.round(Rect(x - 45, 269, 90, 138), 45, 0x8cb9c8);
    c.round(Rect(x - 42, 270, 72, 133), 36, 0xb1d9e3);
    for i in 0..7 {
        let padding = (i - 3i32).abs().pow(2);
        c.round(
            Rect(x - 34 + padding, 283 + i * 11, 68 - 2 * padding, 7),
            3,
            0xe3f9fc,
        );
        c.round(
            Rect(x - 34 + padding, 282 + i * 11, 68 - 2 * padding, 6),
            3,
            0x163b5a,
        );
    }
    c.round(Rect(x - 24, 365, 48, 18), 9, 0x163e5b);
    for i in 0..6 {
        c.round(
            Rect(x - 17 + 6 * i, 369, 4, 10),
            2,
            if i as f32 <= energy * 6. {
                SEA
            } else {
                0x48728d
            },
        );
    }
    c.center(x, 525, 4, "Speech input", TEXT);
}

pub(super) fn captions(c: &mut Canvas, arch: usize, progress: f32) {
    // Full context buffers the clip before decoding. Streaming can emit
    // each successive word while the microphone is still collecting audio.
    let (p, decoded, label, window) = match arch {
        1 => (progress, progress, "Streaming captions", 40),
        2 => (
            (progress / 0.74).min(1.),
            ((progress - 0.74) / 0.26).clamp(0., 1.),
            if progress < 0.74 {
                "Listening to the whole clip"
            } else {
                "Full clip transcript"
            },
            720,
        ),
        _ => (progress, progress, "Live captions", 80),
    };
    let words = [
        (0.01, 0.19, "Deliver"),
        (0.20, 0.32, "four"),
        (0.34, 0.49, "crates"),
        (0.50, 0.575, "to"),
        (0.59, 0.815, "platform"),
        (0.83, 0.985, "nine."),
    ];
    microphone(c, p, amplitude(p, &words));
    let x = 485;
    let w = 720;
    waveform(c, Rect(x, 266, w, 86), p, &words, SEA);
    // Rows stand for frequency bands. The bright ridges trace changing
    // vowel resonances as the same playhead moves through the clip.
    for i in 0..144 {
        let u = i as f32 / 144.;
        let e = amplitude(u, &words);
        for j in 0..16 {
            let f = j as f32;
            let ridge = |v: f32| 1. / (1. + (f - v).powi(2));
            let a = e
                * (0.26
                    + ridge(12. + (42. * u).sin())
                    + ridge(8. + (16. * u).sin() * 2.)
                    + 0.7 * ridge(4. + (24. * u).cos() * 1.8)
                    + (hash(i, j) >> 26) as f32 / 145.);
            let hot = shade(
                shade(0x15324e, 0x7868cd, a * 1.5),
                0xffb365,
                (a - 0.56) * 1.5,
            );
            c.rect(
                x + 5 * i,
                364 + 5 * j,
                4,
                4,
                if u <= p { hot } else { mix(hot, INK, 126) },
            );
        }
    }
    let head = x + (w as f32 * p) as i32;
    c.tint(
        Rect((head - window).max(x), 364, window.min(head - x), 80),
        SEA,
        22,
    );
    c.rect(head, 265, 2, 181, AMBER);
    pulse(c, head + 1, 267, AMBER);
    c.text(x, 461, 2, label, SOFT);
    let mut l = x;
    for (a, b, s) in words {
        if decoded >= a {
            c.text(l, 495, 6, s, if decoded < b { SEA } else { TEXT });
        } else {
            c.round(Rect(l, 517, width(6, s), 5), 2, 0x304963);
        }
        l += width(6, s) + 10;
    }
    let count = words
        .iter()
        .filter(|&&(start, _, _)| decoded >= start)
        .count();
    c.right(
        1205,
        461,
        2,
        &format!("{count} / {} words", words.len()),
        SOFT,
    );
}

fn speaker(c: &mut Canvas, x: i32, power: f32) {
    // Raked surround, two recessed drivers and a warm line around the woofer.
    c.oval(x, 499, 104, 11, 0x0a192c);
    c.round(Rect(x - 96, 270, 192, 230), 28, 0x08172d);
    c.round(Rect(x - 96, 264, 192, 230), 28, 0x5b7b99);
    c.round(Rect(x - 94, 267, 188, 226), 26, 0x223d59);
    c.round(Rect(x - 88, 271, 176, 217), 23, 0x20364f);
    for dx in [-75, 75] {
        for y in [286, 474] {
            c.oval(x + dx, y, 4, 4, 0x0d2035);
            c.oval(x + dx, y, 2, 2, 0x58748b);
        }
    }
    for (r, col) in [
        (31, 0x476080),
        (29, 0x0e1d32),
        (24, 0x102942),
        (17, 0x36526f),
        (13, 0x6d96b6),
        (8, 0x98bdd2),
    ] {
        c.oval(x, 310, r, r, col)
    }
    let size = 59 + (power * 7.) as i32;
    c.oval(x, 413, 71, 71, 0x0b192a);
    c.oval(x, 413, size + 3, size + 3, shade(0xf09051, 0xffde85, power));
    for r in (1..=size).rev() {
        c.oval(
            x,
            413,
            r,
            r,
            shade(0x45617f, 0x0e1e33, r as f32 / size as f32),
        );
    }
    c.oval(x, 413, 25, 25, 0x0f2039);
    c.oval(x, 412, 23, 23, 0x405872);
    c.oval(x - 4, 408, 16, 16, 0x4d6983);
    c.oval(x - 10, 402, 6, 4, 0x6786a0);
    c.oval(x + 54, 310, 4, 4, SEA);
}

pub(super) fn voice(c: &mut Canvas, arch: usize, p: f32) {
    let words = [
        (0., 0.23, "Lead"),
        (0.25, 0.39, "the"),
        (0.40, 0.65, "way,"),
        (0.79, 1., "Jo."),
    ];
    let x = 330;
    let w = 610;
    let coord = |u: f32| x + (w as f32 * u) as i32;
    c.text(232, 262, 2, "Script", SOFT);
    c.text(232, 287, 7, "Lead", AMBER);
    c.text(232 + width(7, "Lead "), 287, 7, "the way, Jo.", TEXT);
    c.text(650, 268, 2, "Pronunciation", SOFT);
    c.text(650, 298, 4, "Lead sounds like \"leed\".", AMBER);
    c.text(232, 383, 4, "Pitch", SOFT);
    c.text(232, 458, 4, "Speech", SOFT);

    for y in [357, 390, 423] {
        c.rect(x, y, w, 1, 0x38516a);
    }
    let (a, b) = (coord(0.65), coord(0.79));
    c.round(Rect(a, 347, b - a, 166), 9, 0x323c51);
    c.center((a + b) / 2, 380, 2, "Pause", AMBER);
    c.round(Rect((a + b) / 2 - 6, 412, 4, 18), 2, AMBER);
    c.round(Rect((a + b) / 2 + 2, 412, 4, 18), 2, AMBER);
    for (i, (start, end, word)) in words.into_iter().enumerate() {
        let color = [AMBER, BLUE, SEA, VIOLET][i];
        let val = |f: f32| {
            let arc = [1.0, 0.49, 1.3, 0.75][i];
            let stretch = [0.9, 0.68, 1.17][arch.min(2)];
            (
                coord(start + (end - start) * f),
                412 - ((17. + 11. * (PI * f).sin() + 8. * (f * 4.).cos()) * stretch * arc) as i32,
            )
        };
        for j in 0..30 {
            let (u, v) = val(j as f32 / 30.);
            let (r, s) = val((j + 1) as f32 / 30.);
            c.stroke(
                u,
                v,
                r,
                s,
                4,
                if u <= coord(p) {
                    color
                } else {
                    mix(INK, color, 98)
                },
            );
        }
        let l = coord(start);
        let r = coord(end);
        waveform(
            c,
            Rect(l, 429, r - l, 87),
            ((p - start) / (end - start)).clamp(0., 1.),
            &[(0., 1., word)],
            color,
        );
        c.center(
            (l + r) / 2,
            525,
            4,
            word,
            if p > start { color } else { SOFT },
        );
    }
    let head = coord(p);
    c.rect(head, 352, 2, 163, TEXT);
    pulse(c, head + 1, 354, AMBER);
    speaker(c, 1100, amplitude(p, &words));
    c.center(1100, 525, 4, "Generated speech", TEXT);
}
