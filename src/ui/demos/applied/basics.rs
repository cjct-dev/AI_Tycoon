use super::*;

fn envelope(c: &mut Canvas, x: i32, y: i32, color: Color) {
    c.round(Rect(x - 25, y - 14, 50, 35), 5, 0x0b1a31);
    c.round(Rect(x - 25, y - 18, 50, 35), 5, color);
    let flap = [(x - 23, y - 16), (x + 23, y - 16), (x, y + 3)];
    polygon(c, &flap, shade(color, PAPER, 0.56));
    for end in [x - 23, x + 23] {
        c.stroke(end, y - 15, x, y + 4, 2, shade(color, INK, 0.45));
    }
}

pub(super) fn inbox(c: &mut Canvas, t: f32) {
    // The logistic score settles before the user changes the decision rule.
    let score = lerp(0, 60, ease(0.12, 0.36, t));
    let cutoff = lerp(50, 70, ease(0.52, 0.68, t));
    let sorted = t >= 0.36;
    let spam = score >= cutoff;
    let signal = if !sorted {
        ICE
    } else if spam {
        PEACH
    } else {
        JADE
    };
    let lift = lerp(38, 0, ease(0., 0.21, t));
    c.oval(363, 490, 140, 9, 0x0b1a31);
    polygon(
        c,
        &[(224, 356), (363, 263), (502, 356), (502, 485), (224, 485)],
        0x2767b0,
    );
    c.round(Rect(241, 273 + lift, 244, 180), 12, 0xd1e4fb);
    c.round(Rect(241, 269 + lift, 244, 180), 12, TEXT);
    let y = 280 + lift;
    c.oval(267, y + 13, 14, 14, 0x038972);
    c.oval(262, y + 9, 5, 3, 0xb8f4bf);
    c.oval(272, y + 7, 5, 3, 0xccffd2);
    c.stroke(267, y + 20, 267, y + 10, 2, PAPER);
    c.text(290, y + 1, 3, "Sprig Market", NAVY);
    c.text(256, y + 35, 5, "Your receipt", NAVY);
    c.round(Rect(256, y + 70, 131, 27), 7, 0xffe2b5);
    c.text(266, y + 72, 2, "Special offer", 0x924014);
    for i in 0..2 {
        let x = 405 + i * 29;
        for k in [0, 6] {
            c.oval(x + k, y + 83 - k, 8, 6, 0x2268bc);
            c.oval(x + k, y + 83 - k, 6, 4, TEXT);
        }
        c.stroke(x, y + 83, x + 7, y + 76, 2, 0x2268bc);
    }
    polygon(c, &[(224, 354), (380, 442), (224, 488)], 0x67baf4);
    polygon(c, &[(502, 354), (346, 442), (502, 488)], 0x4293dd);
    polygon(c, &[(224, 488), (363, 411), (502, 488)], 0x86ccfc);
    c.round(Rect(224, 484, 278, 6), 3, 0x7bbdf1);
    for x in [226, 500] {
        line(c, (x, 486), (363, 411), 2, 0xb3e6ff);
    }
    arrow(c, 521, 565, 388, ease(0.12, 0.3, t));
    // A semicircular probability gauge, with a separate sliding cutoff.
    let pivot = (724, 414);
    let angle = |pct: i32| PI + PI * pct as f32 / 100.;
    for i in 0..100 {
        let tint = if i < cutoff { JADE } else { PEACH };
        line(
            c,
            polar(pivot, angle(i), 120.),
            polar(pivot, angle(i + 1), 120.),
            12,
            tint,
        );
    }
    for i in (0..=100).step_by(5) {
        line(
            c,
            polar(pivot, angle(i), 101.),
            polar(pivot, angle(i), if i % 10 == 0 { 91. } else { 96. }),
            2,
            SOFT,
        );
    }
    let marker = polar(pivot, angle(cutoff), 120.);
    line(
        c,
        polar(pivot, angle(cutoff), 105.),
        polar(pivot, angle(cutoff), 135.),
        4,
        TEXT,
    );
    glow(c, marker, AMBER);
    c.center(724, 255, 3, &format!("Cutoff  {cutoff}%"), AMBER);
    line(c, pivot, polar(pivot, angle(score), 83.), 6, signal);
    c.oval(724, 414, 12, 12, signal);
    c.oval(724, 414, 5, 5, INK);
    c.center(724, 433, 7, &format!("{score}%"), signal);
    // The paper follows the current decision instead of changing its score.
    let delivery = ease(0.36, 0.48, t);
    let reroute = ease(0.593, 0.76, t);
    let tray_y = lerp(419, 292, reroute);
    for (y, name, col, active) in [(291, "Inbox", JADE, !spam), (418, "Junk", PEACH, spam)] {
        let accent = if active && sorted { col } else { LINE };
        c.round(Rect(970, y + 14, 229, 58), 11, DEEP);
        polygon(
            c,
            &[(970, y + 40), (987, y), (1182, y), (1199, y + 40)],
            shade(accent, DEEP, 0.74),
        );
        c.round(Rect(970, y + 37, 229, 38), 10, accent);
        c.center(
            1085,
            y + 42,
            4,
            name,
            if active && sorted { INK } else { SOFT },
        );
        if active && sorted {
            check(c, 1170, y + 56, INK);
        }
    }
    if delivery > 0. {
        let x = lerp(874, 1084, delivery) - (104. * (PI * reroute).sin()) as i32;
        let y = lerp(391, tray_y + 10, delivery) - (48. * (PI * delivery).sin()) as i32;
        envelope(c, x, y, AMBER);
    }
    legend(c, 363, "A real receipt", "Two links and an offer", TEXT);
    legend(c, 724, "Spam probability", "Model output", ICE);
    let (title, explanation) = if !sorted {
        ("Sorting mail", "Compare score and cutoff")
    } else if spam {
        ("False alarm", "The receipt went to junk")
    } else {
        ("Delivered", "The receipt is below the cutoff")
    };
    legend(c, 1084, title, explanation, signal);
}

