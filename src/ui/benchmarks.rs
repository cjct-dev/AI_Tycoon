//! Optional client requests, independent of the main campaign. The list uses
//! the same chapters and job art as Projects so players can find a replay.
use super::*;
use frontier_lab::benchmarks::{SpeedPath, speed_path};
use frontier_lab::{
    benchmarks::{MAX_AGE, Offer, STREAK, benchmark, offer, prize},
    serving::{PRICE_NAMES, inference_unit},
};

fn offer_target(kind: usize) -> String {
    let b = benchmark(kind);
    let speed = format!("{}+ {}", b.throughput, inference_unit(kind));
    let wait = format!("{} ms max", b.latency);
    match offer(kind) {
        Offer::Volume => speed,
        Offer::Interactive => wait,
        Offer::Balanced => format!("{wait} and {speed}"),
    }
}

pub(super) fn offer_terms(kind: usize) -> String {
    let deal = offer(kind);
    format!(
        "{} +{}%    /    Score {}+    /    {}",
        PRICE_NAMES[deal.price()],
        deal.bonus(),
        BRIEFS[kind].target,
        offer_target(kind),
    )
}

impl App {
    pub(super) fn benchmarks(&mut self, c: &mut Canvas, kind: usize) {
        let page = chapter(kind);
        for (n, label) in CHAPTERS.iter().enumerate() {
            let first = ORDER[n * PAGE_SIZE];
            self.button(
                c,
                Rect(170 + n as i32 * 107, 158, 101, 38),
                label,
                Show(Benchmarks(if n == page { kind } else { first })),
                if n == page { NAVY } else { BOX },
            );
        }
        for (n, &id) in ORDER[page * PAGE_SIZE..(page + 1) * PAGE_SIZE]
            .iter()
            .enumerate()
        {
            let y = 209 + n as i32 * 65;
            let rect = Rect(170, y, 315, 59);
            let hover = self.hit(rect, Show(Benchmarks(id)));
            let selected = kind == id;
            c.panel(
                rect,
                if selected {
                    0xe5efff
                } else if hover {
                    BOX
                } else {
                    INSET
                },
                if selected {
                    SKY
                } else if hover {
                    MUTED
                } else {
                    INSET
                },
            );
            job(c, id, 174, y + 2, 54);
            c.fit(
                230,
                y + 6,
                225,
                4,
                BRIEFS[id].title,
                if selected { SKY } else { NAVY },
            );
            let days = self.g.streaks[id];
            let (text, color) = if days == STREAK {
                icon(c, 9, 443, y + 4, 33);
                ("Award earned".into(), MINT)
            } else if let Some(slot) = self.g.apis.iter().position(|a| a.kind == id) {
                let ready = self.g.benchmark_ready(slot);
                (
                    format!(
                        "{}    /    {days} of {STREAK} days",
                        if ready { "On target" } else { "Live API" }
                    ),
                    if ready { MINT } else { SKY },
                )
            } else if benchmark(id).open {
                ("Needs API and open edition".into(), LILAC)
            } else {
                ("Needs a live API".into(), MUTED)
            };
            c.fit(230, y + 32, 240, 1, &text, color);
        }
        let b = &BRIEFS[kind];
        let target = benchmark(kind);
        c.paragraph(Rect(174, 610, 307, 96), 2, target.request, MUTED);
        let slot = self.g.apis.iter().position(|a| a.kind == kind);
        let current = slot.and_then(|i| self.g.inference_stats(i));
        let api = slot.map(|i| &self.g.apis[i]);
        let unit = inference_unit(kind);
        let qualified = slot.is_some_and(|i| self.g.benchmark_ready(i));
        let days = self.g.streaks[kind];
        let won = days == STREAK;
        let unlocked = self.g.library.public(kind).is_some();
        c.text(523, 157, 6, b.title, NAVY);
        c.right(1264, 164, 4, b.client, SKY);
        let deal = offer(kind);
        let active = api.is_some_and(|a| self.g.client_bonus(a) > 0);
        let status = match api {
            None => "Host this model".to_string(),
            Some(a) if a.paying_days(&self.g) == 0 => "Refresh the deployment".to_string(),
            Some(a) if a.score < b.target => format!("Raise the score to {}+", b.target),
            Some(a) if a.price != deal.price() => {
                format!("Switch to {} in Serving", PRICE_NAMES[deal.price()])
            }
            Some(a) if !active => match speed_path(a.plan(), a.student, a.compact, true) {
                SpeedPath::Tune => "Tune for the speed target",
                SpeedPath::Quantize if a.score < b.target + 4 => "Need a higher score to quantize",
                SpeedPath::Quantize => "Quantize to reach this speed",
                SpeedPath::Distill => "A student model is needed",
                SpeedPath::OtherDesign => "Requires a different design",
            }
            .to_string(),
            Some(_) => "Earning bonus on served calls".to_string(),
        };
        let accent = if active { MINT } else { SKY };
        c.round(Rect(523, 198, 746, 60), 12, mix(PAPER, accent, 22));
        c.text(539, 204, 4, "Daily client offer", accent);
        c.right(1251, 205, 2, &status, accent);
        c.fit(539, 232, 498, 2, &offer_terms(kind), NAVY);
        let term = self.g.paying_term(kind);
        let duration = api.map_or_else(
            || format!("{term} paying days at launch"),
            |a| format!("{} paying days left, {term} if new", a.paying_days(&self.g)),
        );
        c.right(1252, 232, 1, &duration, NAVY);
        for (i, (label, goal, now, meets)) in [
            (
                "First response",
                format!("At most {} ms", target.latency),
                current.map(|s| format!("{} ms", s.first_ms)),
                current.is_some_and(|s| s.first_ms <= target.latency),
            ),
            (
                "Throughput",
                format!("At least {} {unit}", target.throughput),
                current.map(|s| format!("{} {unit}", s.rate)),
                current.is_some_and(|s| s.rate >= target.throughput),
            ),
            (
                "Model score",
                format!("At least {}", b.target),
                api.map(|a| a.score.to_string()),
                api.is_some_and(|a| a.score >= b.target),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let x = 523 + i as i32 * 252;
            c.round(Rect(x, 268, 240, 98), 14, INSET);
            c.text(x + 16, 276, 2, label, MUTED);
            c.fit(
                x + 16,
                301,
                212,
                5,
                now.as_deref().unwrap_or("No API"),
                if meets {
                    MINT
                } else if now.is_none() {
                    NAVY
                } else {
                    GOLD
                },
            );
            c.text(x + 16, 338, 1, &goal, NAVY);
        }
        c.text(
            524,
            377,
            2,
            "One-time award    /    Meet all three targets and these checks for five days in a row.",
            NAVY,
        );
        let age = api.map_or_else(
            || "No live deployment".to_string(),
            |a| format!("{} days old", a.age),
        );
        let age_limit = MAX_AGE.min(term);
        let checks = [
            (
                format!("{age}    /    Must be under {age_limit} days old"),
                api.is_some_and(|a| a.age < age_limit),
            ),
            (
                format!(
                    "Meet demand across all APIs    /    {} of {} CU served",
                    self.g.served(),
                    self.g.load()
                ),
                self.g.served() == self.g.load() && api.is_some(),
            ),
            (
                String::from(if unlocked {
                    "Open edition available in your model library"
                } else {
                    "Share one approved version of this project as open source"
                }),
                unlocked,
            ),
        ];
        for (i, (message, met)) in checks
            .into_iter()
            .take(if target.open { 3 } else { 2 })
            .enumerate()
        {
            let y = 402 + i as i32 * 24;
            c.oval(534, y + 11, 8, 8, if met { MINT } else { BORDER });
            if met {
                c.stroke(530, y + 10, 533, y + 13, 2, PAPER);
                c.stroke(533, y + 13, 538, y + 7, 2, PAPER);
            }
            c.text(555, y, 2, &message, if met { MINT } else { NAVY });
        }

        let too_old = !won && api.is_some_and(|a| age_limit - a.age < i32::from(STREAK - days));
        let status = if won {
            "Completed"
        } else if too_old {
            "Refresh needed"
        } else if qualified {
            "On target"
        } else {
            "Working toward target"
        };
        let color = if too_old {
            GOLD
        } else if qualified || won {
            MINT
        } else {
            SKY
        };
        c.text(
            524,
            478,
            4,
            &format!("{status}     /     {days} of {STREAK} days"),
            color,
        );
        c.right(
            1266,
            478,
            4,
            &format!(
                "{}  {}  +  1 RP  +  3 reputation",
                if won { "Earned" } else { "Prize" },
                money(prize(kind))
            ),
            MINT,
        );
        c.progress(Rect(524, 511, 742, 13), days as f32 / STREAK as f32, color);
        c.round(Rect(523, 543, 746, 87), 12, INSET);
        icon(c, 12, 535, 553, 65);
        let design = api.map(|a| speed_path(a.plan(), a.student, a.compact, false));
        let hint = if won {
            "This award is yours to keep. Changing or retiring the API now will leave the prize intact."
        } else if design == Some(SpeedPath::Distill) {
            "This design needs a distilled student to reach both award speeds. Choose a student during a new run, or switch designs."
        } else if design == Some(SpeedPath::Quantize) {
            if api.is_some_and(|a| a.score < b.target + 4) {
                "Both speed targets need a smaller model. Train a student or earn at least four points above target before quantizing."
            } else {
                "The current weights cannot hit both award speeds. Quantization costs 4 score. You can also train a smaller student."
            }
        } else if design == Some(SpeedPath::OtherDesign) {
            "Switch to a different design to reach both speed targets."
        } else if too_old {
            "This version is too old to complete five qualifying days. Train and host a new version to start fresh."
        } else if qualified {
            "All targets met today! Return to the lab and run the clock. Watch the age of the API and available compute."
        } else {
            target.hint
        };
        c.paragraph(Rect(612, 560, 635, 58), 2, hint, MUTED);
        self.button(
            c,
            Rect(523, 651, 222, 47),
            "Model library",
            Show(Library(page)),
            BOX,
        );
        self.button(
            c,
            Rect(756, 651, 226, 47),
            "Research",
            Show(InferenceTech),
            LILAC,
        );
        let (label, action) = if let Some(i) = slot {
            ("Tune API", Show(Inference(i)))
        } else if self.g.run.is_some() {
            ("View current run", Show(Report))
        } else {
            ("View project", Repeat(kind))
        };
        self.button(c, Rect(993, 651, 276, 47), label, action, MINT);
    }
}
