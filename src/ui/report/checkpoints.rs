//! Review and distillation choices stay in the same two columns.
//! Status refers to approval after the remaining checks. Score changes
//! are immediate, and the ordinary license estimates exclude optional audits.
use super::*;
use frontier_lab::benchmarks::{SpeedPath, speed_path};

fn comparison(
    c: &mut Canvas,
    x: i32,
    title: &str,
    state: (&str, Color),
    rows: [(&str, String, Color); 3],
    hover: bool,
) {
    c.panel(
        Rect(x, 440, 310, 263),
        if hover { SELECTED } else { INSET },
        if hover { SKY } else { INSET },
    );
    c.fit(x + 15, 455, 278, 4, title, NAVY);
    c.fit(x + 15, 486, 278, 2, state.0, state.1);
    for (j, (label, amount, ink)) in rows.into_iter().enumerate() {
        let y = 523 + j as i32 * 33;
        c.text(x + 15, y, 2, label, MUTED);
        c.right(x + 293, y, 2, &amount, ink);
    }
}

fn change(current: i32, next: i32, target: i32) -> (String, Color) {
    let diff = next - current;
    let value = if diff == 0 {
        format!("{next} / {target}")
    } else {
        format!("{next} / {target}   ({diff:+})")
    };
    (value, if diff < 0 { RED } else { NAVY })
}

fn trial_preview(c: &mut Canvas, r: &Run, g: &Game, cost: i32) {
    let audit = if r.audit_required() {
        r.audit_cost()
    } else {
        0
    };
    let later = r.checks_left() - audit - r.review_cost();
    let balance = g.cash - cost - later - audit;
    preview(
        c,
        "Review budget",
        [
            ("This choice", money(-cost), NAVY),
            ("All later reviews", money(-later), NAVY),
            ("Mandatory audit", money(-audit), NAVY),
            ("Cash after those fees", money(balance), amount_ink(balance)),
        ],
        "Assumes every later review is funded at today's rate. Bills, API income and optional audits are separate.",
    );
}

impl App {
    /// In the fictional trials show the immediate consequences first.
    /// The player can ask the team to trace every later review on demand.
    fn outcome_toggle(&mut self, c: &mut Canvas, r: &Run) -> (bool, i32) {
        if self.g.won || !(11..=13).contains(&r.plan.kind) {
            return (false, 633);
        }
        self.button(
            c,
            Rect(633, 399, 174, 33),
            if self.explain_approval {
                "Hide outcomes"
            } else {
                "Show outcomes"
            },
            ExplainApproval,
            BOX,
        );
        (!self.explain_approval, 820)
    }

