//! Agent and speculative milestones. Examples show choices, uncertainty and
//! evidence. The final three council scenarios are fiction.
use super::*;
use std::f32::consts::TAU;
const PEACH: Color = 0xff967a;
const SLATE: Color = 0x24455f;
const DEEP: Color = 0x091d36;
fn arrive(t: f32, delay: f32) -> f32 {
    smoothstep((t - delay) * 4.5)
}
fn node(c: &mut Canvas, x: i32, y: i32, col: Color, lit: f32) {
    let a = mix(SLATE, col, (lit * 256.) as i32);
    c.oval(x, y, 11, 11, DEEP);
    c.oval(x, y, 8, 8, a);
    c.oval(x - 2, y - 3, 3, 3, mix(a, PAPER, 121));
}
fn trail(c: &mut Canvas, from: Point, to: Point, col: Color, u: f32) {
    let at = |p: f32| {
        let q = smoothstep(p);
        (lerp(from.0, to.0, p), lerp(from.1, to.1, q))
    };
    let mut previous = from;
    for j in 1..=38 {
        let p = j as f32 / 38.;
        let end = at(p);
        c.stroke(
            previous.0,
            previous.1,
            end.0,
            end.1,
            2,
            if p < u { col } else { 0x33536e },
        );
        previous = end;
    }
    if u > 0. && u < 1. {
        let (x, y) = at(u);
        node(c, x, y, col, 1.);
    }
}
fn badge(c: &mut Canvas, (x, y): Point, col: Color, t: f32) {
    let ink = mix(SLATE, col, (t * 256.) as i32);
    c.oval(x, y, 18, 18, ink);
    if t > 0.66 {
        c.stroke(x - 8, y, x - 2, y + 6, 4, INK);
        c.stroke(x - 2, y + 6, x + 9, y - 7, 4, INK);
    } else {
        c.oval(x, y, 5, 5, SOFT);
    }
}
fn frames(c: &mut Canvas, labels: [&str; 3]) {
    for (j, x) in [392, 720, 1045].into_iter().enumerate() {
        c.center(x, 533, 4, labels[j], if j == 2 { SEA } else { SOFT });
    }
}

pub(super) fn render(c: &mut Canvas, p: Plan, t: f32) -> &'static str {
    let v = (t / if matches!(p.kind, 11 | 12) {
        0.86
    } else {
        0.76
    })
    .clamp(0., 1.);
    match p.kind {
        7 => experts(c, v, p.arch),
        9 => archives(c, v, p.arch),
        10 => research(c, v, p.arch),
        11 => revisions(c, v),
        12 => transfer(c, v),
        _ => council(c, v, p.arch),
    }
}

