use super::*;

pub(super) fn search(c: &mut Canvas, arch: usize, t: f32) {
    let query = "I forgot my passcode";
    let count = lerp(0, query.len() as i32, ease(0., 0.21, t)) as usize;
    slab(c, Rect(221, 264, 298, 227), PANEL_BLUE);
    c.round(Rect(235, 278, 270, 43), 18, TEXT);
    c.oval(255, 296, 8, 8, 0x2266b3);
    c.oval(255, 296, 5, 5, TEXT);
    c.stroke(261, 302, 267, 308, 4, 0x2266b3);
    c.text(279, 288, 3, &query[..count], NAVY);
    if count < query.len() {
        c.rect(279 + width(3, &query[..count]), 289, 2, 22, 0x247fe2);
    }
    // Padlock and a missing passcode. The visual changes as the query
    // becomes an embedding and the winning article is retrieved.
    let rerank = arch == 2;
    let second = if rerank { ease(0.63, 0.81, t) } else { 0. };
    let unlock = if rerank {
        ease(0.77, 0.87, t)
    } else {
        ease(0.69, 0.77, t)
    };
    let x = 371;
    let y = 380 - lerp(0, 15, unlock);
    for (radius, tone) in [(37, 0x76bdeb), (30, 0xc3eaff), (24, PANEL_BLUE)] {
        c.oval(x, y, radius, radius, tone);
    }
    c.rect(x - 39, y, 78, 43, PANEL_BLUE);
    c.rect(x - 36, y - 1, 13, 28, 0xb4e1ff);
    c.rect(x + 24, y - 1, 13, lerp(28, 9, unlock), 0xb4e1ff);
    c.round(Rect(x - 58, 393, 116, 72), 14, 0x0e243f);
    c.round(Rect(x - 58, 388, 116, 72), 14, shade(AMBER, JADE, unlock));
    c.round(Rect(x - 43, 405, 86, 35), 9, 0x254462);
    for i in -1..=1 {
        c.oval(x + 22 * i, 422, 6, 6, TEXT);
    }
    arrow(c, 533, 565, 386, ease(0.16, 0.31, t));

    // Unit vectors make the cosine the dot product. The small encoder
    // uses a coarser direction. Only the result order is used for ranking.
    let q = if arch == 1 { -PI / 4. } else { -0.6_f32.asin() };
    let candidates = [
        ("Reset a lost PIN", -0.8_f32.asin(), JADE),
        (
            "Change a passcode",
            if rerank { -0.54_f32.asin() } else { 0. },
            ICE,
        ),
        ("Dispute a charge", -100_f32.to_radians(), MAUVE),
    ];
    let origin = (710, 388);
    let point = |a: f32| polar(origin, a, 100.);
    for r in [50., 100.] {
        for i in 0..72 {
            let a = TAU * i as f32 / 72.;
            line(c, polar(origin, a, r), polar(origin, a + 0.055, r), 2, LINE);
        }
    }
    c.rect(590, 387, 240, 2, LINE);
    c.rect(709, 266, 2, 242, LINE);
    for (i, (_, a, col)) in candidates.into_iter().enumerate() {
        let pos = point(a);
        let p = ease(0.2 + 0.07 * i as f32, 0.33 + 0.07 * i as f32, t);
        let tip = polar(origin, a, 100. * p);
        line(c, origin, pos, 2, LINE);
        line(c, origin, tip, 4, col);
        c.oval(pos.0, pos.1, 14, 14, shade(LINE, col, p));
        c.center(pos.0, pos.1 - 10, 2, ["A", "B", "C"][i], INK);
    }
    let angle = lerp(0, (q * 1000.) as i32, ease(0.36, 0.56, t)) as f32 / 1000.;
    let progress = ease(0.28, 0.44, t);
    if progress > 0. {
        let end = polar(origin, angle, 131. * progress);
        line(c, origin, end, 3, AMBER);
        glow(c, end, AMBER);
        if t > 0.54 {
            for i in 0..10 {
                let f = i as f32 / 10.;
                line(
                    c,
                    polar(origin, q + (candidates[usize::from(rerank)].1 - q) * f, 64.),
                    polar(
                        origin,
                        q + (candidates[usize::from(rerank)].1 - q) * (f + 0.1),
                        64.,
                    ),
                    4,
                    TEXT,
                );
            }
        }
    }
    c.oval(origin.0, origin.1, 6, 6, TEXT);
    c.round(Rect(630, 449, 160, 61), 10, INK);
    c.center(710, 456, 1, "QUERY VECTOR", AMBER);
    let direction = format!("({:.2}, {:.2})", q.cos(), -q.sin());
    c.center(
        710,
        478,
        2,
        if t > 0.46 { &direction } else { "( ... )" },
        SOFT,
    );

    for (i, (name, angle, col)) in candidates.into_iter().enumerate() {
        // Slide the full cards past one another. Keep labels legible at
        // the crossing by shrinking the rows towards their colored tabs.
        let swapping = rerank && i < 2;
        let y = 263
            + if swapping {
                lerp(80 * (1 - i as i32), 80 * i as i32, second)
            } else {
                80 * i as i32
            };
        let p = ease(0.45 + 0.047 * i as f32, 0.62 + 0.047 * i as f32, t);
        let cosine = (q.cos() * angle.cos() + q.sin() * angle.sin()).max(0.);
        let similarity = cosine + second * ([0.97, 0.29, 0.06][i] - cosine);
        let card = if i == 0 {
            shade(
                PANEL_BLUE,
                0x15544d,
                if rerank { second } else { ease(0.67, 0.75, t) },
            )
        } else if rerank && i == 1 {
            shade(PANEL_BLUE, 0x4b4151, ease(0.50, 0.62, t) * (1. - second))
        } else {
            PANEL_BLUE
        };
        if swapping && (0.08..0.92).contains(&second) {
            let h = if i == 0 { 880 } else { 1154 };
            c.round(Rect(h, y + 10, 46, 46), 9, col);
            c.center(h + 23, y + 20, 4, ["A", "B"][i], INK);
            continue;
        }
        slab(c, Rect(863, y, 357, 67), card);
        c.round(Rect(880, y + 10, 41, 47), 4, col);
        polygon(c, &[(910, y + 10), (921, y + 10), (921, y + 21)], card);
        polygon(c, &[(910, y + 10), (910, y + 21), (921, y + 21)], TEXT);
        c.center(900, y + 21, 4, ["A", "B", "C"][i], INK);
        c.text(936, y + 9, 3, name, TEXT);
        let score = if p > 0. {
            format!("{:.2}", similarity * p)
        } else {
            "-".to_owned()
        };
        c.right(1202, y + 9, 3, &score, col);
        c.round(Rect(936, y + 44, 265, 8), 4, DEEP);
        c.round(Rect(936, y + 44, lerp(0, 265, similarity * p), 8), 4, col);
    }
    legend(
        c,
        370,
        "Search question",
        "Different words, similar meaning",
        TEXT,
    );
    legend(
        c,
        710,
        ["Dual encoder", "Small encoder", "Retrieve candidates"][arch.min(2)],
        "Compare directions",
        AMBER,
    );
    legend(
        c,
        1042,
        if rerank && t > 0.63 {
            "Pair scores"
        } else {
            "Cosine similarity"
        },
        if rerank && t > 0.75 {
            "Lost PIN matches better"
        } else if rerank && t > 0.61 {
            "Reread query and passages"
        } else if rerank && t > 0.49 {
            "B shares the word passcode"
        } else if t > 0.66 {
            "Article A is closest"
        } else {
            "Rank the three articles"
        },
        JADE,
    );
}

