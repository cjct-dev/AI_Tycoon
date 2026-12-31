//! Small animated schematics. Each path has purpose-built stage names,
//! operator illustrations and a design-specific takeaway.
use super::*;
use std::f32::consts::TAU;

#[derive(Clone, Copy)]
enum Op {
    Input,
    Tokens,
    Vision,
    Sound,
    Tree,
    Pruned,
    Table,
    Linear,
    Sum,
    Attention,
    Grouped,
    ExpertBank(usize),
    Pair,
    Revision,
    SearchTree(bool),
    Full,
    Local,
    Conv,
    Project,
    Search,
    Mixer,
    Router,
    Gate,
    Check,
    Memory,
    Denoise,
    Image,
    Reply,
}

type Map = ([(&'static str, Op); 4], &'static str);

fn map(p: Plan) -> Map {
    use Op::*;
    let a = p.arch;
    match p.kind {
        0 => (
            [
                ("Email", Input),
                ("Word features", Tokens),
                ("Weighted sum", Sum),
                ("Spam probability", Linear),
            ],
            "The weights turn counts into one score. A sigmoid maps it to a probability. Your threshold decides what to block.",
        ),
        1 => (
            [
                ("Past orders", Input),
                ("Tree prediction", Tree),
                ("Correct errors", Tree),
                ("Add estimates", Sum),
            ],
            "Each tree learns to correct earlier errors. Evaluate on a later time period to check whether the forecast holds up.",
        ),
        2 => (
            [
                ("Image", Image),
                ("Local patterns", Conv),
                [
                    ("Pool features", Mixer),
                    ("Small encoder", Project),
                    ("All patches", Full),
                ][a],
                ("Defect score", Linear),
            ],
            [
                "A filter moves across the image. Deeper layers can combine simple edges into a pattern such as a crack.",
                "A small encoder uses fewer features. It costs less to serve but may miss fine defects.",
                "Comparing patches across the whole image can reveal distant clues. Extra comparisons raise the compute cost.",
            ][a],
        ),
        3 => (
            [
                ("Audio", Sound),
                ("Time windows", Conv),
                [
                    ("Audio encoder", Mixer),
                    ("Stream chunks", Local),
                    ("Full context", Full),
                ][a],
                ("Decode words", Reply),
            ],
            [
                "Sound becomes time-frequency features. An encoder turns a sequence of windows into a sequence of token predictions.",
                "Streaming produces words as sound arrives. It has less future context to resolve a name or an ambiguous sound.",
                "Waiting for the whole utterance lets later sounds influence earlier words. The listener waits longer.",
            ][a],
        ),
        4..=6 => (
            [
                if p.kind == 6 {
                    ("Visual encoder", Vision)
                } else {
                    ("Token vectors", Tokens)
                },
                [
                    ("Self attention", Attention),
                    ("Shared KV heads", Grouped),
                    ("Long context", Memory),
                ][a],
                ("Feed-forward", Mixer),
                ("Next token", Reply),
            ],
            [
                "Attention combines information from earlier positions. A prediction head scores possible next tokens. Repeat to write a reply.",
                "Each pair of query heads shares one key and value head. This reduces the inference cache while retaining access to earlier tokens.",
                "Longer context keeps more of the request visible. Attention and the inference cache can put extra pressure on memory.",
            ][a],
        ),
        7 => (
            [
                ("Tokens", Tokens),
                ("Router", Router),
                [
                    ("Two of eight", ExpertBank(0)),
                    ("One of eight", ExpertBank(1)),
                    ("Plus one shared", ExpertBank(2)),
                ][a],
                ("Mix outputs", Sum),
            ],
            "A router picks some experts for each token. All expert weights need storage even when only a subset is computing.",
        ),
        8 => (
            [
                ("Orders", Input),
                ("Route features", Project),
                [
                    ("Policy tree", Tree),
                    ("Pruned policy", Pruned),
                    ("Route history", Attention),
                ][a],
                ("Dispatch", Gate),
            ],
            [
                "A tree branches on features such as queue length. A dispatcher can trace the route choice back to each split.",
                "Pruning removes branches to save time. Rare traffic patterns can get folded into a common case.",
                "A sequence policy learns from earlier stops as well as the current queue. Real travel time is the final test.",
            ][a],
        ),
        9 => (
            [
                ("Document", Tokens),
                [
                    ("Attention", Attention),
                    ("State update", Mixer),
                    ("Retrieve", Search),
                ][a],
                ("Working state", Memory),
                ("Readout", Reply),
            ],
            [
                "The hybrid combines direct attention with a state updated as tokens arrive. Each route has a different compute cost.",
                "A state-space layer carries a compact state forward. It can lose details that full attention would revisit.",
                "A memory bank retrieves earlier passages. It spends extra time looking up context instead of keeping every token active.",
            ][a],
        ),
        10 => (
            [
                ("Research goal", Input),
                ("Propose a call", Mixer),
                (p.design().name, [Gate, Pair, Router][a]),
                ("Observe result", Table),
            ],
            [
                "An external gate checks permission before a tool runs. Feed the observed result back to the planner before its next action.",
                "Each reviewer checks the proposed call. Both can miss the same error. The application still has to enforce permissions.",
                "One policy proposes the next tool and its inputs. Check the final state and keep access rules outside the model.",
            ][a],
        ),
        11 => (
            [
                ("Baseline", Memory),
                ("Proposed edit", Revision),
                (p.design().name, [Linear, Pair, Mixer][a]),
                ("Fresh replay", Check),
            ],
            [
                "Repeated selection can teach the proposer to exploit a fixed scorer. Reserve a fresh replay outside the loop.",
                "Compare independent critiques. Restore the old checkpoint if a gain disappears when someone else reruns the test.",
                "A proposer can rank its own changes cheaply. A separate replay tests whether the score improved outside its own ranking.",
            ][a],
        ),
        12 => (
            [
                ("New task", Input),
                ("Task features", Project),
                (p.design().name, [Router, Pair, Mixer][a]),
                ("Transfer test", Table),
            ],
            [
                "A specialist may solve the task if asked. A failed routing decision can hide that skill. Check both steps on new problems.",
                "Two solvers can interpret a task differently. Disagreement is useful when a reviewer can test which answer survives a new rule.",
                "Shared features can transfer between tasks. Check whether a gain on one domain displaced a skill in another.",
            ][a],
        ),
        13 => (
            [
                ("Hard question", Tokens),
                ("Search budget", SearchTree(a == 2)),
                (p.design().name, [Gate, Pair, Mixer][a]),
                ("Council report", Reply),
            ],
            [
                "Prune weak plans early to save compute. A poor early check may discard the only plan that would have worked.",
                "Buy two verification paths. Check whether both relied on the same evidence before treating agreement as corroboration.",
                "Spend the budget exploring one argument in depth. A longer explanation can still rest on a mistaken first step.",
            ][a],
        ),
        14 => (
            [
                ("Text", Tokens),
                ("Pronunciation", Mixer),
                [
                    ("Acoustic model", Project),
                    ("Chunk timing", Local),
                    ("Prosody", Full),
                ][a],
                ("Waveform", Sound),
            ],
            "An acoustic model predicts how the words should sound. A vocoder turns those features into the final waveform.",
        ),
        15 => (
            [
                ("Page", Image),
                ("Text regions", Vision),
                [
                    ("Layout reader", Mixer),
                    ("Line reader", Local),
                    ("Table parser", Table),
                ][a],
                ("Fields", Input),
            ],
            "Locating the characters is only half the task. Layout helps pair each amount with the right field.",
        ),
        16 => (
            [
                ("Query & docs", Input),
                [
                    ("Encoders", Mixer),
                    ("Short vectors", Project),
                    ("Encoders", Mixer),
                ][a],
                ("Nearest vectors", Search),
                if a == 2 {
                    ("Rerank pairs", Full)
                } else {
                    ("Top results", Reply)
                },
            ],
            if a == 2 {
                "After retrieving candidates, a second network reads each pair. Better ranking can cost more per request."
            } else {
                "Queries and passages are mapped to vectors. Nearby vectors give a shortlist to search, even when the words differ."
            },
        ),
        _ => (
            [
                ("Prompt", Tokens),
                if a == 2 {
                    ("Outline", Vision)
                } else {
                    ("Latent noise", Denoise)
                },
                if a == 1 {
                    ("Fewer steps", Project)
                } else {
                    ("Denoise", Mixer)
                },
                ("Decode image", Image),
            ],
            if a == 1 {
                "A few-step sampler keeps the trained network but calls it fewer times. It is faster and can lose fine detail."
            } else {
                "The model predicts how to denoise a compressed grid, repeatedly. A decoder expands the grid into a visible image."
            },
        ),
    }
}

fn segment(c: &mut Canvas, a: (i32, i32), b: (i32, i32), color: Color, progress: f32) {
    c.stroke(a.0, a.1, b.0, b.1, 2, 0x42617d);
    let v = progress.clamp(0., 1.);
    let x = a.0 + ((b.0 - a.0) as f32 * v) as i32;
    let y = a.1 + ((b.1 - a.1) as f32 * v) as i32;
    c.stroke(a.0, a.1, x, y, 2, color);
    c.oval(x, y, 4, 4, color);
}

fn operator(c: &mut Canvas, op: Op, x: i32, y: i32, col: Color, p: f32) {
    use Op::*;
    let q = (p * 1.25).min(1.);
    let fg = 0xf3fbff;
    match op {
        Input | Reply => {
            c.round(Rect(x - 66, y - 45, 132, 99), 12, 0x0c1f35);
            c.round(Rect(x - 69, y - 51, 132, 99), 11, 0x354e6c);
            for i in 0..5 {
                let w = ([77, 51, 92, 62, 32][i]
                    * ((5. * q - i as f32).clamp(0., 1.) * 10.) as i32
                    / 10)
                    .max(3);
                let h = y - 35 + 16 * i as i32;
                c.round(Rect(x - 54, h, 96, 7), 3, 0x263c58);
                c.round(Rect(x - 54, h, w, 7), 3, if i % 2 == 0 { col } else { fg });
            }
        }
        Table => {
            c.round(Rect(x - 77, y - 54, 154, 108), 8, 0x314d69);
            for row in 0..4 {
                let h = y - 47 + row * 24;
                for column in 0..3 {
                    let left = x - 70 + column * 48;
                    let lit = (4. * p - row as f32).clamp(0., 1.);
                    let fill = mix(
                        0x11283e,
                        if row == 0 { col } else { fg },
                        (lit * if row == 0 { 192. } else { 52. }) as i32,
                    );
                    c.round(Rect(left, h, 44, 20), 3, fill);
                    let bar = match (row + column) % 3 {
                        0 => 26,
                        1 => 32,
                        _ => 20,
                    };
                    c.round(
                        Rect(left + 6, h + 8, bar, 4),
                        2,
                        mix(
                            0x506882,
                            if row == 0 {
                                INK
                            } else if column == 2 {
                                col
                            } else {
                                fg
                            },
                            (256. * lit) as i32,
                        ),
                    );
                }
            }
            if p > 0. && p < 1. {
                let h = y - 48 + (96. * p) as i32;
                c.rect(x - 71, h, 142, 2, col);
                c.oval(x - 71, h, 3, 3, fg);
            }
        }
        Tree | Pruned | Gate | Check => {
            let root = (x, y - 45);
            for i in [-1, 1] {
                let middle = (x + i * 39, y - 4);
                if matches!(op, Pruned) && i == 1 {
                    let leaf = (x + 44, y + 10);
                    segment(c, root, leaf, 0x6986a4, 2. * p);
                    c.round(Rect(leaf.0 - 12, leaf.1 - 12, 24, 24), 7, 0x6986a4);
                    continue;
                }
                let selected = if i == -1 || matches!(op, Check) {
                    col
                } else {
                    0x526782
                };
                segment(c, root, middle, selected, 2. * p);
                for j in [-1, 1] {
                    let end = (x + i * 42 + j * 19, y + 42);
                    let tone = if j == i { selected } else { 0x526782 };
                    segment(c, middle, end, tone, 2. * p - 1.);
                    c.round(Rect(end.0 - 10, end.1 - 10, 20, 20), 6, tone);
                }
                c.oval(middle.0, middle.1, 12, 12, selected);
                c.oval(middle.0, middle.1, 5, 5, 0x203850);
            }
            c.oval(root.0, root.1, 11, 11, fg);
        }
        Conv | Vision | Denoise | Image | Attention | Full | Local => {
            for i in 0..7 {
                for j in 0..9 {
                    let a = (j + 11 * i + 7 * i * j) % 12;
                    let b = match op {
                        Full => {
                            if i == j {
                                229
                            } else {
                                a * 14 + 30
                            }
                        }
                        Attention => {
                            if j <= i {
                                if i == j { 229 } else { a * 14 + 30 }
                            } else {
                                0
                            }
                        }
                        Local => {
                            if j <= i && i - j < 2 {
                                231
                            } else {
                                0
                            }
                        }
                        Denoise => a * 19,
                        _ => {
                            if i >= 6 - (j - 3i32).abs().min(3) || i >= 5 - (j - 7i32).abs().min(2)
                            {
                                28
                            } else {
                                170
                            }
                        }
                    };
                    let mut cell = mix(0x304e6b, col, b);
                    if matches!(op, Image | Vision | Conv) && i < 3 && (6..=7).contains(&j) {
                        cell = AMBER
                    }
                    c.round(Rect(x - 71 + j * 16, y - 55 + i * 16, 13, 13), 3, cell);
                }
            }
            if matches!(op, Conv | Vision) {
                let left = x - 73 + (q * 94.) as i32;
                let top = y - 35 + ((q * TAU).cos() * 20.) as i32;
                for h in [0, 48] {
                    c.rect(left, top + h, 50, 2, fg);
                    c.rect(left + h, top, 2, 50, fg);
                }
            }
            if matches!(op, Attention | Local | Full) {
                c.rect(x - 75, y - 55 + (p * 6.) as i32 * 16, 151, 2, fg);
            }
        }
        Sound | Tokens | Memory => {
            let n = if matches!(op, Sound) { 19 } else { 9 };
            let w = 147 / n;
            for i in 0..n {
                let h = (13. + 31. * (0.76 * i as f32 + p * 5.).sin().abs()) as i32;
                let x1 = x - 72 + i * w;
                let color = if i as f32 / (n as f32) < p {
                    col
                } else {
                    0x4a6582
                };
                if matches!(op, Sound) {
                    c.round(Rect(x1, y - h, w - 2, 2 * h), 3, color)
                } else {
                    for j in 0..7 {
                        c.round(
                            Rect(x1, y - 52 + j * 15, w - 3, 12),
                            3,
                            if j * 15 < 2 * h { color } else { 0x324f69 },
                        );
                    }
                }
            }
        }
        Search => {
            for i in 0..44 {
                let (a, b) = (
                    (i * 23 + i * i * 13 + 4) % 151 - 71,
                    (i * 27 + i * i * 7 + 19) % 99 - 48,
                );
                let near = (a - 21) * (a - 21) + (b + 12) * (b + 12) < 1160;
                c.oval(x + a, y + b, 4, 4, if near { col } else { 0x55718e })
            }
            let radius = (68. - 35. * q) as i32;
            for j in 0..100 {
                let t = j as f32 * TAU / 100.;
                c.oval(
                    x + 21 + (t.sin() * radius as f32) as i32,
                    y - 12 + (t.cos() * radius as f32) as i32,
                    1,
                    1,
                    col,
                );
            }
            c.oval(x + 21, y - 12, 6, 6, fg);
        }
        Linear => {
            let pos = |j: i32| {
                (
                    x - 72 + j,
                    y + 42 - (84. / (1. + ((72 - j) as f32 / 12.).exp())) as i32,
                )
            };
            for j in 0..144 {
                let a = pos(j);
                let b = pos(j + 1);
                c.stroke(
                    a.0,
                    a.1,
                    b.0,
                    b.1,
                    3,
                    if (j as f32) < q * 144. { col } else { 0x4a6582 },
                );
            }
            let (dx, dy) = pos((q * 122.) as i32);
            c.oval(dx, dy, 7, 7, fg);
        }
        Pair => {
            let split = (x - 68, y);
            let join = (x + 65, y);
            for (i, label) in ["A", "B"].into_iter().enumerate() {
                let mid = y + i as i32 * 67 - 33;
                let ink = [col, BLUE][i];
                segment(c, split, (x - 25, mid), ink, q * 2.);
                segment(c, (x + 20, mid), join, ink, q * 2. - 1.);
                c.round(Rect(x - 27, mid - 21, 49, 43), 12, 0x0e2338);
                c.round(
                    Rect(x - 26, mid - 22, 47, 40),
                    11,
                    mix(0x446480, ink, (256. * (q * 2.).min(1.)) as i32),
                );
                c.center(x - 3, mid - 14, 4, label, INK);
            }
            c.oval(split.0, split.1, 8, 8, fg);
            c.oval(join.0, join.1, 18, 18, if q >= 0.96 { SEA } else { SOFT });
            c.center(join.0, y - 12, 4, "?", INK);
        }
        Revision => {
            // The prior checkpoint stays available throughout the comparison.
            let pos = |i: i32| {
                let angle = i as f32 / 72. * TAU - TAU / 4.;
                (
                    x + (angle.cos() * 65.).round() as i32,
                    y + (angle.sin() * 48.).round() as i32,
                )
            };
            for i in 0..72 {
                let (l, t) = pos(i);
                let (r, b) = pos(i + 1);
                let ink = if (i as f32) < q * 72. { col } else { 0x43607e };
                c.stroke(l, t, r, b, 3, ink);
            }
            for (i, label) in ["v1", "v2", "v3"].into_iter().enumerate() {
                let (xx, yy) = pos(i as i32 * 24);
                let ink = if i as f32 <= q * 3. { fg } else { SOFT };
                c.round(Rect(xx - 21, yy - 15, 42, 30), 9, ink);
                c.center(xx, yy - 10, 2, label, INK);
            }
            let (xx, yy) = pos((q * 72.) as i32);
            c.oval(xx, yy + 16, 5, 5, SEA);
        }
        SearchTree(deep) => {
            // The same seven nodes can buy breadth or depth.
            let point = |i: i32| {
                if deep {
                    (
                        x - 73 + i * 24,
                        y + [22, 0, 27, -1, -32, -2, -26][i as usize],
                    )
                } else {
                    let row = if i < 1 {
                        0
                    } else if i < 3 {
                        1
                    } else {
                        2
                    };
                    (
                        x - 62 + row * 62,
                        y + [0, -31, 31, -48, -16, 16, 48][i as usize],
                    )
                }
            };
            for i in 1..7 {
                let parent = if deep { i - 1 } else { (i - 1) / 2 };
                let ink = if i % 2 == 1 { col } else { SEA };
                segment(c, point(parent), point(i), ink, q * 6. - (i - 1) as f32);
            }
            for i in 0..7 {
                let (xx, yy) = point(i);
                let ink = if i as f32 <= q * 6. { col } else { 0x466788 };
                c.oval(xx, yy, 10, 10, ink);
                c.oval(xx, yy, 4, 4, INK);
            }
        }
        Grouped => {
            for group in 0..2 {
                let tint = [col, VIOLET][group as usize];
                let mid = y - 32 + group * 64;
                for lane in 0..2 {
                    let yy = mid - 14 + lane * 28;
                    segment(
                        c,
                        (x - 41, yy),
                        (x + 23, mid),
                        tint,
                        2. * q - lane as f32 * 0.4,
                    );
                    c.round(Rect(x - 78, yy - 11, 38, 23), 7, tint);
                    c.center(
                        x - 59,
                        yy - 8,
                        1,
                        &format!("Q{}", 1 + lane + 2 * group),
                        INK,
                    );
                }
                c.round(
                    Rect(x + 19, mid - 20, 61, 40),
                    10,
                    mix(0x38556f, tint, (240. * q) as i32),
                );
                c.center(x + 50, mid - 9, 2, "K / V", INK);
            }
        }
        ExpertBank(arch) => {
            for i in 0..8 {
                let (xx, yy) = (x - 62 + i % 4 * 41, y - 25 + i / 4 * 42);
                let active = i == 1 || (i == 6 && arch != 1);
                let ink = if active {
                    mix(0x345170, col, (250. * q) as i32)
                } else {
                    0x345170
                };
                c.round(Rect(xx - 16, yy - 16, 33, 33), 9, ink);
                c.center(
                    xx,
                    yy - 9,
                    2,
                    &(i + 1).to_string(),
                    if active && q > 0.5 { INK } else { fg },
                );
            }
            if arch == 2 {
                c.round(Rect(x - 73, y + 42, 146, 24), 8, AMBER);
                c.center(x, y + 45, 1, "Always active", INK);
            }
        }
        Sum | Mixer | Project | Router => {
            let rows = if matches!(op, Sum) {
                1
            } else if matches!(op, Project) {
                2
            } else {
                4
            };
            for i in 0..5 {
                let v = (x - 61, y - 46 + i * 23);
                for j in 0..rows {
                    let u = (x, y - (rows - 1) * 14 + j * 28);
                    let ink = if matches!(op, Router) && j != 1 && j != 3 {
                        0x435e7a
                    } else {
                        col
                    };
                    if j == (i + 1) % rows {
                        segment(c, v, u, ink, 2. * p);
                    } else {
                        c.stroke(v.0, v.1, u.0, u.1, 1, 0x3b5877);
                    }
                    if i == 0 {
                        segment(c, u, (x + 63, y), ink, 2. * p - 1.)
                    }
                    c.oval(u.0, u.1, 10, 10, ink);
                }
                c.oval(v.0, v.1, 7, 7, fg);
            }
            c.oval(x + 63, y, 12, 12, fg);
        }
    }
}

pub(super) fn render(c: &mut Canvas, plan: Plan, t: f32) -> &'static str {
    let (stages, description) = map(plan);
    c.text(218, 257, 0, "DATA FLOW", SOFT);
    c.right(1220, 257, 0, "SCHEMATIC", SOFT);
    for j in 0..3 {
        let x = 423 + 267 * j;
        let d = (t * 5. - j as f32 - 0.72).clamp(0., 1.);
        segment(c, (x, 402), (x + 57, 402), BLUE, d);
        c.stroke(x + 50, 395, x + 57, 402, 2, BLUE);
        c.stroke(x + 50, 409, x + 57, 402, 2, BLUE);
    }
    for (j, (label, op)) in stages.iter().enumerate() {
        let x = 320 + 267 * j as i32;
        let p = (t * 5.35 - j as f32).clamp(0., 1.);
        let col = [BLUE, VIOLET, AMBER, SEA][j];
        let ink = mix(0x375673, col, (p * 256.) as i32);
        c.round(Rect(x - 104, 303, 208, 198), 22, 0x0c192e);
        c.round(Rect(x - 104, 297, 208, 198), 22, ink);
        c.round(Rect(x - 102, 299, 204, 194), 21, 0x203853);
        c.round(Rect(x - 85, 316, 38, 23), 8, 0x334f70);
        c.center(x - 66, 319, 0, &format!("0{}", j + 1), PAPER);
        operator(c, *op, x, 414, ink, p);
        c.center(x, 520, 4, label, if p > 0.1 { PAPER } else { SOFT });
    }
    description
}
