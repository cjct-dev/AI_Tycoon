//! Compare one decision at a time. Pointing at a budget previews its itemized
//! bill and the effect of a possible compute change, without touching the draft.
use super::*;

fn choice(c: &mut Canvas, r: Rect, picked: bool, over: bool) {
    let (fill, edge) = if picked {
        (SELECTED, SKY)
    } else if over {
        (0xe8f6f4, MINT)
    } else {
        (INSET, INSET)
    };
    c.panel(r, fill, edge);
    let x = r.0 + 21;
    let y = r.1 + r.3 / 2;
    c.oval(x, y, 10, 10, if picked { SKY } else { BORDER });
    if picked {
        check(c, x, y, PAPER);
    } else {
        c.oval(x, y, 8, 8, PAPER);
    }
}

fn cost_line(c: &mut Canvas, y: i32, title: &str, cost: i32) {
    c.text(939, y, 3, title, MUTED);
    c.right(1246, y, 2, &money(cost), NAVY);
}

fn ledger(c: &mut Canvas, p: Plan, quote: &Forecast, fit: Placement, preview: bool, grant: bool) {
    let b = &BRIEFS[p.kind];
    c.round(Rect(919, 241, 350, 323), 14, INSET);
    c.text(
        939,
        258,
        0,
        if preview { "PREVIEW" } else { "YOUR PLAN" },
        if preview { MINT } else { SKY },
    );
    c.text(
        939,
        282,
        5,
        &format!("{}   /   {}", data(p), duration(p)),
        NAVY,
    );
    if !fit.fits() {
        c.text(939, 333, 4, "Too large for training", RED);
        c.text(939, 373, 3, "Required per GPU", MUTED);
        c.right(1246, 373, 2, &mb(fit.per_device), RED);
        c.text(939, 407, 3, "Available per GPU", MUTED);
        c.right(1246, 407, 2, &mb(fit.available), NAVY);
        c.paragraph(
            Rect(939, 455, 308, 84),
            3,
            "All four plans need the same peak memory. Change the model or add GPU memory first.",
            MUTED,
        );
        return;
    }

    let source = if b.safety > 0 && !quote.can_pass {
        "Private report"
    } else if b.safety > 0 {
        "If approved"
    } else if grant && quote.can_pass {
        "License + grant"
    } else {
        "License"
    };
    cost_line(c, 324, source, quote.offer);
    let tools = quote.setup - p.cost();
    let setup = if tools > 0 {
        format!("Setup incl. {} tools", money(tools))
    } else {
        "Setup".into()
    };
    c.fit(939, 358, 203, 3, &setup, MUTED);
    c.right(1246, 358, 2, &money(-quote.setup), NAVY);
    cost_line(
        c,
        392,
        if quote.rescue.is_some() {
            "Checks incl. audit"
        } else if b.safety > 0 {
            "Checks"
        } else {
            "Paid review"
        },
        -quote.checks,
    );
    cost_line(c, 426, "Lab bills", -quote.bills);
    c.rect(939, 464, 306, 1, BORDER);
    c.text(939, 479, 4, "Net from start", NAVY);
    c.right(
        1246,
        477,
        5,
        &delta(quote.net()),
        if quote.net() < 0 { RED } else { MINT },
    );
    c.fit(
        939,
        521,
        311,
        1,
        &format!(
            "Fitting takes {} of {} days",
            quote.fitting_days, quote.days
        ),
        MUTED,
    );
}

impl App {
    fn comparison_header(&self, c: &mut Canvas, detail: &str, instruction: &str) {
        let p = self.plan;
        let b = &BRIEFS[p.kind];
        job(c, p.kind, 168, 147, 65);
        c.text(247, 151, 5, b.title, NAVY);
        c.fit(247, 182, 580, 2, detail, MUTED);
        let target = if b.safety > 0 {
            format!("Score {}    /    Assurance {}", b.target, b.safety)
        } else {
            format!("Target score {}", b.target)
        };
        c.right(
            1266,
            153,
            4,
            &format!("{target}    /    Due day {}", self.g.due(p)),
            NAVY,
        );
        if let Some(reason) = self.g.lock(p.kind) {
            c.right(1266, 183, 2, &format!("Preview    /    {reason}"), GOLD);
        } else {
            c.right(1266, 183, 2, instruction, SKY);
        }
    }