// A compact storefront with lit windows and a striped canvas awning.
fn bakery(c: &mut Canvas) {
    c.oval(348, 481, 135, 13, 0x0a1a30);
    c.round(Rect(242, 292, 214, 185), 7, 0xa56045);
    c.rect(242, 298, 200, 178, 0xe9a574);
    for i in 0..9 {
        let y = 306 + i * 18;
        c.rect(242, y, 200, 2, 0xd18862);
        for j in 0..4 {
            c.rect(249 + 50 * j + (i % 2) * 20, y, 2, 16, 0xd18862);
        }
    }
    c.round(Rect(258, 263, 168, 57), 9, 0xeeae63);
    c.round(Rect(262, 266, 160, 54), 8, 0x10786e);
    c.center(342, 272, 4, "BAKERY", 0xffedc9);
    for (x, w) in [(258, 102), (369, 58)] {
        c.round(Rect(x - 4, 353, w + 8, 123), 5, 0xffe6aa);
        c.rect(x, 358, w, 114, 0x185671);
        c.rect(x + 4, 361, w - 8, 100, 0x337392);
        c.rect(x + 9, 361, 4, 94, 0x6eabc4);
    }
    for j in 0..2 {
        let y = 395 + 38 * j;
        c.rect(256, y + 10, 106, 7, 0xffdb8e);
        for n in 0..2 {
            let x = 284 + n * 46;
            c.oval(x, y, 20, 11, 0xbe652f);
            c.oval(x, y - 3, 19, 10, 0xffc36a);
            for k in -1..=1 {
                c.stroke(x + 9 * k - 3, y - 6, x + 9 * k + 1, y + 1, 3, 0xffedb0);
            }
        }
    }
    c.oval(382, 420, 4, 4, AMBER);
    c.rect(374, 442, 48, 20, 0x1e5d7d);
    c.rect(242, 468, 200, 11, 0x996043);
    c.rect(234, 475, 217, 7, 0xe5b598);
    for j in 0..9 {
        let x = 227 + j * 26;
        let (top, front) = if j % 2 == 0 {
            (0xf76e65, 0xc14344)
        } else {
            (0xfff6d7, 0xe1d5b8)
        };
        polygon(
            c,
            &[
                (x + 13 - j * 3, 308),
                (x + 36 - j * 3, 308),
                (x + 26, 347),
                (x, 347),
            ],
            top,
        );
        c.oval(x + 13, 348, 13, 11, front);
        c.rect(x, 345, 26, 7, front);
    }
}