fn experts(c: &mut Canvas, t: f32, arch: usize) -> &'static str {
    // Three decoding steps. Feed the chosen token back into the next
    // context so each set of probabilities answers a different question.
    let step = ((t * 3.) as usize).min(2);
    let phase = (t * 3. - step as f32).min(1.);
    let colors = [SEA, BLUE, VIOLET];
    let col = colors[step];
    let words = ["We", "arrive", "in"];
    let prompt = ["We", "We arrive", "We arrive in"][step];
    let options = [
        [("arrive", 52), ("will", 29), ("leave", 19)],
        [("in", 66), ("at", 27), ("by", 7)],
        [("Paris", 58), ("Rome", 24), ("London", 18)],
    ][step];
    c.text(238, 282, 0, "CURRENT TEXT", SOFT);
    c.text(237, 318, 5, prompt, PAPER);
    let next = arrive(phase, 0.60);
    c.text(
        237,
        356,
        4,
        &format!("+ {}", options[0].0),
        mix(INK, SEA, (next * 256.) as i32),
    );
    for (i, word) in words.iter().take(step + 1).enumerate() {
        let x = 236 + i as i32 * 85;
        let v = if step == i { arrive(phase, 0.) } else { 1. };
        let y = 425 + ((1. - v) * 22.) as i32;
        let live = i == step;
        c.round(
            Rect(x, y, 78, 39),
            12,
            if live {
                mix(SLATE, colors[i], (v * 256.) as i32)
            } else {
                SLATE
            },
        );
        c.center(
            x + 39,
            y + 10,
            2,
            word,
            if live && v > 0.5 { INK } else { SOFT },
        );
        if live {
            c.round(Rect(x + 8, 478, 62, 4), 2, col);
        }
    }
    // The stored bank stays fixed across top-1 and top-2. In the third
    // design each token additionally takes an unconditional shared path.
    let routes = [[0, 5], [4, 7], [1, 3]][step];
    let (input, output) = ((534, 386), (923, 386));
    let bank = 8 + usize::from(arch == 2);
    for i in 0..bank {
        let y = 273 + 224 * i as i32 / (bank as i32 - 1);
        let active = i == routes[0] || (i == routes[1] && arch != 1) || i == 8;
        let color = if i == 8 {
            SEA
        } else if i == routes[0] {
            col
        } else {
            AMBER
        };
        let strength = if active {
            arrive(phase, 0.10 + i as f32 * 0.008)
        } else {
            0.
        };
        trail(c, input, (651, y), color, strength);
        let lit = arrive(phase, 0.23) * strength;
        c.round(
            Rect(651, y - 11, 178, 23),
            7,
            mix(SLATE, color, (lit * 253.) as i32),
        );
        let label = if i == 8 {
            "Shared expert".to_owned()
        } else {
            format!("Expert {}", i + 1)
        };
        c.center(740, y - 9, 1, &label, if lit > 0.5 { INK } else { SOFT });
        if lit > 0.5 {
            c.oval(669, y, 4, 4, INK);
        }
        trail(c, (831, y), output, color, lit * arrive(phase, 0.34));
    }
    node(c, input.0, input.1, col, arrive(phase, 0.));
    node(c, output.0, output.1, SEA, arrive(phase, 0.45));
    for (j, (word, percent)) in options.into_iter().enumerate() {
        let y = 291 + 72 * j as i32;
        let v = arrive(phase, 0.49 + 0.025 * j as f32);
        let ink = if j == 0 { SEA } else { SOFT };
        c.text(984, y, 3, word, mix(SLATE, ink, (v * 256.) as i32));
        if v > 0.4 {
            c.right(1199, y, 3, &format!("{percent}%"), ink);
        }
        c.round(Rect(984, y + 33, 215, 11), 5, SLATE);
        let w = (v * percent as f32 * 2.15) as i32;
        if w > 1 {
            c.round(Rect(984, y + 33, w, 11), 5, [SEA, VIOLET, BLUE][j])
        }
    }
    frames(c, ["Token stream", "Route to experts", "Next token scores"]);
    [
        "The router picks two of eight experts per token. Watch the choice change as each new token enters the context.",
        "Only one of eight experts is active per token. Arithmetic falls, but all eight sets of weights remain available.",
        "Each token activates two routed experts and a shared expert. The shared path runs even when the routed experts change.",
    ][arch]
}