    // A trial can reach the approval threshold on some review paths. Its
    // final score and assurance still depend on decisions made during play.
    fn comparison_cells(
        &self,
        c: &mut Canvas,
        p: Plan,
        q: &Forecast,
        y: i32,
        [score, date, cash, net]: [i32; 4],
    ) {
        let trial = BRIEFS[p.kind].safety > 0;
        let start = self.g.quality(p);
        let finish = self.g.day + q.days;
        let late = finish > self.g.due(p);
        let short = q.reserve > i64::from(self.g.cash);
        let sub = y + 28;
        if trial {
            c.text(score, y, 4, &format!("Score {start}"), NAVY);
            c.fit(
                score,
                sub,
                130,
                1,
                &format!("Assurance {}", self.g.assurance(p)),
                MUTED,
            );
        } else {
            c.text(
                score,
                y,
                4,
                &format!("Score {}", q.score),
                if q.can_pass { MINT } else { RED },
            );
            c.text(score, sub, 1, &format!("Starts at {start}"), MUTED);
        }
        c.fit(
            date,
            y,
            119,
            4,
            &format!("Day {finish}"),
            if late { RED } else { NAVY },
        );
        c.fit(date, sub, 119, 1, &format!("{} days", q.days), MUTED);
        c.fit(cash, y, 138, 4, &reserve(q), if short { RED } else { NAVY });
        c.fit(
            cash,
            sub,
            138,
            1,
            &format!("Setup {}", money(q.setup)),
            MUTED,
        );
        c.fit(
            net,
            y,
            125,
            4,
            &delta(q.net()),
            if q.net() < 0 { RED } else { NAVY },
        );
        let (notice, ink) = if q.rescue.is_some() {
            ("Needs audit", GOLD)
        } else if !q.can_pass && trial {
            ("Report only", RED)
        } else if !q.can_pass {
            ("Below target", RED)
        } else if short {
            ("Short of cash", RED)
        } else if late {
            ("Late license", GOLD)
        } else if q.short_days > 0 {
            ("API shortfall", GOLD)
        } else if trial {
            ("If approved", MINT)
        } else {
            ("On time", MUTED)
        };
        c.fit(net, sub, 125, 1, notice, ink);
    }