pub(super) fn demand(c: &mut Canvas, t: f32) {
    bakery(c);
    arrow(c, 473, 505, 388, ease(0.05, 0.24, t));
    let historical = [24, 32, 28, 36];
    let mean = historical.iter().sum::<i32>() / historical.len() as i32;
    let weather = lerp(0, 4, ease(0.40, 0.52, t));
    let orders = lerp(0, 2, ease(0.56, 0.67, t));
    let prediction = mean + weather + orders;
    let forecast = lerp(0, mean, ease(0.27, 0.39, t)) + weather + orders;
    let axis = 462;
    slab(c, Rect(517, 264, 424, 227), DEEP);
    c.text(538, 278, 1, "LOAVES SOLD", SOFT);
    c.right(922, 278, 1, "NEXT", AMBER);
    for n in [10, 20, 30, 40] {
        let y = axis - 3 * n;
        c.rect(572, y, 341, 1, 0x2c4762);
        c.right(561, y - 9, 0, &n.to_string(), SOFT);
    }
    for (i, n) in historical.into_iter().enumerate() {
        let phase = i as f32 * 0.045;
        let h = lerp(0, 3 * n, ease(phase, phase + 0.16, t));
        let x = 594 + i as i32 * 64;
        if h > 0 {
            c.round(Rect(x, axis - h, 38, h), 6, 0x276fb1);
            c.rect(x + 3, axis - h + 2, 32, 3, ICE);
        }
        if h == 3 * n {
            c.center(x + 19, axis - 29, 2, &n.to_string(), TEXT);
        }
    }
    for y in (309..469).step_by(9) {
        c.rect(850, y, 2, 5, SOFT);
    }
    if forecast > 0 {
        let y = axis - 3 * forecast;
        c.round(Rect(871, y, 41, axis - y), 6, JADE);
        c.center(892, y - 28, 4, &forecast.to_string(), JADE);
    }
    c.rect(572, axis, 342, 2, SOFT);
    if t > 0.28 {
        for x in (579..917).step_by(12) {
            c.rect(x, axis - mean * 3, 6, 2, AMBER);
        }
    }
    arrow(c, 952, 982, 388, ease(0.29, 0.49, t));
    // Baseline and two corrections correspond to the stacked prediction.
    slab(c, Rect(998, 266, 222, 225), PANEL_BLUE);
    c.round(Rect(1049, 259, 120, 20), 8, 0x7894ad);
    c.round(Rect(1058, 259, 102, 6), 3, 0xd8e4ef);
    c.center(1109, 289, 4, "Friday order", TEXT);
    for (i, (name, value, when, col)) in [
        ("Average", mean, 0.27, ICE),
        ("Sunshine", weather, 0.40, AMBER),
        ("Preorders", orders, 0.56, MAUVE),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 328 + i as i32 * 32;
        let tone = shade(LINE, col, ease(when, when + 0.1, t));
        c.oval(1019, y + 10, 5, 5, tone);
        if i == 1 {
            for a in 0..8 {
                let angle = TAU * a as f32 / 8.;
                line(
                    c,
                    polar((1019, y + 10), angle, 8.),
                    polar((1019, y + 10), angle, 10.),
                    2,
                    tone,
                );
            }
        }
        c.text(1037, y, 2, name, SOFT);
        let amount = if t < when {
            "-".to_owned()
        } else if i == 0 {
            value.to_string()
        } else {
            format!("+{value}")
        };
        c.right(1197, y, 3, &amount, tone);
    }
    c.rect(1018, 424, 180, 1, LINE);
    let total = if t < 0.39 {
        "Estimating".to_owned()
    } else {
        format!("{prediction} loaves")
    };
    c.center(1109, 438, 6, &total, JADE);
    legend(c, 345, "Past Fridays", "Use completed sales", TEXT);
    legend(
        c,
        730,
        "Predict the next one",
        "The dashed line marks the average",
        ICE,
    );
    legend(c, 1109, "Adjust the order", "Add two corrections", JADE);
}
