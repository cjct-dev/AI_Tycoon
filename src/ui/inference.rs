//! Compare individual switches or combined settings with today's deployment.
//! The preview runs against a clone, including price and shared capacity.
use super::*;
use frontier_lab::serving::{InferenceStats, OPTIMIZATIONS, PRICE_NAMES};

/// A point on the graph contains only settings validated by the ordinary
/// controls. Discarding one cannot undo a tick, a sale or another service.
pub(super) struct Trial {
    kind: usize,
    mask: u8,
    price: usize,
    compact: bool,
    score: i32,
    stats: InferenceStats,
}

impl Trial {
    pub(super) fn capture(lab: &Game, slot: usize) -> Self {
        let api = &lab.apis[slot];
        Self {
            kind: api.kind,
            mask: lab.inference[api.kind],
            price: api.price,
            compact: api.compact,
            score: api.score,
            stats: lab.inference_stats(slot).unwrap(),
        }
    }

    pub(super) fn apply(&self, lab: &mut Game, slot: usize) -> bool {
        let Some(api) = lab.apis.get_mut(slot).filter(|a| a.kind == self.kind) else {
            return false;
        };
        api.price = self.price;
        api.compact = self.compact;
        api.score = self.score;
        lab.inference[self.kind] = self.mask;
        true
    }
}