    pub(in crate::ui) fn compare_plans(&mut self, c: &mut Canvas) {
        let p = self.plan;
        let fit = self.g.training_fit(&p);
        let blocked = !fit.fits();
        let trial = BRIEFS[p.kind].safety > 0;
        self.project_link(
            c,
            Rect(599, 78, 282, 41),
            &format!("Memory    {} x {}", fit.shards, mb(fit.per_device)),
            Memory,
            if blocked { RED } else { SKY },
        );
        self.comparison_header(
            c,
            &format!("{}    /    {}", p.design().name, p.training().name),
            "Select a row to use that plan",
        );
        c.fit(172, 212, 1094, 3, p.training_hint(), MUTED);

        let columns = if blocked {
            ["Data / time", "At start", "Review", "Setup", "Change"]
        } else if trial {
            [
                "Data / time",
                "At start",
                "Finish",
                "Cash needed",
                "Net from start",
            ]
        } else {
            [
                "Data / time",
                "Paid review",
                "Finish",
                "Cash needed",
                "Net from start",
            ]
        };
        for (x, label) in [208, 335, 475, 599, 747].into_iter().zip(columns) {
            c.text(x, 246, 2, label, MUTED);
        }
        let mut details = None;
        for (j, (curated, deep)) in [(false, false), (false, true), (true, false), (true, true)]
            .into_iter()
            .enumerate()
        {
            let candidate = Plan { curated, deep, ..p };
            let y = 270 + j as i32 * 75;
            let r = Rect(170, y, 732, 69);
            let selected = candidate == p;
            let hover = self.hit(r, ChoosePlan(curated, deep));
            choice(c, r, selected, hover);
            let q = self.g.forecast(candidate);
            let top = y + 9;
            let sub = y + 37;
            c.text(
                208,
                top,
                4,
                data(candidate),
                if selected { SKY } else { NAVY },
            );
            c.text(208, sub, 1, duration(candidate), MUTED);
            chevron(c, 883, y + 34, if hover { MINT } else { MUTED });
            if blocked {
                c.text(
                    335,
                    top,
                    4,
                    &format!("Score {}", self.g.quality(candidate)),
                    NAVY,
                );
                if trial {
                    c.fit(
                        335,
                        sub,
                        130,
                        1,
                        &format!("Assurance {}", self.g.assurance(candidate)),
                        MUTED,
                    );
                }
                let review = match (q.can_pass, trial) {
                    (true, _) if q.rescue.is_some() => "With audit",
                    (true, _) => "Can pass",
                    (false, true) => "Report only",
                    _ => "Falls short",
                };
                c.fit(
                    475,
                    top,
                    115,
                    4,
                    review,
                    if q.can_pass { MINT } else { RED },
                );
                if !trial {
                    c.text(475, sub, 1, &format!("Score {}", q.score), MUTED);
                }
                c.fit(
                    599,
                    top,
                    138,
                    4,
                    &money(q.setup),
                    if q.setup > self.g.cash { RED } else { NAVY },
                );
                c.fit(747, top, 125, 4, &delta(q.setup - self.g.setup(p)), NAVY);
                c.text(747, sub, 1, "vs your setup", MUTED);
            } else {
                self.comparison_cells(c, candidate, &q, top, [335, 475, 599, 747]);
            }
            if hover || selected && details.is_none() {
                details = Some((candidate, q));
            }
        }
        let Some((active, q)) = details else { return };
        ledger(
            c,
            active,
            &q,
            fit,
            active != p,
            p.kind == 3 && !self.g.passed(3),
        );
        let note = if blocked {
            "The setup price excludes checks. Unlock enough memory to see dates and earnings."
        } else if trial {
            "Budgets cover reviews and required audits. The fee assumes approval at the target. Failed trials pay for a private report."
        } else if p.kind == 3 && !self.g.passed(3) {
            "A passing license includes the $7,000 grant. Estimates include a paid review, with no optional audit or incidents."
        } else {
            "Estimates assume a full model, a paid review and no incidents or optional audit. Missing the target cuts the fee."
        };
        if trial && !blocked && self.g.lock(active.kind).is_none() {
            self.approval_compare(c, active, &q);
        } else {
            c.fit(173, 579, 1092, 2, note, MUTED);
        }
        if !blocked && !self.g.apis.is_empty() {
            self.compare_reserve(c, active, &q);
        } else if blocked {
            self.button(
                c,
                Rect(173, 640, 263, 44),
                "Check GPU memory",
                Show(Memory),
                SKY,
            );
        } else {
            c.fit(173, 617, 1089, 3, if self.g.run.is_some() {
                "Lab bills include every active project. Adding forecasts counts those bills twice."
            } else {
                "Cash needed covers setup, checks and lab bills until release."
            }, MUTED);
            c.text(
                173,
                671,
                3,
                "Choosing a plan is free. You only pay when you start the run.",
                NAVY,
            );
        }
        self.button(
            c,
            Rect(1029, 657, 238, 49),
            "Back to project",
            Show(Projects),
            MINT,
        );
    }

