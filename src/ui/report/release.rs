//! Release cash is immediate. The daily API figure is the initial change in
//! revenue across the portfolio, including any model being replaced.
use super::*;
use frontier_lab::serving::HostProjection;

struct Offer {
    amount: String,
    reward: String,
    effect: String,
    detail: String,
    label: &'static str,
    action: Action,
    accent: Color,
}

fn rewards(rp: i32, rep: i32) -> String {
    if rep == 0 {
        format!("+{rp} RP")
    } else {
        format!("+{rp} RP   {rep:+} rep")
    }
}

fn horizon(p: HostProjection) -> String {
    match p.break_even_days {
        Some(d) => format!("Est. break-even in {d} days"),
        None => format!("No payback in {} days", p.term_days),
    }
}

fn host_preview(c: &mut Canvas, p: HostProjection, rental_end: i32) {
    // The displayed gain is for the whole earning period, not today's rate
    // multiplied by the lifetime. Both portfolios lose traffic over time.
    let gain = p.term_delta.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
    let health = if p.served < p.demand { RED } else { NAVY };
    let foot = if let Some((day, served)) = p.first_shortfall
        && p.served == p.demand
    {
        let cause = if day == rental_end {
            "the rental ends"
        } else {
            "capacity falls"
        };
        format!(
            "On day {day} {cause}. APIs get {served} of {} CU. Lost reputation could cut income further.",
            p.demand
        )
    } else if p.break_even_days.is_none() {
        "A license stays ahead as demand fades. Price, capacity and reputation can change this estimate.".into()
    } else if p.client_bonus > 0 {
        format!(
            "{} as demand fades. Includes a {}% client bonus.",
            horizon(p),
            p.client_bonus
        )
    } else {
        format!(
            "{} as demand fades. Price and capacity changes affect the estimate.",
            horizon(p)
        )
    };
    preview(
        c,
        "Hosting forecast",
        [
            (
                "Compute served",
                format!("{} / {} CU", p.served, p.demand),
                health,
            ),
            ("All API revenue", format!("{}/day", money(p.income)), NAVY),
            (
                "Lab cash flow",
                format!("{}/day", delta(p.net)),
                amount_ink(p.net),
            ),
            (
                &format!("vs license over {} days", p.term_days),
                delta(gain),
                amount_ink(gain),
            ),
        ],
        &foot,
    );
}

fn terms(g: &Game, r: &Run, rescue: bool) -> (String, Color) {
    let id = r.plan.kind;
    let late = g.day > r.due;
    if !r.passed() {
        return if rescue {
            (
                "An audit can reach the target. Selling now pays a reduced fee.".into(),
                GOLD,
            )
        } else {
            (
                "Reduced fee. A new run is needed to reach the target.".into(),
                GOLD,
            )
        };
    }
    if id == 13 && !g.won && !g.apis.is_empty() {
        let msg = match g.expiring_at_asi() {
            0 => "Older models lose demand faster after this release.".into(),
            1 => "One older API stops earning when you release ASI.".into(),
            n => format!("{n} older APIs stop earning when you release ASI."),
        };
        return (msg, GOLD);
    }
    if g.grant(r) > 0 {
        return (
            format!(
                "All payouts include the {} accessibility grant.",
                money(g.grant(r))
            ),
            MINT,
        );
    }
    let demand = g.license_demand(id, g.day);
    if let Some(day) = demand.recovers {
        return (
            format!(
                "Recent edition. Demand is {}% of list. It recovers on day {day}.",
                demand.percent
            ),
            GOLD,
        );
    }
    if late {
        ("Payouts include a late delivery penalty.".into(), GOLD)
    } else if g.rival_day(id).is_some_and(|day| day > g.day) && !g.passed(id) {
        (
            "First verified result ahead of Northline. On-time bonus included.".into(),
            MINT,
        )
    } else {
        (
            "On-time bonus included. Choose how to release the model.".into(),
            MUTED,
        )
    }
}