fn avatar(c: &mut Canvas, x: i32, y: i32, bot: bool) {
    if bot {
        c.oval(x, y, 23, 23, 0x306399);
        c.stroke(x, y - 10, x, y - 18, 3, TEXT);
        c.oval(x, y - 17, 3, 3, AMBER);
        c.round(Rect(x - 17, y - 11, 34, 25), 8, TEXT);
        c.round(Rect(x - 13, y - 7, 26, 16), 6, INK);
        for side in [-1, 1] {
            c.oval(x + side * 6, y, 2, 4, JADE);
        }
    } else {
        c.oval(x, y, 22, 22, MAUVE);
        c.oval(x, y + 12, 14, 10, 0x7150bb);
        c.oval(x, y - 5, 12, 13, 0x6c3e38);
        c.oval(x, y - 2, 10, 10, 0xfcc191);
        c.oval(x - 4, y - 11, 8, 4, 0x693637);
        for side in [-1, 1] {
            c.oval(x + side * 4, y - 3, 1, 2, NAVY);
        }
        c.stroke(x - 2, y + 3, x + 2, y + 3, 2, 0xac5547);
    }
}

pub(super) fn support(c: &mut Canvas, arch: usize, t: f32) {
    // For readability this example uses a small, word-level vocabulary.
    // The strongest candidate in each distribution becomes new context.
    let choices = [
        (["You", "We", "Returns"], [69, 24, 7]),
        (["can", "may", "should"], [54, 33, 13]),
        (["return", "exchange", "send"], [78, 13, 9]),
        (["unused", "your", "most"], [58, 30, 12]),
        (["items", "goods", "products"], [60, 25, 15]),
        (["within", "for", "before"], [85, 13, 2]),
        (["30", "14", "60"], [91, 6, 3]),
        (["days.", "weeks.", "months."], [96, 3, 1]),
    ];
    let position = ((t - 0.115) / 0.078).clamp(0., 8.);
    let step = (position as usize).min(7);
    let phase = position - step as f32;
    let spoken = position as usize;
    let color = [ICE, MAUVE, AMBER][arch.min(2)];
    avatar(c, 245, 289, false);
    c.text(281, 274, 4, "Customer", TEXT);
    c.round(Rect(221, 321, 274, 75), 12, 0xf1f7ff);
    polygon(c, &[(238, 325), (254, 325), (238, 310)], 0xf1f7ff);
    c.text(240, 332, 3, "How long do I have", NAVY);
    c.text(240, 359, 3, "to return this?", NAVY);
    let accent = shade(LINE, JADE, ease(0.03, 0.14, t));
    c.round(Rect(220, 410, 276, 77), 12, accent);
    c.round(Rect(222, 412, 272, 73), 11, PANEL_BLUE);
    c.text(240, 421, 0, "STORE POLICY", accent);
    c.text(240, 449, 3, "Unused items", TEXT);
    c.round(
        Rect(368, 444, 108, 31),
        8,
        shade(INK, 0x145849, ease(0.06, 0.16, t)),
    );
    c.center(422, 449, 3, "30 days", JADE);
    arrow(c, 506, 550, 380, ease(0.045, 0.17, t));

    slab(c, Rect(565, 264, 303, 225), DEEP);
    c.text(586, 280, 2, "Next word", SOFT);
    c.right(848, 280, 2, &format!("{} / 8", step + 1), color);
    let (words, weights) = choices[step];
    for j in 0..3 {
        let y = 317 + j as i32 * 55;
        let tone = if j == 0 { JADE } else { SOFT };
        c.text(586, y, 3, words[j], if j == 0 { TEXT } else { SOFT });
        c.right(848, y, 3, &format!("{}%", weights[j]), tone);
        c.round(Rect(586, y + 29, 261, 9), 4, PANEL_BLUE);
        let prev = choices[step.saturating_sub(1)].1[j];
        let w = lerp(prev, weights[j], ease(0., 0.33, phase)) as f32 * ease(0.03, 0.16, t);
        c.round(Rect(586, y + 29, (2.61 * w) as i32, 9), 4, tone);
    }
    arrow(
        c,
        879,
        921,
        380,
        if t < 0.12 { 0. } else { ease(0.5, 1., phase) },
    );
    avatar(c, 956, 289, true);
    c.text(990, 276, 4, "Support copilot", TEXT);
    c.round(Rect(934, 322, 286, 138), 13, 0x184e52);
    polygon(c, &[(950, 324), (968, 324), (950, 310)], 0x184e52);
    let mut x = 953;
    for (i, (opts, _)) in choices.iter().enumerate().take(spoken) {
        let row = if i < 3 {
            0
        } else if i < 5 {
            1
        } else {
            2
        };
        if i == 3 || i == 5 {
            x = 953;
        }
        let y = 337 + 37 * row;
        let word = opts[0];
        let w = width(5, word);
        if i + 1 == spoken {
            c.round(Rect(x - 5, y - 2, w + 10, 32), 6, 0x24776e);
        }
        c.text(x, y, 5, word, if i + 1 == spoken { JADE } else { TEXT });
        x += w + 11;
    }
    if spoken == 0 {
        for j in 0..3 {
            let bounce = (TAU * (t * 5. + j as f32 / 3.)).sin();
            c.oval(962 + j * 19, 355 + (4. * bounce) as i32, 5, 5, JADE);
        }
    }
    for j in 0..8 {
        c.round(
            Rect(936 + j * 36, 477, 30, 6),
            3,
            if j < spoken as i32 { JADE } else { LINE },
        );
    }
    legend(c, 357, "Read the policy", "Question and context", TEXT);
    legend(
        c,
        717,
        ["Transformer", "Grouped query", "Long context"][arch.min(2)],
        "Choose the highest probability",
        color,
    );
    legend(
        c,
        1077,
        if spoken == 8 {
            "Draft ready"
        } else {
            "Writing a reply"
        },
        "Each word feeds the next step",
        JADE,
    );
}