    /// Show the benefit of preparing without giving away the council votes.
    fn approval_compare(&mut self, c: &mut Canvas, p: Plan, quote: &Forecast) {
        let g = &self.g;
        let now = g.trial_paths(p, None);
        let count = format!("{} of {} review paths can pass", now.count, now.total);
        if let Some(audit) = quote.rescue {
            let text = format!(
                "{count} with an audit. Budget includes {} and a {} audit at release.",
                audit.review,
                money(audit.fee)
            );
            c.fit(173, 578, 1092, 2, &text, NAVY);
            return;
        }
        let better = [1, 3]
            .into_iter()
            .map(|role| (role, g.trial_paths(p, Some(role))))
            .filter(|(_, future)| future.count > now.count || future.fees < now.fees)
            .min_by_key(|(_, f)| (f.fees, std::cmp::Reverse(f.count)));
        if let Some((role, after)) = better {
            let name = frontier_lab::assignments::project(role).unwrap().name;
            let fees = now.fees.unwrap_or(0) - after.fees.unwrap_or(0);
            let benefit = if fees > 0 {
                format!(", saves up to {} in checks", money(fees))
            } else {
                String::new()
            };
            let time = g
                .team
                .iter()
                .filter_map(|p| p.side_project_days(role))
                .min()
                .map_or_else(|| "need rank 3".to_owned(), |d| format!("from {d}d"));
            let text = format!(
                "{count}. {name} gives {} of {}{benefit}.",
                after.count, after.total
            );
            c.fit(173, 578, 818, 2, &text, NAVY);
            self.button(
                c,
                Rect(1029, 565, 238, 34),
                &format!("Staff prep   /   {time}"),
                Show(SideProjects),
                BOX,
            );
        } else {
            let terms = now.fees.map_or_else(
                || "Change the plan or improve the team.".to_owned(),
                |v| {
                    format!(
                        "Checks from {}. Budget assumes all reviews are funded.",
                        money(v)
                    )
                },
            );
            c.fit(173, 578, 1092, 2, &format!("{count}. {terms}"), NAVY);
        }
    }

    fn compare_reserve(&mut self, c: &mut Canvas, p: Plan, q: &Forecast) {
        let mut alternate = self.g.clone();
        alternate.priority = !self.g.priority;
        let proposal = alternate.forecast(p);
        let due = self.g.due(p);
        c.fit(173, 608, 830, 1, "Training reserve affects all runs. API sales reduce the cash needed and are separate from net.", MUTED);
        let unchanged = q.days == proposal.days
            && q.reserve == proposal.reserve
            && q.short_days == 0
            && proposal.short_days == 0;
        if unchanged {
            c.text(
                173,
                656,
                3,
                "Both reserves serve all requests and give this plan the same finish date.",
                NAVY,
            );
        } else {
            for (j, (title, lab, quote)) in [("Now", &self.g, q), ("Switch", &alternate, &proposal)]
                .into_iter()
                .enumerate()
            {
                let y = 636 + j as i32 * 39;
                c.round(
                    Rect(169, y, 835, 35),
                    9,
                    if j == 0 { SELECTED } else { INSET },
                );
                c.fit(
                    180,
                    y + 7,
                    157,
                    2,
                    &format!(
                        "{title}   /   {}",
                        if lab.priority { "Half" } else { "Minimum" }
                    ),
                    NAVY,
                );
                let finish = lab.day + quote.days;
                let days = quote.short_days;
                let miss = money(quote.missed_sales.min(i64::from(i32::MAX)) as i32);
                c.fit(
                    346,
                    y + 7,
                    120,
                    2,
                    &format!("Day {finish}"),
                    if finish > due { RED } else { NAVY },
                );
                c.fit(
                    470,
                    y + 7,
                    208,
                    2,
                    &format!("Cash needed  {}", reserve(quote)),
                    if quote.reserve > i64::from(lab.cash) {
                        RED
                    } else {
                        SKY
                    },
                );
                let consequence = if days == 0 {
                    "All requests served".to_owned()
                } else {
                    format!("{days}d short   /   {miss} API sales lost")
                };
                c.fit(
                    690,
                    y + 7,
                    305,
                    2,
                    &consequence,
                    if days > 0 { GOLD } else { MINT },
                );
            }
        }
        self.button(
            c,
            Rect(1029, 604, 238, 42),
            if self.g.priority {
                "Use minimum"
            } else {
                "Reserve half"
            },
            Priority,
            BOX,
        );
    }

