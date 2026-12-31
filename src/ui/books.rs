use super::*;

fn cash_chart(c: &mut Canvas, g: &Game, mouse: (i32, i32)) {
    if g.history.len() < 2 {
        c.right(1244, 171, 2, &format!("Day {}", g.day), MUTED);
        c.center(967, 244, 7, &money(g.cash), SKY);
        c.center(967, 311, 2, "Your daily cash chart starts tomorrow.", MUTED);
        return;
    }
    let mut data = g.history.clone();
    if let Some(today) = data.last_mut() {
        *today = g.cash
    }
    let min = *data.iter().min().unwrap_or(&0);
    let max = *data.iter().max().unwrap_or(&0);
    let x = 815;
    let y = 217;
    let chart = Rect(x, y, 428, 159);
    let dx = |i: usize| x + chart.2 * i as i32 / (data.len() - 1) as i32;
    let dy = |v: i32| {
        if min == max {
            y + chart.3 / 2
        } else {
            y + chart.3
                - ((v as f64 - min as f64) * chart.3 as f64 / (max as f64 - min as f64)) as i32
        }
    };
    let selected = if chart.has(mouse) {
        data.iter()
            .enumerate()
            .min_by_key(|&(j, _)| (dx(j) - mouse.0).abs())
    } else {
        None
    };
    let label = selected.map_or(format!("Last {} days", data.len()), |(i, &v)| {
        format!(
            "Day {}    {}",
            g.day + 1 + i as i32 - data.len() as i32,
            money(v)
        )
    });
    c.right(1244, 171, 2, &label, MUTED);
    if min == max {
        c.fit(690, dy(min) - 9, 115, 2, &money(min), SKY);
    } else {
        c.fit(690, 208, 115, 2, &money(max), SKY);
        c.fit(690, 366, 115, 2, &money(min), SKY);
    }
    for j in 0..5 {
        c.rect(x, y + j * 40, 428, 1, BORDER)
    }
    for (i, w) in data.windows(2).enumerate() {
        let (a, b) = (dx(i), dx(i + 1));
        let (p, q) = (dy(w[0]), dy(w[1]));
        for px in a..b {
            let py = p + (q - p) * (px - a) / (b - a);
            c.tint(Rect(px, py, 1, 376 - py), SKY, 27)
        }
        c.stroke(a, p, b, q, 3, SKY)
    }
    if let Some((j, &v)) = selected {
        c.rect(dx(j), y, 1, 159, MUTED);
        c.oval(dx(j), dy(v), 6, 6, NAVY);
    } else if let Some(&v) = data.last() {
        c.oval(dx(data.len() - 1), dy(v), 5, 5, MINT);
    }
}

impl App {
    // A closed project board can have a smaller team reserved in its
    // draft. Use the people who will be selected when the board reopens.
    pub(super) fn planning_copy(&self) -> Game {
        let mut lab = self.g.clone();
        if let Some(crew) = self.parked_staff {
            let available = lab.idle_staff();
            let present = crew & available;
            lab.selection = (present != 0 && present != available).then_some(present);
        }
        lab
    }