fn resource_rows(
    current: &Game,
    preview: &Game,
    slot: usize,
) -> [(&'static str, String, String, bool); 2] {
    let [old, new] = [current, preview].map(|g| g.inference_fit(&g.apis[slot]).per_device);
    let [before, after] = [current, preview].map(Game::income);
    [
        (
            "VRAM per GPU",
            super::memory::mb(old),
            super::memory::mb(new),
            new < old,
        ),
        (
            "All API revenue",
            format!("{}/d", money(before)),
            format!("{}/d", money(after)),
            after > before,
        ),
    ]
}

impl App {
    fn switches(&mut self, c: &mut Canvas, lab: &Game, slot: usize, trial: bool) -> Option<usize> {
        let api = lab.apis.get(slot)?;
        let kind = api.kind;
        job(c, kind, 168, 147, 68);
        c.text(247, 152, 5, BRIEFS[kind].title, NAVY);
        c.fit(
            247,
            194,
            441,
            1,
            &format!(
                "Score {}    /    {}    /    {}",
                if trial && self.g.apis[slot].score != api.score {
                    format!("{} to {}", self.g.apis[slot].score, api.score)
                } else {
                    api.score.to_string()
                },
                if api.compact {
                    "Quantized"
                } else {
                    "Full precision"
                },
                if lab.library.public(kind).is_some() {
                    "Open source (-15% API revenue)"
                } else {
                    "Private weights"
                }
            ),
            MUTED,
        );
        if trial {
            self.button(
                c,
                Rect(170, 219, 266, 35),
                &format!("Price    /    {}   >", PRICE_NAMES[api.price]),
                TrialPrice,
                if self.g.apis[slot].price == api.price {
                    BOX
                } else {
                    LILAC
                },
            );
            self.button(
                c,
                Rect(444, 219, 270, 35),
                if api.compact {
                    "Precision    /    8-bit   >"
                } else if !lab.tech[6] {
                    "8-bit    /    Locked"
                } else {
                    "Precision    /    Full   >"
                },
                TrialPrecision,
                if self.g.apis[slot].compact == api.compact {
                    BOX
                } else {
                    LILAC
                },
            );
            self.button(
                c,
                Rect(550, 155, 164, 34),
                "Reset to live",
                Show(TestSetup(slot)),
                BOX,
            );
        } else {
            self.button(
                c,
                Rect(547, 155, 169, 34),
                "Model size   >",
                Show(ApiMemory(slot)),
                BOX,
            );
        }
        c.rect(732, 157, 1, 553, BORDER);
        let mut hovering = None;
        for (j, tech) in OPTIMIZATIONS.iter().enumerate() {
            let y = if trial {
                260 + j as i32 * 56
            } else {
                223 + j as i32 * 60
            };
            let r = Rect(170, y, 544, if trial { 51 } else { 54 });
            let on = lab.optimization_enabled(slot, j);
            let reason = lab.optimization_lock(slot, j);
            let over = self.hit(
                r,
                if trial {
                    TrialSwitch(j)
                } else {
                    Optimization(slot, j)
                },
            );
            if over {
                hovering = Some(j)
            }
            let color = if reason.is_some() {
                MUTED
            } else if on {
                MINT
            } else {
                SKY
            };
            let fill = if on {
                0xddf5ec
            } else if over {
                0xe0ecfb
            } else {
                INSET
            };
            c.panel(r, fill, if over { color } else { fill });
            c.text(
                188,
                y + 4,
                2,
                TECH[tech.tech].name,
                if on { MINT } else { NAVY },
            );
            c.fit(
                188,
                y + 26,
                394,
                1,
                reason.as_deref().unwrap_or(tech.effect),
                MUTED,
            );
            if reason.is_some() {
                c.right(693, y + 17, 0, "LOCKED", MUTED)
            } else {
                c.right(631, y + 17, 0, if on { "ON" } else { "OFF" }, color);
                c.round(
                    Rect(642, y + 15, 51, 25),
                    14,
                    if on { MINT } else { 0x92a6be },
                );
                c.oval(if on { 681 } else { 654 }, y + 27, 9, 9, PAPER)
            }
        }
        hovering
    }
    pub(super) fn tune(&mut self, c: &mut Canvas, slot: usize) {
        let Some(kind) = self.g.apis.get(slot).map(|a| a.kind) else {
            return;
        };
        let mut future = self.g.clone();
        let hovering = self.switches(c, &future, slot, false);
        self.button(
            c,
            Rect(751, 151, 204, 40),
            "Test combinations",
            Show(TestSetup(slot)),
            LILAC,
        );
        let g = &self.g;
        let mut can_preview = false;
        let mut detail = "Hover to preview one change. Click a switch to apply it now, or use Test combinations to try several changes before going live.";
        let mut heading = "Choose a setting";
        if let Some(j) = hovering {
            detail = OPTIMIZATIONS[j].description;
            heading = TECH[OPTIMIZATIONS[j].tech].name;
            can_preview = future.toggle_optimization(slot, j).is_ok();
        }
        let a = g.inference_stats(slot).unwrap();
        let b = future.inference_stats(slot).unwrap();
        let [vram, revenue] = resource_rows(g, &future, slot);
        let [spending, forecast] = [(g, a), (&future, b)].map(|(lab, stats)| {
            stats.value_percent * (100 + lab.client_bonus(&lab.apis[slot])) / 100
        });
        let (served, load) = (future.served(), future.load());
        c.right(1091, 164, 0, "NOW", MUTED);
        c.right(
            1252,
            164,
            0,
            if can_preview {
                "AFTER SWITCH"
            } else {
                "PREVIEW"
            },
            SKY,
        );
        for (j, (name, old, new, better)) in [
            (
                "Compute demand",
                format!("{} CU", a.load),
                format!("{} CU", b.load),
                b.load < a.load,
            ),
            vram,
            (
                "First response",
                format!("{} ms", a.first_ms),
                format!("{} ms", b.first_ms),
                b.first_ms < a.first_ms,
            ),
            (
                a.unit,
                a.rate.to_string(),
                b.rate.to_string(),
                b.rate > a.rate,
            ),
            (
                "Customer spending",
                format!("{spending}%"),
                format!("{forecast}%"),
                forecast > spending,
            ),
            (
                "Requests served",
                format!("{} / {} CU", g.served(), g.load()),
                format!("{served} / {load} CU"),
                served == load,
            ),
            revenue,
        ]
        .into_iter()
        .enumerate()
        {
            let y = 204 + j as i32 * 35;
            if j % 2 == 0 {
                c.round(Rect(750, y - 6, 518, 33), 10, INSET)
            }
            c.text(764, y, 2, name, NAVY);
            c.right(1091, y, 2, &old, MUTED);
            let col = if old == new {
                MUTED
            } else if better {
                MINT
            } else {
                GOLD
            };
            c.right(1252, y, 2, if can_preview { &new } else { "-" }, col)
        }
        c.round(Rect(750, 455, 518, 169), 14, INSET);
        c.text(768, 468, 4, heading, NAVY);
        c.wrap(768, 505, 476, 2, detail, MUTED);
        let (note, col) = if served < load {
            ("Overloaded. Revenue and reputation will fall.", RED)
        } else if g.pursuing_contract() && g.contract_ready() && !future.contract_ready() {
            ("This change stops contract progress.", GOLD)
        } else {
            ("Simulated speeds with enough capacity.", SKY)
        };
        c.text(768, 589, 2, note, col);
        let target = frontier_lab::benchmarks::benchmark(kind);
        let ready = future.benchmark_ready(slot);
        let would_miss = can_preview && !ready && g.benchmark_ready(slot);
        let title = if g.streaks[kind] == frontier_lab::benchmarks::STREAK {
            "Award earned"
        } else if ready {
            if can_preview {
                "Would qualify"
            } else {
                "On target"
            }
        } else if would_miss {
            "Would miss"
        } else {
            "Benchmark"
        };
        c.fit(
            758,
            626,
            505,
            1,
            &format!(
                "{title}    /    {} ms max    /    {}+ {}",
                target.latency, target.throughput, a.unit
            ),
            if ready {
                MINT
            } else if would_miss {
                GOLD
            } else {
                SKY
            },
        );
        self.button(
            c,
            Rect(751, 652, 250, 46),
            "Research upgrades",
            Show(InferenceTech),
            LILAC,
        );
        self.button(
            c,
            Rect(1017, 652, 251, 46),
            "Back to serving",
            Show(Serving),
            MINT,
        )
    }
}

impl App {
    pub(super) fn trial_lab(&self, slot: usize) -> Option<Game> {
        self.g.apis.get(slot)?;
        let mut draft = self.g.clone();
        if let Some(change) = self.trials.last()
            && !change.apply(&mut draft, slot)
        {
            return None;
        }
        Some(draft)
    }

    pub(super) fn plot_trial(&mut self, c: &mut Canvas, slot: usize) {
        let Some(draft) = self.trial_lab(slot) else {
            return;
        };
        self.switches(c, &draft, slot, true);
        let g = &self.g;
        let kind = g.apis[slot].kind;
        let live = g.inference_stats(slot).unwrap();
        let trial = draft.inference_stats(slot).unwrap();
        let [vram, revenue] = resource_rows(g, &draft, slot);
        let changed = g.inference[kind] != draft.inference[kind]
            || g.apis[slot].compact != draft.apis[slot].compact
            || g.apis[slot].price != draft.apis[slot].price;
        let target = frontier_lab::benchmarks::benchmark(kind);
        let speed_ok = target.fast_enough(trial);
        let active = g.pursuing_contract() && g.challenge().0 == kind;
        let (speed_required, cap) = if active {
            use frontier_lab::contracts::Requirement::*;
            match g.contract_requirement() {
                Performance(limit) => (true, limit),
                LoadLimit(limit) => (false, Some(limit)),
                _ => (false, None),
            }
        } else {
            (false, None)
        };
        let (delay, output) = (target.latency, target.throughput);
        c.text(
            754,
            154,
            4,
            if speed_required {
                "Contract speeds"
            } else {
                "Award speeds"
            },
            NAVY,
        );
        c.right(
            1264,
            156,
            2,
            &format!("{delay} ms max    /    {output}+ {}", trial.unit),
            MINT,
        );
        speed_chart(c, live, trial, &self.trials, delay, output);
        c.text(765, 420, 0, "PERFORMANCE", MUTED);
        c.right(1087, 420, 0, "LIVE", SKY);
        c.right(1251, 420, 0, "TRIAL", LILAC);
        let compute = cap.map_or_else(
            || "Compute demand".to_string(),
            |n| format!("Compute ({n} CU max)"),
        );
        for (j, (label, old, new, good)) in [
            (
                "First response",
                format!("{} ms", live.first_ms),
                format!("{} ms", trial.first_ms),
                trial.first_ms <= delay,
            ),
            (
                live.unit,
                live.rate.to_string(),
                trial.rate.to_string(),
                trial.rate >= output,
            ),
            (
                compute.as_str(),
                format!("{} CU", live.load),
                format!("{} CU", trial.load),
                cap.map_or(trial.load <= live.load, |n| trial.load <= n),
            ),
            vram,
            revenue,
        ]
        .into_iter()
        .enumerate()
        {
            let y = 446 + j as i32 * 27;
            if j % 2 == 0 {
                c.round(Rect(750, y - 3, 518, 26), 8, INSET);
            }
            c.text(765, y, 2, label, NAVY);
            c.right(1087, y, 2, &old, MUTED);
            c.right(
                1251,
                y,
                2,
                &new,
                if j > 1 && new == old {
                    NAVY
                } else if good {
                    MINT
                } else {
                    GOLD
                },
            );
        }
        let (served, load) = (draft.served(), draft.load());
        let (note, ink) = if served < load {
            (
                format!("Overloaded. Serving {served} of {load} CU across all APIs."),
                RED,
            )
        } else if g.contract_out_of_time() && g.challenge().0 == kind {
            (
                "Too few days left. Tuning still affects API sales.".into(),
                GOLD,
            )
        } else if let Some(advice) = draft.performance_barrier(&draft.apis[slot]) {
            (advice, GOLD)
        } else if let Some(n) = cap
            && trial.load > n
        {
            (
                format!("Limit {n} CU. Try batching or a lighter deployment."),
                GOLD,
            )
        } else if active && draft.contract_ready() {
            let note = if speed_required {
                "Both speeds met. This setup qualifies for the contract."
            } else if !speed_ok {
                "Contract qualifies today. Award speeds are optional."
            } else if draft.benchmark_ready(slot) {
                "Qualifies for the contract and the speed award today."
            } else {
                "Contract qualifies. Check the other award requirements."
            };
            (note.into(), MINT)
        } else if g.pursuing_contract() && g.contract_ready() && !draft.contract_ready() {
            ("This setup would stop contract progress.".into(), GOLD)
        } else if active {
            (
                format!("Contract    /    {}", draft.contract_status()),
                GOLD,
            )
        } else if draft.benchmark_ready(slot) {
            (
                "Both speed targets met. This setup qualifies today.".into(),
                MINT,
            )
        } else if speed_ok {
            (
                "Both speeds met. Check the other award requirements.".into(),
                MINT,
            )
        } else {
            (
                "Aim for the green area. Less delay, more output.".into(),
                SKY,
            )
        };
        c.fit(754, 584, 508, 2, &note, ink);
        c.fit(
            754,
            612,
            508,
            1,
            "Price, precision and switches stay in preview until you apply.",
            MUTED,
        );
        let has_steps = !self.trials.is_empty();
        for (r, label, action, enabled) in [
            (Rect(751, 650, 123, 48), "Undo", TrialUndo, has_steps),
            (
                Rect(884, 650, 153, 48),
                "Discard",
                Show(self.trial_back),
                true,
            ),
            (Rect(1047, 650, 220, 48), "Apply setup", TrialApply, changed),
        ] {
            if enabled {
                self.button(
                    c,
                    r,
                    label,
                    action,
                    if action == TrialApply {
                        if ink == GOLD || ink == RED {
                            GOLD
                        } else {
                            MINT
                        }
                    } else {
                        BOX
                    },
                );
            } else {
                c.round(r, 11, INSET);
                c.center(r.0 + r.2 / 2, r.1 + 12, 3, label, MUTED);
            }
        }
    }
}

// Plot only choices the player has tried. Other combinations stay undiscovered.
fn speed_chart(
    c: &mut Canvas,
    live: InferenceStats,
    trial: InferenceStats,
    history: &[Trial],
    delay: i32,
    output: i32,
) {
    const SUN: Color = 0xffcb74;
    const WATER: Color = 0x74ccff;
    const TEXT: Color = 0xcbdff6;
    const TARGET: Color = 0x55e8b3;
    c.round(Rect(750, 187, 518, 222), 14, NAVY);
    c.oval(772, 208, 5, 5, WATER);
    c.text(785, 199, 1, "Live", PAPER);
    c.round(Rect(855, 203, 10, 10), 2, SUN);
    c.text(872, 199, 1, "Trial", PAPER);
    c.oval(944, 208, 3, 3, 0x9fafd0);
    c.text(955, 199, 1, "Past trials", TEXT);
    c.right(1250, 199, 1, "Target at top left", TARGET);
    let (l, t, r, b) = (814, 237, 1244, 361);
    let mut xmax = live.first_ms.max(delay);
    let mut ymax = live.rate.max(output);
    for point in history {
        let v = point.stats;
        xmax = xmax.max(v.first_ms);
        ymax = ymax.max(v.rate);
    }
    xmax += xmax / 5 + 1;
    ymax += ymax / 4 + 1;
    let x = |ms: i32| l + ms * (r - l) / xmax;
    let y = |rate: i32| b - rate * (b - t) / ymax;
    let (tx, ty) = (x(delay), y(output));
    c.rect(l, t, tx - l, ty - t, 0x185552);
    for i in 0..5 {
        let gy = t + i * (b - t) / 4;
        let gx = l + i * (r - l) / 4;
        c.rect(l, gy, r - l, 1, 0x385473);
        c.rect(gx, t, 1, b - t, 0x385473);
    }
    c.rect(l, t, 1, b - t, 0x9bb0ce);
    c.rect(l, b, r - l, 1, 0x9bb0ce);
    for xx in (l..r).step_by(8) {
        c.rect(xx, ty, 4, 2, TARGET);
    }
    for yy in (t..b).step_by(8) {
        c.rect(tx, yy, 2, 4, TARGET);
    }
    c.right(l - 9, t - 9, 0, &ymax.to_string(), TEXT);
    c.right(l - 9, ty - 9, 0, &output.to_string(), TARGET);
    if b - ty > 16 {
        c.right(l - 9, b - 9, 0, "0", TEXT);
    }
    if tx - l > 42 {
        c.text(l - 4, b + 6, 0, "0", TEXT);
    }
    c.center(tx, b + 6, 0, &format!("{delay} ms"), TARGET);
    c.right(r + 5, b + 6, 0, &format!("{xmax} ms"), TEXT);
    c.center((l + r) / 2, 388, 0, "Time to first response", TEXT);
    for point in history {
        let p = point.stats;
        c.oval(x(p.first_ms), y(p.rate), 4, 4, 0x9fafd0);
    }
    c.oval(x(live.first_ms), y(live.rate), 10, 10, NAVY);
    c.oval(x(live.first_ms), y(live.rate), 9, 9, WATER);
    let (u, v) = (x(trial.first_ms), y(trial.rate));
    c.round(Rect(u - 6, v - 6, 13, 13), 3, NAVY);
    c.round(Rect(u - 5, v - 5, 11, 11), 2, SUN);
}