    pub(in crate::ui) fn training(&mut self, c: &mut Canvas) {
        let p = self.plan;
        let trial = BRIEFS[p.kind].safety > 0;
        let baseline = Plan { recipe: 0, ..p };
        self.comparison_header(
            c,
            &format!(
                "{}    /    {} data    /    {} run",
                p.design().name,
                data(p),
                duration(p)
            ),
            "Choose a method for this draft",
        );
        let fits: Vec<_> = (0..p.recipes().len())
            .map(|recipe| self.g.training_fit(&Plan { recipe, ..p }))
            .collect();
        let common = fits.iter().all(|fit| *fit == fits[0]);
        let blocked = fits.iter().all(|fit| !fit.fits());
        let score_label = if trial || blocked {
            "At start"
        } else {
            "Paid review"
        };
        for (x, label) in [
            (212, "Method"),
            (706, score_label),
            (846, if blocked { "Setup" } else { "Finish" }),
            (972, if blocked { "Training" } else { "Cash needed" }),
            (1124, if blocked { "" } else { "Net from start" }),
        ] {
            c.text(x, 221, 2, label, MUTED);
        }
        for (recipe, method) in p.recipes().iter().enumerate() {
            let candidate = Plan { recipe, ..p };
            let fit = fits[recipe];
            let y = 248 + recipe as i32 * 115;
            let r = Rect(170, y, 1099, 105);
            let selected = p.recipe == recipe;
            let over = self.hit(r, Method(recipe));
            choice(c, r, selected, over);
            c.text(
                212,
                y + 10,
                4,
                method.name,
                if selected { SKY } else { NAVY },
            );
            c.fit(212, y + 40, 475, 3, method.desc, NAVY);
            let mut effect = method.effects.to_owned();
            if recipe > 0 {
                let score = self.g.quality(candidate) - self.g.quality(baseline);
                if score != 0 {
                    effect.push_str(&format!(", {score:+} starting score"));
                }
                if trial {
                    let assurance = self.g.assurance(candidate) - self.g.assurance(baseline);
                    if assurance != 0 {
                        effect.push_str(&format!(", {assurance:+} assurance"));
                    }
                }
            }
            c.fit(212, y + 72, 475, 1, &effect, MUTED);
            if fit.fits() {
                let q = self.g.forecast(candidate);
                self.comparison_cells(
                    c,
                    candidate,
                    &q,
                    y + if common { 26 } else { 12 },
                    [706, 846, 972, 1124],
                );
            } else if blocked {
                let top = y + if common { 26 } else { 12 };
                c.text(
                    706,
                    top,
                    4,
                    &format!("Score {}", self.g.quality(candidate)),
                    NAVY,
                );
                if trial {
                    c.text(
                        706,
                        top + 28,
                        1,
                        &format!("Assurance {}", self.g.assurance(candidate)),
                        MUTED,
                    );
                }
                c.text(846, top, 4, &money(self.g.setup(candidate)), NAVY);
                c.text(972, top, 3, "Needs more GPU memory", GOLD);
            } else {
                c.text(706, y + 12, 4, "Training blocked", RED);
                c.text(
                    706,
                    y + 40,
                    1,
                    &format!(
                        "Setup {}    /    Starting score {}",
                        money(self.g.setup(candidate)),
                        self.g.quality(candidate)
                    ),
                    MUTED,
                );
            }
            if !common {
                memory_summary(c, 706, y + 72, fit);
            }
        }
        if common {
            memory_summary(c, 173, 598, fits[0]);
        }
        c.fit(173, 628, 1094, 1, if blocked {
            "Each method needs more memory. Change design or upgrade your hardware to see a complete forecast."
        } else if trial {
            "Changes compare with Full tuning. Starting scores are capped at 99. Approval depends on review and audit decisions."
        } else {
            "Changes compare with Full tuning. Scores cap at 99. Estimates assume a paid review and a full model."
        }, MUTED);
        c.text(173, 672, 3, "No charge until you start the run.", NAVY);
        self.button(
            c,
            Rect(882, 656, 384, 50),
            &format!("Use {}", p.training().name),
            Show(Projects),
            MINT,
        );
    }
}

fn memory_summary(c: &mut Canvas, x: i32, y: i32, fit: Placement) {
    let (speed, ink) = if !fit.fits() {
        (format!("{} available per GPU", mb(fit.available)), RED)
    } else {
        (
            format!("{}% speed", fit.speed),
            if fit.speed < 100 { GOLD } else { MUTED },
        )
    };
    c.fit(
        x,
        y,
        544,
        1,
        &format!(
            "Peak memory    {} per GPU on {} GPU{}    /    {speed}",
            mb(fit.per_device),
            fit.shards,
            if fit.shards == 1 { "" } else { "s" }
        ),
        ink,
    );
}