    pub(super) fn review_options(&mut self, c: &mut Canvas, r: &Run) -> bool {
        let (hidden, caption_x) = self.outcome_toggle(c, r);
        let b = r.brief();
        let (text, paid, free) = r.review_text();
        let trial = b.safety > 0;
        let paths = self.g.review_outcomes().unwrap();
        let contract = self.g.contract_targets(r.plan);
        let target = contract.and_then(|t| t.for_model(r.student));
        let service = target.and_then(|n| self.g.review_for_score(n));
        c.fit(633, 161, 426, 0, &b.client.to_uppercase(), SKY);
        c.fit(633, 190, 449, 6, r.review_title(), NAVY);
        self.button(
            c,
            Rect(1097, 173, 166, 39),
            if r.plan.kind == 0 {
                "Try the cutoff"
            } else {
                "Try in Academy"
            },
            Show(Guide),
            BOX,
        );
        c.paragraph(Rect(633, 245, 626, 80), 4, text, NAVY);

        let (help, ink) = if !paths[0] && !paths[1] {
            if trial {
                ("Neither choice can win approval. A private report recovers 90% of setup and check fees.".into(),GOLD)
            } else {
                ("Neither choice can reach the target. A lower fee still applies if you sell this version.".into(),GOLD)
            }
        } else if let Some(n) = target {
            let note = match service.unwrap() {
                [true, true] => "Both choices can still qualify.",
                [true, false] => "Only the free option can reach that score.",
                [false, true] => "Only the paid option can reach that score.",
                [false, false] => "Both choices miss it. A regular sale is still possible.",
            };
            (
                format!("The service contract needs {n}+ before deployment. {note}"),
                if service == Some([true, true]) {
                    SKY
                } else {
                    GOLD
                },
            )
        } else if contract.is_some() {
            ("This model cannot qualify for the service contract. You can still pursue a regular release.".into(),GOLD)
        } else if hidden && paths[0] != paths[1] {
            ("One route falls short. Weigh both targets. The final audit adds 5 score and 12 assurance.".into(), GOLD)
        } else if trial && paths[0] != paths[1] {
            let who = if paths[0] { "free" } else { "paid" };
            (
                format!(
                    "Only the {who} option can lead to approval. Both score and assurance must reach their targets."
                ),
                GOLD,
            )
        } else if trial && r.audit_required() {
            ("The final audit can add 5 score and 12 assurance. Both targets must be met after the audit.".into(),MUTED)
        } else if trial {
            ("Approval needs both targets. Giving the agent more freedom can make its decisions harder to check.".into(),MUTED)
        } else if r.plan.overfit_gap() > 0 {
            ("Validation loss rose. Restore the earlier checkpoint for free or fund another review.".into(),MUTED)
        } else if r.plan.kind == 0 {
            ("A higher cutoff can rescue receipts and let some junk through. Try it on validation mail before using the test set.".into(),MUTED)
        } else {
            ("Missing the target reduces payment. Compare the finish day with the deadline before you commit.".into(),MUTED)
        };
        c.paragraph(Rect(633, 334, 626, 64), 3, &help, ink);

        let launch = launch_by(&self.g, r);
        let mut note_ink = SKY;
        let mut note = if trial {
            let day = self.g.timing(r).finish;
            let (date, _) = finish(day, r.due);
            if day > r.due {
                note_ink = GOLD;
            }
            if let Some(last) = launch {
                if day > last {
                    note_ink = GOLD;
                }
                format!("Est. {date}    /    Host by day {last} for this contract")
            } else if r.audit_required() {
                format!(
                    "Est. {date}    /    Later fees include {} audit",
                    money(r.audit_cost())
                )
            } else {
                format!("Est. {date} before optional audits")
            }
        } else if let Some(last) = launch {
            format!("Host by day {last}. Estimates exclude optional audits.")
        } else {
            "License net after review and bills, before any extra audit.".into()
        };
        if r.discount > 0 && launch.is_none() {
            note.push_str(&format!("    /    {}% off reviews", r.discount));
        }
        c.fit(caption_x, 406, 1260 - caption_x, 2, &note, note_ink);

        let estimates = [false, true].map(|pay| self.g.review_projection(pay));
        let mut previewing = false;
        for (j, (name, fund)) in [(free, false), (paid, true)].into_iter().enumerate() {
            let x = START + j as i32 * 324;
            let hover = Rect(x, 440, 310, 263).has(self.mouse);
            let (score, assurance) = r.reviewed_scores(fund);
            let (points, ink) = change(r.score(), score, b.target);
            let cost = if fund { r.review_cost() } else { 0 };
            let title = if fund {
                format!("Pay {}", money(cost))
            } else {
                "Free review".into()
            };
            let score_row = ("Score", points, ink);
            let missing_service = service.is_some_and(|options| !options[j]);
            let only_path =
                paths[j] && (!paths[1 - j] || service.is_some_and(|ok| ok[j] && !ok[1 - j]));
            let blocked = service.is_some_and(|ok| !ok[j] && ok[1 - j]);
            let mut state = if !paths[j] {
                (
                    if trial {
                        "Private report only"
                    } else {
                        "Below target"
                    },
                    RED,
                )
            } else if missing_service {
                ("Misses contract target", GOLD)
            } else if trial {
                ("Approval possible", MINT)
            } else {
                ("Meets target", MINT)
            };
            let mut accent = if !paths[j] || blocked {
                GOLD
            } else if only_path {
                MINT
            } else {
                SKY
            };
            let rows = if let Some(q) = &estimates[j] {
                let (date, date_ink) = finish(self.g.day + q.days, r.due);
                if paths[j] && !q.can_pass {
                    state = ("Needs audit to pass", GOLD);
                } else if !missing_service && target.is_some_and(|n| q.score < n) {
                    state = ("Needs audit for contract", GOLD);
                }
                let day = self.g.day + q.days;
                let needs_audit = target.is_some_and(|n| q.score < n) || !q.can_pass;
                if paths[j]
                    && !missing_service
                    && launch.is_some_and(|last| day > last || (day == last && needs_audit))
                {
                    state = ("Too late for contract", RED);
                    accent = GOLD;
                } else if q.reserve > i64::from(self.g.cash) && cost <= self.g.cash {
                    if q.can_pass && !missing_service {
                        state = ("Cash may run short", RED);
                    }
                    accent = GOLD;
                } else if paths[j] && !blocked && !only_path {
                    let other = estimates[1 - j].as_ref().unwrap();
                    if (q.can_pass, q.net()) > (other.can_pass, other.net()) {
                        accent = MINT;
                    } else {
                        accent = BOX;
                    }
                }
                if hover {
                    license_preview(c, "License estimate", q, false);
                }
                [
                    score_row,
                    ("Finish", date, date_ink),
                    ("Net from now", delta(q.net()), amount_ink(q.net())),
                ]
            } else {
                let (safety, ink) = change(r.assurance, assurance, b.safety);
                let later = if hidden {
                    state = if assurance < r.assurance {
                        ("Weaker evidence", MUTED)
                    } else if score > r.score() {
                        ("Improves score", MUTED)
                    } else {
                        ("Protects evidence", MUTED)
                    };
                    accent = SKY;
                    ("Required audit", money(r.audit_cost()), NAVY)
                } else if paths[j] {
                    let goal = target.filter(|_| !missing_service).unwrap_or(b.target);
                    let minimum = self.g.later_fees(fund, goal).expect("viable review path");
                    if minimum > self.g.cash - cost && cost <= self.g.cash {
                        accent = GOLD;
                        (
                            "Later fees",
                            format!("{} short", money(minimum - (self.g.cash - cost))),
                            RED,
                        )
                    } else {
                        if !r.audit_required() && minimum > 0 && !missing_service {
                            state = ("Needs an audit", GOLD);
                        }
                        ("Min. later fees", money(minimum), NAVY)
                    }
                } else {
                    ("Later fees", "Optional".into(), MUTED)
                };
                if hover {
                    trial_preview(c, r, &self.g, cost);
                }
                [score_row, ("Assurance", safety, ink), later]
            };
            comparison(c, x, &title, state, rows, hover);
            let rect = Rect(x + 13, 635, 284, 49);
            if fund && cost > self.g.cash {
                unavailable(c, rect, cost - self.g.cash, Some(name));
            } else {
                self.button(c, rect, name, Review(fund), accent);
            }
            previewing |= hover;
        }
        previewing
    }