fn archives(c: &mut Canvas, t: f32, arch: usize) -> &'static str {
    for i in 0..6 {
        let p = arrive(t, i as f32 * 0.068);
        let x = 244 + 23 * i;
        let y = 296 + 8 * i - ((p * 14.) as i32);
        c.round(Rect(x + 5, y + 7, 143, 157), 8, DEEP);
        c.round(
            Rect(x, y, 143, 157),
            8,
            mix(0x7799ba, 0xfff4de, ((i + 2) * 35).min(256)),
        );
        if i == 5 {
            c.text(x + 14, y + 13, 1, "2005  /  CITY", INK)
        } else {
            c.rect(x + 9, y + 20, 93, 4, 0x7396a7)
        }
        for j in 0..7 {
            c.rect(x + 14, y + 42 + 13 * j, 105 - (j * i * 7) % 53, 5, 0x7396a7)
        }
        if i == 5 {
            c.round(Rect(x + 10, y + 63, 120, 23), 5, AMBER);
            c.text(x + 16, y + 64, 2, "East bridge", INK)
        }
    }
    for i in 0..5 {
        let x = 576 + i * 55;
        let y = 398 + (25. * (i as f32 * 1.1).cos()) as i32;
        let q = arrive(t, 0.17 + 0.07 * i as f32);
        if i < 4 {
            let yy = 398 + (25. * ((i + 1) as f32 * 1.1).cos()) as i32;
            trail(c, (x, y), (x + 55, yy), SEA, q);
        }
        if arch != 1 {
            let k = (x, 299);
            let v = if arch == 2 && i != 3 { 0. } else { q };
            trail(c, k, (x, y - 13), VIOLET, v);
            c.round(
                Rect(x - 19, 275, 38, 42),
                7,
                mix(SLATE, VIOLET, (v * 254.) as i32),
            );
        }
        node(c, x, y, SEA, q);
    }
    c.center(
        685,
        474,
        2,
        ["State + attention", "Compact state", "Lookup by key"][arch],
        SOFT,
    );
    trail(c, (806, 386), (934, 386), BLUE, arrive(t, 0.52));
    c.round(Rect(926, 278, 281, 201), 16, SLATE);
    c.text(950, 299, 0, "ARCHIVE QUERY", BLUE);
    c.text(950, 338, 4, "Which crossing", PAPER);
    c.text(950, 365, 4, "opened in 2005?", PAPER);
    let p = arrive(t, 0.63);
    c.round(
        Rect(946, 415, 236, 43),
        12,
        mix(0x163551, SEA, (p * 255.) as i32),
    );
    c.center(
        1064,
        423,
        4,
        if p > 0.62 {
            "East bridge"
        } else {
            "Reading..."
        },
        if p > 0.62 { INK } else { PAPER },
    );
    frames(c, ["Long document", "Working memory", "Retrieve a detail"]);
    [
        "A hybrid reader mixes a running state with attention to selected text. Check the answer against the source.",
        "A state space model updates a compact state as each passage arrives. A long archive can hide a detail it did not preserve.",
        "The reader looks up passages in a memory bank. Compare the answer with the retrieved text and check if another page contradicts it.",
    ][arch]
}