pub(super) fn code(c: &mut Canvas, t: f32) {
    // The displayed results use the same comparison as the live line of
    // Python. The program itself is an illustration, never executed as input.
    let fixed = t >= 0.51;
    let started = if fixed { 0.54 } else { 0.06 };
    let seen = (((t - started) / 0.072).floor() as i32).clamp(0, 3);
    let trouble = !fixed && seen >= 2;
    let color = if trouble {
        PEACH
    } else if fixed {
        JADE
    } else {
        ICE
    };
    let operator = if fixed { ">=" } else { ">" };
    slab(c, Rect(219, 264, 514, 232), DEEP);
    c.round(Rect(220, 265, 512, 45), 12, PANEL_BLUE);
    c.rect(220, 292, 512, 18, PANEL_BLUE);
    for (i, col) in [PEACH, AMBER, JADE].into_iter().enumerate() {
        c.oval(241 + i as i32 * 19, 287, 5, 5, col);
    }
    c.text(306, 276, 3, "shipping.py", TEXT);
    c.right(
        710,
        277,
        1,
        if fixed { "EDIT APPLIED" } else { "PYTHON" },
        color,
    );
    c.text(
        245,
        324,
        2,
        "# Free shipping on orders of $50 or more",
        SOFT,
    );
    let body = |c: &mut Canvas, y: i32, tokens: &[(&str, Color)]| {
        let mut x = 284;
        for &(word, col) in tokens {
            c.text(x, y, 4, word, col);
            x += width(4, word);
        }
        x
    };
    c.text(246, 358, 3, "1", SOFT);
    c.text(246, 394, 3, "2", SOFT);
    body(
        c,
        357,
        &[
            ("def  ", MAUVE),
            ("free_shipping", ICE),
            ("(total)", TEXT),
            (":", MAUVE),
        ],
    );
    let x = 284 + width(4, "      return total  ");
    if trouble || fixed {
        let w = width(4, operator) + 12;
        c.round(Rect(x - 6, 390, w, 32), 6, shade(DEEP, color, 0.29));
    }
    let end = body(
        c,
        393,
        &[
            ("      return ", MAUVE),
            ("total  ", TEXT),
            (operator, color),
            ("  50", AMBER),
        ],
    );
    let cursor = lerp(end + 4, x + width(4, operator) + 1, ease(0.29, 0.45, t));
    if !fixed || t < 0.65 {
        c.rect(cursor, 394, 2, 24, TEXT);
    }
    c.rect(239, 432, 472, 1, LINE);
    c.round(Rect(239, 448, 117, 32), 8, shade(INK, color, 0.18));
    c.center(298, 455, 1, "ASSISTANT", color);
    let tip = if fixed {
        "Include orders of exactly $50."
    } else if trouble {
        "Try >= to include $50."
    } else {
        "Check both sides of the limit."
    };
    c.text(372, 453, 2, tip, TEXT);
    arrow(c, 747, 787, 381, ease(started, started + 0.18, t));

    slab(c, Rect(802, 264, 419, 232), PANEL_BLUE);
    c.text(825, 279, 4, "Free shipping?", TEXT);
    let passing = seen - i32::from(trouble);
    c.right(1196, 281, 2, &format!("{passing} of 3 pass"), color);
    for (x, label) in [(851, "TOTAL"), (962, "EXPECTED"), (1076, "ACTUAL")] {
        c.center(x, 323, 0, label, SOFT);
    }
    for i in 0..3 {
        let y = 349 + 46 * i;
        let total = 49 + i;
        let expected = total >= 50;
        let actual = if fixed { total >= 50 } else { total > 50 };
        let complete = seen > i;
        let ok = actual == expected;
        let tint = if !complete {
            SOFT
        } else if ok {
            JADE
        } else {
            PEACH
        };
        let fill = if complete && !ok {
            0x633744
        } else if i == 1 && fixed {
            0x164e50
        } else {
            INK
        };
        c.round(Rect(817, y, 388, 39), 8, fill);
        c.center(851, y + 7, 4, &format!("${total}"), TEXT);
        c.center(962, y + 8, 3, if expected { "Yes" } else { "No" }, SOFT);
        c.center(
            1076,
            y + 8,
            3,
            if !complete {
                "-"
            } else if actual {
                "Yes"
            } else {
                "No"
            },
            tint,
        );
        if complete {
            c.oval(1173, y + 19, 11, 11, tint);
            if ok {
                check(c, 1173, y + 19, INK);
            } else {
                for s in [-4, 4] {
                    c.stroke(1169, y + 19 - s, 1177, y + 19 + s, 3, INK);
                }
            }
        } else if seen == i {
            let pos = polar((1173, y + 19), TAU * t * 9., 6.);
            c.oval(pos.0, pos.1, 3, 3, ICE);
        }
    }
    legend(
        c,
        479,
        if fixed {
            "Corrected comparison"
        } else {
            "Check the boundary"
        },
        if fixed {
            "Greater than or equal to"
        } else {
            "Greater than excludes the limit"
        },
        color,
    );
    let state = if trouble {
        "Boundary test failed"
    } else if seen == 3 {
        "All three tests pass"
    } else if fixed {
        "Running again"
    } else {
        "Running tests"
    };
    legend(c, 1012, state, "A passing sample is only one check", color);
}