impl App {
    pub(super) fn release_options(&mut self, c: &mut Canvas, r: &Run) -> bool {
        let g = &self.g;
        let kind = r.plan.kind;
        let pass = r.passed();
        let rp = g.reward(kind) - i32::from(g.fitout[2] && !g.passed(kind) && !pass);
        if r.brief().safety > 0 && !pass {
            return self.private_release(c, r, rp);
        }

        let grant = g.grant(r);
        let license = g.payout(r) + grant;
        let audit = g.audit_projection();
        let host = g.host_projection();
        let contract = g.contract_targets(r.plan);
        let target = contract.and_then(|t| t.for_model(r.student));
        let qualified = pass && target.is_some_and(|goal| r.score() >= goal);
        let active = contract.is_some() && g.contract_ready();
        let launch = launch_by(g, r);
        let missed_launch =
            launch.filter(|&last| audit.as_ref().is_some_and(|(q, _)| g.day + q.days > last));
        let audit_would_help = audit.as_ref().is_some_and(|(q, _)| {
            q.can_pass && (!pass || target.is_some_and(|goal| r.score() < goal && q.score >= goal))
        });
        let warning =
            contract.and_then(|t| super::super::contract_help::release(g, t, r.student, r.score()));
        c.text(
            633,
            158,
            6,
            if pass {
                "Ready to release"
            } else {
                "Below target"
            },
            if pass { MINT } else { GOLD },
        );
        c.right(1261, 170, 1, "Hover over a row for details", MUTED);
        let (msg, ink) = if active {
            (
                "The current API qualifies. Replacing it can change your contract status.".into(),
                GOLD,
            )
        } else if qualified && host.is_some() {
            let next = warning.unwrap_or_else(|| "Check the contract settings in Serving.".into());
            (format!("Host for this contract. {next}"), SKY)
        } else if let Some(last) = missed_launch.filter(|_| audit_would_help) {
            (
                format!("Host by day {last} for this contract. The audit finishes too late."),
                GOLD,
            )
        } else if pass && audit_would_help {
            (
                "An audit can reach the service contract score before hosting.".into(),
                GOLD,
            )
        } else if let Some(note) = warning.filter(|_| pass && !qualified) {
            (
                format!("{note} The client still offers a regular sale."),
                GOLD,
            )
        } else {
            terms(g, r, audit_would_help)
        };
        c.fit(633, 206, 629, 3, &msg, ink);
        c.text(646, 247, 0, "CASH NOW", MUTED);
        c.text(791, 247, 0, "WHAT CHANGES", MUTED);
        c.center(1165, 247, 0, "CHOOSE ONE", MUTED);
        let standard = rewards(
            rp,
            g.reputation_change(if pass {
                Reason::Licensed(kind)
            } else {
                Reason::BelowTarget(kind)
            }),
        );
        let mut offers = vec![Offer {
            amount: money(license),
            reward: standard.clone(),
            effect: "One-time payment".into(),
            detail: "Client provides the hardware".into(),
            label: "License",
            action: Ship(false),
            accent: if !active && (audit_would_help || qualified && host.is_some()) {
                BOX
            } else {
                MINT
            },
        }];
        if let Some(p) = host {
            let overload = p.served < p.demand;
            let detail = if overload {
                format!("Overload {}/{} CU   /   -1 rep per day", p.served, p.demand)
            } else {
                format!("{}   /   {} CU", horizon(p), p.load)
            };
            offers.push(Offer {
                amount: money(p.upfront),
                reward: standard,
                effect: format!("Starts at {}/day vs license", delta(p.daily)),
                detail,
                label: if p.replacing {
                    "Replace API"
                } else {
                    "Host API"
                },
                action: Ship(true),
                accent: if active
                    || p.first_shortfall.is_some()
                    || p.break_even_days.is_none() && !qualified
                {
                    GOLD
                } else if qualified {
                    MINT
                } else if audit_would_help {
                    BOX
                } else {
                    SKY
                },
            });
        } else {
            let full = g.deployment_fit(&r.plan, r.student).fits();
            offers.push(Offer {
                amount: "API blocked".into(),
                reward: if full { "8 / 8 live" } else { "No GPU fit" }.into(),
                effect: if full {
                    "Retire an API first"
                } else {
                    "Needs more memory"
                }
                .into(),
                detail: if full {
                    "Close Serving to return here"
                } else {
                    "Check your GPU capacity"
                }
                .into(),
                label: if full { "Manage APIs" } else { "Model size" },
                action: Show(if full { Serving } else { Memory }),
                accent: BOX,
            });
        }
        if g.can_publish(r) {
            offers.push(Offer {
                amount: money(g.publish_value(r) + grant),
                reward: rewards(rp + 2, g.reputation_change(Reason::Study(kind))),
                effect: format!("{}% review discount", g.study_discount(true)),
                detail: format!("Open later for {} + packaging", money(g.study_royalty(r))),
                label: "Publish",
                action: Publish,
                accent: BOX,
            });
        }
        if g.can_open(r) {
            offers.push(Offer {
                amount: money(g.open_grant(r) + grant),
                reward: rewards(rp + 3, g.reputation_change(Reason::Shared(kind))),
                effect: format!(
                    "{}% fitting bonus for this family",
                    g.library.bonus_after_open(kind)
                ),
                detail: "Share code and weights".into(),
                label: "Open source",
                action: Show(Share(None)),
                accent: BOX,
            });
        }
        if let Some((q, _)) = &audit {
            let day = g.day + q.days;
            let cash_short = q.reserve > i64::from(g.cash);
            let timing = if cash_short {
                "Low cash"
            } else if day > r.due {
                "Late"
            } else {
                "On time"
            };
            offers.push(Offer {
                amount: money(-q.checks),
                reward: format!("Day {day}   /   {timing}"),
                effect: if let Some(last) = missed_launch {
                    format!("Score {}   /   Host by day {last}", q.score)
                } else {
                    format!("Score {} after audit", q.score)
                },
                detail: if cash_short {
                    format!("Short {} incl. bills", money(q.cash_gap(g)))
                } else {
                    format!("Net {} vs licensing now", delta(q.net() - license))
                },
                label: if audit_would_help {
                    "Run audit"
                } else {
                    "Extra audit"
                },
                action: Audit,
                accent: if cash_short || missed_launch.is_some() {
                    GOLD
                } else if audit_would_help {
                    MINT
                } else {
                    BOX
                },
            });
        }
        let count = offers.len();
        let height = (438 / count as i32).min(164);
        let mut previewing = false;
        for (j, choice) in offers.into_iter().enumerate() {
            let y = 272 + height * j as i32;
            let row = Rect(626, y, 642, height - 9);
            let over = row.has(self.mouse);
            c.panel(
                row,
                if over { SELECTED } else { INSET },
                if over { SKY } else { INSET },
            );
            let mid = y + row.3 / 2;
            let cost = choice.action == Audit;
            let ink = if cost || matches!(choice.action, Show(Serving | Memory)) {
                GOLD
            } else {
                MINT
            };
            c.fit(645, mid - 26, 135, 4, &choice.amount, ink);
            c.fit(645, mid + 4, 135, 1, &choice.reward, MUTED);
            c.fit(791, mid - 25, 275, 2, &choice.effect, NAVY);
            c.fit(
                791,
                mid + 4,
                275,
                1,
                &choice.detail,
                if choice.accent == GOLD { GOLD } else { MUTED },
            );
            let button = Rect(1081, mid - 25, 170, 47);
            if cost && self.g.cash < r.audit_cost() {
                unavailable(c, button, r.audit_cost() - self.g.cash, None);
            } else {
                self.button(c, button, choice.label, choice.action, choice.accent);
            }
            if over {
                previewing = true;
                let g = &self.g;
                match choice.action {
                    Ship(true) => host_preview(c, host.unwrap(), g.day + g.market.lease_days),
                    Audit => {
                        license_preview(c, "License after audit", &audit.as_ref().unwrap().0, false)
                    }
                    Ship(false) | Publish | Show(Share(None)) => {
                        let (payment, foot) = match choice.action {
                            Publish => (
                                g.publish_value(r),
                                "Studies can reduce review fees up to 24%. Opening these weights later also costs a royalty.",
                            ),
                            Show(Share(None)) => (
                                g.open_grant(r),
                                "The next step confirms a public release. Other models in this family train faster.",
                            ),
                            _ => (
                                g.payout(r),
                                "The client runs this version. You receive the full fee up front and keep your compute free.",
                            ),
                        };
                        preview(
                            c,
                            choice.label,
                            [
                                ("Payment", money(payment), NAVY),
                                ("Grant", money(grant), NAVY),
                                (
                                    "Cash after release",
                                    money(g.cash.saturating_add(payment + grant)),
                                    MINT,
                                ),
                                ("Other rewards", choice.reward, NAVY),
                            ],
                            foot,
                        );
                    }
                    _ => previewing = false,
                }
            }
        }
        if count == 2 {
            c.paragraph(Rect(633,622,627,76),3,"Hosting pays for requests you can serve. The daily rate changes as demand fades. Training also uses compute.",MUTED);
        }
        previewing
    }