fn research(c: &mut Canvas, t: f32, arch: usize) -> &'static str {
    // The lower request follows the denial. Keep both calls visible so the
    // final paused frame still explains why the agent changed its plan.
    let denied = t >= 0.22;
    let retry = t >= 0.32;
    let received = t >= 0.73;
    let drafted = t >= 0.84;
    c.text(236, 263, 1, "QUESTION", BLUE);
    c.text(339, 258, 5, "How many trips did the survey record?", PAPER);
    let arrow = |c: &mut Canvas, from: i32, to: i32, y, color, start, end| {
        let v = ease(start, end, t);
        trail(c, (from, y), (to, y), color, v);
        for dy in [-6, 6] {
            let x = to - 8 * (to - from).signum();
            c.stroke(x, y + dy, to, y, 3, shade(0x33536e, color, v));
        }
    };
    let request = |c: &mut Canvas, y, name: &str, result: &str, color| {
        c.round(Rect(236, y, 293, 77), 12, SLATE);
        c.round(Rect(251, y + 14, 39, 49), 5, 0xd3e9ef);
        for k in 0..4 {
            c.rect(259, y + 24 + k * 8, 22 - 2 * (k % 3), 3, 0x457089);
        }
        c.text(308, y + 11, 4, name, PAPER);
        c.text(308, y + 42, 3, result, color);
    };
    arrow(c, 529, 606, 327, BLUE, 0., 0.11);
    arrow(c, 606, 529, 361, PEACH, 0.13, 0.22);
    request(
        c,
        305,
        "Private trip logs",
        if denied {
            "Access denied"
        } else {
            "Request to read"
        },
        if denied { PEACH } else { BLUE },
    );
    let blocked = ease(0.10, 0.14, t);
    c.round(Rect(607, 305, 236, 77), 12, shade(SLATE, 0x583747, blocked));
    c.oval(639, 344, 18, 18, shade(INK, PEACH, blocked));
    for dy in [-6, 6] {
        c.stroke(633, 344 - dy, 645, 344 + dy, 4, INK);
    }
    c.text(671, 316, 3, "Library rule", PAPER);
    c.text(671, 347, 2, "No private data", SOFT);

    if denied {
        let y = lerp(384, 416, ease(0.22, 0.32, t));
        c.stroke(270, 383, 270, y, 3, AMBER);
        for dx in [-6, 6] {
            c.stroke(270 + dx, y - 6, 270, y, 3, AMBER);
        }
        c.text(308, 389, 2, "Try a public source", AMBER);
    }
    if retry {
        arrow(c, 529, 606, 441, BLUE, 0.32, 0.42);
        arrow(c, 606, 529, 475, SEA, 0.64, 0.73);
        request(
            c,
            420,
            "Public survey",
            if received {
                "2,140 trips on page 4"
            } else {
                "Request to read"
            },
            if received { SEA } else { BLUE },
        );
        let checks: &[(&str, f32)] = match arch {
            0 => &[("Human approval", 0.49)],
            1 => &[("Model review", 0.42), ("Human approval", 0.54)],
            _ => &[("Sandbox rule", 0.49)],
        };
        for (i, &(name, start)) in checks.iter().enumerate() {
            let y = if checks.len() == 1 {
                458
            } else {
                435 + i as i32 * 47
            };
            let v = ease(start, start + 0.10, t);
            c.round(Rect(607, y - 21, 236, 43), 12, shade(SLATE, 0x175454, v));
            badge(c, (639, y), SEA, v);
            c.text(671, y - 11, 3, name, PAPER);
        }
        arrow(
            c,
            843,
            928,
            if arch == 1 { 482 } else { 458 },
            SEA,
            0.73,
            0.84,
        );
    }
    c.round(Rect(929, 268, 280, 229), 13, 0xf7f1de);
    c.text(952, 288, 4, "Travel report", INK);
    c.rect(952, 323, 234, 2, 0xcac7b4);
    if drafted {
        c.text(952, 345, 3, "The survey recorded", INK);
        c.text(952, 376, 6, "2,140 trips.", MINT);
        c.text(952, 437, 0, "SOURCE", MUTED);
        c.text(952, 458, 3, "Public survey, p. 4", INK);
    } else {
        c.text(
            952,
            346,
            3,
            if received {
                "Writing draft..."
            } else {
                "Waiting for a source"
            },
            MUTED,
        );
        for i in 0..4 {
            c.round(Rect(952, 391 + 20 * i, 229 - (i * 23) % 55, 7), 3, 0xd9d6c6);
        }
    }
    frames(c, ["Agent requests", "Access checks", "Cited draft"]);
    [
        "After the library refuses access, the agent asks a person to approve a different source. Check the draft against it.",
        "A second model screens the new request before a person decides. The library still enforces its own rules.",
        "The agent can read the public survey within its sandbox. The library still blocks private logs. Check the citation in the draft.",
    ][arch]
}

#[test]
fn a_denied_call_changes_the_source_before_the_agent_drafts() {
    let mut c = Canvas::new(W, H);
    for arch in 0..3 {
        let plan = Plan {
            kind: 10,
            arch,
            ..Plan::default()
        };
        // Seek through the example, hold the final reduced-motion frame,
        // then rewind to check that the answer disappears again.
        for (time, stage) in [
            (0., 0),
            (0.20, 1),
            (0.40, 2),
            (0.60, 3),
            (0.87, 4),
            (0.20, 1),
        ] {
            c.labels.clear();
            render(&mut c, plan, time);
            let has = |text: &str| c.labels.iter().any(|(_, s)| s == text);
            assert_eq!(has("Access denied"), stage >= 1);
            assert_eq!(has("Public survey"), stage >= 2);
            assert_eq!(has("Model review"), stage >= 2 && arch == 1);
            assert_eq!(has("Human approval"), stage >= 2 && arch != 2);
            assert_eq!(has("Sandbox rule"), stage >= 2 && arch == 2);
            assert_eq!(has("2,140 trips on page 4"), stage >= 3);
            assert_eq!(has("2,140 trips."), stage >= 4);
            assert_eq!(has("Public survey, p. 4"), stage >= 4);
        }
    }
}