    pub(super) fn distillation(&mut self, c: &mut Canvas, r: &Run) -> bool {
        c.text(634, 164, 0, "BASE MODEL READY", SKY);
        c.text(634, 194, 6, "How big should the model be?", NAVY);
        c.paragraph(Rect(634,248,622,76),4,"A smaller student learns to imitate the full model. It needs less compute to serve, but takes longer to train and can lose up to three points.",NAVY);

        let (hidden, caption_x) = self.outcome_toggle(c, r);
        let possible = self.g.distillation_outcomes().unwrap();
        let targets = self.g.contract_targets(r.plan);
        let eligible = targets.and_then(|t| self.g.checkpoint_outcomes(Some(t)));
        let contract = targets
            .zip(eligible)
            .map(|(t, paths)| super::super::contract_help::checkpoint(&self.g, t, paths));
        let trial = r.brief().safety > 0;
        let (hint, ink) = match speed_path(r.plan, false, false, false) {
            _ if !possible[0] && trial => (
                "Both models miss approval after the remaining checks. A private report is still possible.",
                GOLD,
            ),
            _ if let Some(message) = contract.as_deref() => (
                message,
                if eligible == Some([true, true]) {
                    SKY
                } else {
                    GOLD
                },
            ),
            _ if !possible[0] => (
                "Neither model can reach the target. The client pays a lower fee for this version.",
                GOLD,
            ),
            _ if hidden && !possible[1] => (
                "The score margin is narrow. Compare it with the serving savings or check the remaining outcomes.",
                GOLD,
            ),
            _ if !possible[1] && trial => (
                "Only the full model can win approval. Distillation puts a public release out of reach.",
                GOLD,
            ),
            _ if !possible[1] => (
                "Only the full model can reach the target. The client pays less for a result below target.",
                GOLD,
            ),
            SpeedPath::Distill => (
                "Only a student can reach both speed targets for the five-day award. Check the score before committing.",
                SKY,
            ),
            SpeedPath::Quantize => (
                "For both speed targets, distill now or convert to 8-bit in Serving after launch. Converting costs four score points.",
                SKY,
            ),
            _ => (
                "Hosting rewards a lower serving load. A license pays once and leaves the hardware to the client.",
                MUTED,
            ),
        };
        c.paragraph(Rect(634, 335, 622, 65), 3, hint, ink);
        let launch = launch_by(&self.g, r);
        let note = if let Some(last) = launch {
            format!("Host by day {last}. Finish assumes paid reviews, before any extra audit.")
        } else {
            "Finish estimates assume paid reviews and any required audit.".into()
        };
        c.fit(caption_x, 406, 1260 - caption_x, 2, &note, SKY);
        let mut previewing = false;
        for (j, small) in [false, true].into_iter().enumerate() {
            let x = START + j as i32 * 324;
            let fit = self.g.deployment_fit(&r.plan, small);
            let mut candidate = r.clone();
            candidate.quality = r.checkpoint_score(small);
            candidate.student = small;
            let time = self.g.timing(&candidate);
            let (date, date_ink) = finish(time.finish, r.due);
            let (points, ink) = change(r.score(), candidate.score(), r.brief().target);
            let memory = super::super::memory::mb(fit.per_device);
            let load = self.g.deployment_load(r.plan, small);
            let serving = format!("{load} CU   /   {} x {memory}", fit.shards);
            let paid_late = launch.is_some_and(|last| time.finish > last);
            let state = if hidden {
                if !fit.fits() {
                    ("Too large to host", GOLD)
                } else if small {
                    ("Lower serving load", MUTED)
                } else {
                    ("Preserves score", MUTED)
                }
            } else if !possible[j] {
                (
                    if trial {
                        "Private report only"
                    } else {
                        "Below target"
                    },
                    RED,
                )
            } else if !fit.fits() {
                ("Too large to host", GOLD)
            } else if eligible.is_some_and(|ok| !ok[j]) {
                ("Cannot meet contract", GOLD)
            } else if paid_late {
                ("Paid checks miss launch", GOLD)
            } else if eligible.is_some() {
                ("Contract score in reach", MINT)
            } else if trial {
                ("Approval possible", MINT)
            } else {
                ("Target in reach", MINT)
            };
            let title = if small { "Student" } else { "Full model" };
            let hover = Rect(x, 440, 310, 263).has(self.mouse);
            if hover {
                let available = super::super::memory::mb(fit.available);
                preview(
                    c,
                    title,
                    [
                        ("Serving load", format!("{load} CU"), NAVY),
                        ("GPUs for serving", fit.shards.to_string(), NAVY),
                        (
                            "Required per GPU",
                            memory,
                            if fit.fits() { NAVY } else { RED },
                        ),
                        ("Available per GPU", available, NAVY),
                    ],
                    "Serving uses compute for every request. A one-time license uses the client's hardware.",
                );
                previewing = true;
            }
            comparison(
                c,
                x,
                title,
                state,
                [
                    ("Score", points, ink),
                    ("Serving", serving, if fit.fits() { NAVY } else { RED }),
                    ("Finish", date, date_ink),
                ],
                hover,
            );
            let accent = if hidden {
                SKY
            } else if paid_late || !possible[j] || eligible.is_some_and(|ok| !ok[j] && ok[1 - j]) {
                GOLD
            } else if !possible[1 - j] || eligible.is_some_and(|ok| !ok[1 - j] && ok[j]) {
                MINT
            } else if small {
                SKY
            } else {
                BOX
            };
            self.button(
                c,
                Rect(x + 13, 635, 284, 49),
                if small {
                    "Distill student"
                } else {
                    "Keep full model"
                },
                Distill(small),
                accent,
            );
        }
        previewing
    }
}