    fn private_release(&mut self, c: &mut Canvas, r: &Run, rp: i32) -> bool {
        let g = &self.g;
        let audit = g.audit_projection();
        let can_rescue = audit.as_ref().is_some_and(|(q, _)| q.can_pass);
        let missed = launch_by(g, r)
            .filter(|&last| audit.as_ref().is_some_and(|(q, _)| g.day + q.days > last));
        let headline = if can_rescue && r.audit_required() {
            "Independent audit required"
        } else if can_rescue {
            "An audit can clear both targets"
        } else {
            "Release declined"
        };
        c.fit(633, 165, 629, 6, headline, GOLD);
        let risk;
        let note = if let Some(last) = missed.filter(|_| can_rescue) {
            risk = format!(
                "The audit finishes too late for this contract. Host by day {last} to qualify. A regular release is still possible."
            );
            &risk
        } else if can_rescue {
            "Pass both targets to release this model. A private report ends the run without deploying it."
        } else if audit.is_some() {
            "Even an audit would fall short. File a private report to recover part of your costs, then try a new run."
        } else if r.assurance < r.brief().safety {
            "Assurance fell short. For the next run, try two reviewers, train safety staff or build an audit station."
        } else {
            "The score fell short. For the next run, compare training plans and protect the score during review."
        };
        c.paragraph(
            Rect(633, 216, 626, 72),
            3,
            note,
            if missed.is_some() { GOLD } else { NAVY },
        );
        let mut previewing = false;
        if let Some((q, assurance)) = &audit {
            let row = Rect(START, 293, END - START, 231);
            let hover = row.has(self.mouse);
            c.panel(
                row,
                if hover { SELECTED } else { INSET },
                if hover { SKY } else { INSET },
            );
            let (date, ink) = finish(g.day + q.days, r.due);
            c.text(648, 309, 4, "Independent audit", NAVY);
            c.right(1246, 310, 2, &date, ink);
            c.fit(
                648,
                346,
                590,
                2,
                &format!(
                    "Score {} / {}    /    Assurance {assurance} / {}",
                    q.score,
                    r.brief().target,
                    r.brief().safety
                ),
                if q.can_pass { MINT } else { RED },
            );
            let what = if q.can_pass {
                "License"
            } else {
                "Private report"
            };
            c.fit(
                648,
                379,
                590,
                2,
                &format!(
                    "{what} {}    /    Net after fee and bills {}",
                    money(q.offer),
                    delta(q.net())
                ),
                NAVY,
            );
            let short = q.reserve > i64::from(g.cash);
            let amount;
            let warning = if short {
                let gap = q.cash_gap(g);
                amount = format!(
                    "Short {} including the audit fee and {} days of bills.",
                    money(gap),
                    q.days
                );
                &amount
            } else if !q.can_pass {
                "No approval after audit."
            } else if g.day + q.days > r.due {
                "The estimate includes a late penalty."
            } else {
                "Both targets in reach before the deadline."
            };
            c.fit(
                648,
                413,
                590,
                1,
                warning,
                if short || !q.can_pass || ink == GOLD {
                    GOLD
                } else {
                    MUTED
                },
            );
            let button = Rect(646, 454, 602, 48);
            if hover {
                license_preview(c, "Audit estimate", q, true);
                previewing = true;
            }
            if g.cash < q.checks {
                unavailable(c, button, q.checks - g.cash, None);
            } else {
                self.button(
                    c,
                    button,
                    &format!("Pay {} for audit", money(q.checks)),
                    Audit,
                    if q.can_pass && !short { MINT } else { GOLD },
                );
            }
        }
        let g = &self.g;
        let rep = g.reputation_change(Reason::PrivateReport(r.plan.kind));
        let button = Rect(646, 637, 602, 47);
        let y = if audit.is_some() { 540 } else { 394 };
        c.round(Rect(START, y, END - START, 710 - y), 15, INSET);
        c.text(648, y + 14, 4, "Private report", NAVY);
        c.right(1246, y + 16, 2, &rewards(rp, rep), MUTED);
        c.fit(
            648,
            y + 51,
            597,
            2,
            &format!(
                "{} now    /    90% of setup and check fees",
                money(g.payout(r))
            ),
            NAVY,
        );
        if audit.is_none() {
            c.paragraph(Rect(648,y+113,590,79),3,"The sponsor keeps the result private. No model goes live and this version cannot unlock new work.",MUTED);
        }
        self.button(
            c,
            button,
            if audit.is_some() {
                "End run and file report"
            } else {
                "File private report"
            },
            if audit.is_some() {
                Show(Withdraw)
            } else {
                Ship(false)
            },
            if can_rescue { BOX } else { SKY },
        );
        previewing
    }
}