    pub(super) fn ledger(&mut self, c: &mut Canvas) {
        let g = &self.g;
        c.round(Rect(170, 157, 477, 256), 16, INSET);
        c.text(190, 170, 4, "Daily cash flow", NAVY);
        let net = g.net();
        let runway = if net < 0 {
            format!("{} days of cash", g.cash.max(0) / -net)
        } else {
            "Daily bills covered".into()
        };
        c.right(625, 172, 2, &runway, if net < 0 { GOLD } else { MINT });
        for (j, (label, val)) in [
            ("API usage", g.income()),
            ("Salaries", -g.payroll()),
            ("Office rent", -RENT[g.office]),
            ("Electricity", -g.power()),
            ("Cloud rental", -g.cloud_cost()),
            ("Loan interest", -g.interest_due()),
            ("Net per day", net),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 205 + 27 * j as i32 + if j == 6 { 8 } else { 0 };
            if j == 6 {
                c.rect(191, y - 6, 436, 1, BORDER)
            }
            c.text(191, y, 2, label, if j == 6 { NAVY } else { MUTED });
            c.right(
                625,
                y,
                2,
                &delta(val),
                if val > 0 {
                    MINT
                } else if val < 0 {
                    RED
                } else {
                    MUTED
                },
            );
        }
        c.round(Rect(665, 157, 604, 256), 16, INSET);
        c.text(689, 169, 4, "Cash balance", NAVY);
        cash_chart(c, g, self.mouse);
        c.text(173, 439, 4, "Lab journal", NAVY);
        let checks = g.jobs().map(Run::checks_left).sum::<i32>();
        let mut need_cash = g.debt > 0 || g.cash.saturating_add(net.saturating_mul(30)) < 0;
        let mut credit_horizon = g.development.active.map(|p| (p.left, "Remaining pilot"));
        let line = if let Some(q) = self.bench.proposed_pilot(g) {
            let after = g.cash - q.cost - checks;
            let thin = after < g.cash_buffer();
            need_cash |= thin;
            credit_horizon = Some((q.days, "Proposed pilot"));
            let reviews = if checks > 0 {
                format!("   /   All checks {}", money(checks))
            } else {
                String::new()
            };
            Some((
                format!(
                    "{} pilot {}{reviews}   /   Cash left {}",
                    BRIEFS[self.bench.plan.kind].title,
                    money(q.cost),
                    money(after)
                ),
                if after < 0 {
                    RED
                } else if thin {
                    GOLD
                } else {
                    SKY
                },
            ))
        } else if checks > 0 {
            let after = g.cash - checks;
            Some((
                format!(
                    "All checks and required audits    {}     /     Cash left {}",
                    money(checks),
                    money(after)
                ),
                if after < 0 { RED } else { SKY },
            ))
        } else if self.draft && !g.jobs().any(|r| r.plan.kind == self.plan.kind) {
            let q = self.planning_copy().forecast(self.plan);
            let thin = q.reserve + i64::from(g.cash_buffer()) > i64::from(g.cash);
            need_cash |= thin;
            credit_horizon.get_or_insert((q.days, "Full draft"));
            Some((
                format!(
                    "{}   /   Full run needs about {} cash",
                    BRIEFS[self.plan.kind].title,
                    money(q.reserve.clamp(0, i64::from(i32::MAX)) as i32)
                ),
                if q.reserve > i64::from(g.cash) {
                    RED
                } else if thin {
                    GOLD
                } else {
                    SKY
                },
            ))
        } else {
            None
        };
        if let Some((ref label, ink)) = line {
            c.round(Rect(170, 667, 551, 38), 10, INSET);
            c.fit(181, 675, 529, 2, label, ink);
        }
        for (j, s) in g
            .log
            .iter()
            .take(if line.is_some() { 6 } else { 8 })
            .enumerate()
        {
            c.fit(174, 482 + j as i32 * 29, 542, 1, s, MUTED)
        }
        c.rect(742, 437, 1, 271, BORDER);
        c.text(765, 439, 4, "Risk & credit", NAVY);
        c.right(
            1266,
            440,
            2,
            &format!("Risk index    {}/100", g.risk()),
            GOLD,
        );
        let (message, col) = if let Some((n, event)) = g.event_forecast() {
            (
                format!(
                    "Forecast in {n} days    /    {event}. Keep {} available for a response.",
                    money(g.event_cost())
                ),
                GOLD,
            )
        } else {
            ("Safety leads and systems engineers lower incident risk. More APIs and lost traffic raise it.".into(),MUTED)
        };
        c.wrap(765, 480, 499, 2, &message, col);
        let limit = g.credit_limit();
        let loan = money(limit);
        let daily = g.bridge_interest();
        let (days, context) = credit_horizon.unwrap_or((30, "Example"));
        let term = money(daily.saturating_mul(days));
        let cost = money(daily);
        let credit = if g.debt == 0 {
            format!(
                "Borrow {loan} at {cost}/day. {context} ({days}d) adds {term} in interest. Running out of cash in debt can close the lab."
            )
        } else {
            format!(
                "You pay {cost}/day. {context} ({days}d) adds {term} in interest. Repay when you can cover upcoming bills."
            )
        };
        c.paragraph(Rect(765, 553, 493, 84), 2, &credit, MUTED);
        let label = format!("{}    {loan}", if g.debt > 0 { "Repay" } else { "Borrow" });
        self.button(
            c,
            Rect(766, 652, 236, 46),
            "Release history",
            Show(History(0)),
            BOX,
        );
        self.button(c, Rect(1012, 652, 256, 46), &label, Loan, GOLD);
        if need_cash && let Some((p, q)) = self.planning_copy().repeat_for_cash() {
            self.button(
                c,
                Rect(485, 78, 398, 41),
                &format!(
                    "Plan {} again   /   Est. {} net  >",
                    BRIEFS[p.kind].title,
                    delta(q.net())
                ),
                PreviewPlan(p),
                MINT,
            );
        }
    }
    pub(super) fn history(&mut self, c: &mut Canvas, page: usize) {
        let g = &self.g;
        c.text(
            171,
            165,
            4,
            &format!(
                "{} deliveries    /    {} briefs passed",
                g.count(),
                g.completed()
            ),
            NAVY,
        );
        let awarded = g.first.iter().filter(|&&v| v).count();
        c.right(
            1264,
            167,
            2,
            &format!(
                "{awarded} Northline wins    /    {} studies published",
                g.published.iter().filter(|&&v| v).count()
            ),
            GOLD,
        );
        for (x, label) in [
            (187, "PROJECT"),
            (407, "MODEL FAMILY"),
            (667, "SCORE / TARGET"),
            (847, "BEST"),
            (936, "CHANNEL"),
            (1124, "UP FRONT"),
        ] {
            c.text(x, 221, 0, label, MUTED)
        }
        if g.records.is_empty() {
            icon(c, 0, 633, 276, 173);
            c.center(720, 487, 4, "Your first delivery will appear here.", MUTED)
        }
        for (j, &(i, score, host, pay)) in g.records.iter().enumerate().skip(page * 8).take(8) {
            let y = 252 + 46 * (j % 8) as i32;
            let published = g.publications.get(j) == Some(&true);
            let private = g.reports.get(j) == Some(&true);
            let b = &BRIEFS[i];
            let (channel, col) = if g.library.open_receipts.get(j) == Some(&true) {
                ("Open source", LILAC)
            } else if published {
                ("Published", LILAC)
            } else if private {
                ("Private report", GOLD)
            } else if host {
                ("API", SKY)
            } else {
                ("License", MINT)
            };
            c.round(Rect(170, y, 1098, 41), 10, INSET);
            c.text(187, y + 10, 2, b.title, NAVY);
            c.text(407, y + 10, 1, b.family, MUTED);
            c.text(
                667,
                y + 10,
                2,
                &format!("{score} / {}", b.target),
                if score < b.target || private {
                    RED
                } else {
                    MINT
                },
            );
            c.text(847, y + 10, 2, &g.best[i].to_string(), NAVY);
            c.text(936, y + 10, 2, channel, col);
            c.right(1248, y + 10, 2, &money(pay), MINT);
        }
        c.text(
            171,
            625,
            1,
            "Last 40 deliveries. Payments include grants and exclude ongoing usage fees.",
            MUTED,
        );
        if page > 0 {
            self.button(
                c,
                Rect(171, 661, 172, 42),
                "Newer",
                Show(History(page - 1)),
                BOX,
            )
        }
        if self.g.records.len() > (page + 1) * 8 {
            self.button(
                c,
                Rect(354, 661, 172, 42),
                "Older",
                Show(History(page + 1)),
                BOX,
            )
        }
        self.button(
            c,
            Rect(990, 658, 277, 45),
            "Back to finances",
            Show(Ledger),
            MINT,
        )
    }
}