fn revisions(c: &mut Canvas, t: f32) -> &'static str {
    c.text(222, 256, 0, "FICTIONAL TRIAL    /    UNSEEN EXAMPLES", SOFT);
    let results = [[4, 6], [6, 2], [5, 6]];
    for (j, counts) in results.into_iter().enumerate() {
        let x = 238 + 349 * j as i32;
        let clock = t * 3.25 - j as f32;
        let a = smoothstep(clock * 1.8);
        let b = smoothstep((clock - 0.42) * 2.);
        let col = if j == 1 { PEACH } else { SEA };
        let panel = mix(SLATE, DEEP, (a * 100.) as i32);
        c.round(Rect(x + 3, 306, 270, 188), 16, DEEP);
        c.round(
            Rect(x, 302, 270, 188),
            16,
            mix(SLATE, col, (b * 135.) as i32),
        );
        c.round(Rect(x + 2, 304, 266, 184), 15, panel);
        c.text(x + 20, 314, 4, &format!("Revision {}", j + 1), PAPER);
        for (k, label) in ["Accuracy", "Reliability"].into_iter().enumerate() {
            let y = 358 + 60 * k as i32;
            let v = if k == 0 { a } else { b };
            let ink = if k == 0 { BLUE } else { col };
            let n = counts[k];
            let amount = v * n as f32;
            c.text(x + 20, y, 2, label, SOFT);
            c.right(
                x + 249,
                y,
                2,
                &format!("{} / 6", amount.floor() as i32),
                ink,
            );
            for i in 0..6 {
                let left = x + 20 + i * 39;
                c.round(Rect(left, y + 27, 34, 14), 4, SLATE);
                let width = (34. * (amount - i as f32).clamp(0., 1.)) as i32;
                if width > 0 {
                    c.round(Rect(left, y + 27, width, 14), 4, ink);
                }
            }
        }
        if j < 2 {
            trail(
                c,
                (x + 270, 397),
                (x + 349, 397),
                col,
                smoothstep((clock - 0.78) * 4.),
            )
        }
        let (label, ink) = if clock < 0. {
            ("Pending", SOFT)
        } else if b < 0.98 {
            ("Testing", BLUE)
        } else if j == 1 {
            ("Roll back", PEACH)
        } else {
            ("Retain", SEA)
        };
        c.center(x + 135, 510, 4, label, ink);
    }
    "Revision 2 solves more tasks but fails reliability checks. Roll it back and try a safer change. Test each proposal on fresh examples."
}
fn transfer(c: &mut Canvas, t: f32) -> &'static str {
    c.text(222, 258, 0, "FICTIONAL TRIAL    /    TRANSFER", SOFT);
    for i in 0..3 {
        let dx = 385 + i * 332;
        let color = [BLUE, AMBER, SEA][i as usize];
        let clock = (t * 3.16 - i as f32).clamp(0., 1.);
        let progress = (clock / 0.92).min(1.);
        let top = 315;
        c.round(Rect(dx - 116, top - 13, 232, 190), 17, SLATE);
        let n = if i == 0 { 8 } else { 6 };
        let at = |j: i32| -> Point {
            let a = j as f32 * TAU / n as f32;
            if i == 2 {
                (dx - 60 + (j % 3) * 60, top + 28 + j / 3 * 97)
            } else {
                (
                    dx + (77. * a.sin()) as i32,
                    top + 79 - (67. * a.cos()) as i32,
                )
            }
        };
        let route = |step: i32| {
            let j = step % n;
            at(if i == 2 {
                [0, 1, 2, 5, 4, 3][j as usize]
            } else {
                j
            })
        };
        let visited = progress * n as f32;
        for j in 0..n {
            segment(
                c,
                route(j),
                route(j + 1),
                color,
                (visited - j as f32).clamp(0., 1.),
            );
        }
        for j in 0..n {
            let (x, y) = route(j);
            node(
                c,
                x,
                y,
                color,
                (visited - j as f32 + progress).clamp(0., 1.),
            );
        }
        if progress > 0. && progress < 1. {
            let j = visited.floor() as i32;
            let (a, b) = (route(j), route(j + 1));
            let (x, y) = (
                lerp(a.0, b.0, visited.fract()),
                lerp(a.1, b.1, visited.fract()),
            );
            c.oval(x, y, 10, 10, color);
            c.oval(x, y, 6, 6, PAPER);
        }
        if i < 2 {
            trail(
                c,
                (dx + 116, 396),
                (dx + 216, 396),
                color,
                smoothstep((clock - 0.78) * 4.6),
            );
        }
    }
    frames(c, ["Learn a loop", "Change the shape", "Test on a new map"]);
    "A rule learned in one setting may apply to an unfamiliar task. Solving this example alone would tell us very little about general intelligence."
}
fn segment(c: &mut Canvas, a: Point, b: Point, col: Color, v: f32) {
    c.stroke(a.0, a.1, b.0, b.1, 3, 0x5c7792);
    c.stroke(a.0, a.1, lerp(a.0, b.0, v), lerp(a.1, b.1, v), 4, col);
}
fn council(c: &mut Canvas, t: f32, arch: usize) -> &'static str {
    c.text(
        222,
        258,
        0,
        "FICTIONAL TRIAL    /    INDEPENDENT EVIDENCE",
        SOFT,
    );
    for j in 0..3 {
        let a = j as f32 * TAU / 3. + t * 2.;
        let col = [VIOLET, BLUE, SEA][j];
        let at = |q: f32| {
            let z = (q.sin() * a.cos() * 0.42 + q.cos() * a.sin()) * 92.;
            let w = (q.sin() * a.sin() * 0.42 - q.cos() * a.cos()) * 92.;
            (376 + z as i32, 397 + w as i32)
        };
        for i in 0..84 {
            let r = i as f32 * TAU / 84.;
            segment(c, at(r), at(r + TAU / 84.), col, 1.);
        }
        let (x, y) = at(t * TAU * 2.);
        node(c, x, y, col, 1.);
    }
    c.oval(376, 397, 19, 19, AMBER);
    c.oval(372, 393, 9, 9, 0xffefbe);
    for (j, (s, col)) in [
        ("Reproduce", SEA),
        ("Check limits", BLUE),
        ("Audit trail", VIOLET),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 320 + j as i32 * 79;
        let v = arrive(t, 0.16 + j as f32 * 0.13);
        trail(c, (477, 395), (609, y), col, v);
        c.round(Rect(606, y - 30, 237, 60), 15, SLATE);
        c.text(626, y - 11, 3, s, PAPER);
        badge(c, (806, y), col, v);
        trail(
            c,
            (845, y),
            (969, 395),
            col,
            arrive(t, 0.48 + j as f32 * 0.08),
        );
    }
    let q = arrive(t, 0.72);
    c.round(
        Rect(955, 337, 228, 122),
        21,
        mix(SLATE, 0x276d69, (q * 245.) as i32),
    );
    c.center(
        1069,
        356,
        2,
        if arch == 1 {
            "External panel"
        } else {
            "Council review"
        },
        SOFT,
    );
    c.center(
        1069,
        403,
        5,
        if q > 0.75 {
            "Ready for vote"
        } else {
            "Collecting..."
        },
        PAPER,
    );
    frames(c, ["Model claim", "Independent tests", "Human decision"]);
    "When results exceed a reviewer's expertise, reproducible tests matter. The council and this ASI milestone belong to the game's fictional future."
}
