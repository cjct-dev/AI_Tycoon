//! Compare options, select staff, and preview capacity before committing.
use super::*;

impl Bench {
    pub(in crate::ui) fn proposed_pilot(&self, g: &Game) -> Option<Quote> {
        if !self.finances
            || self.review.is_some()
            || g.development.active.is_some()
            || !g.program_ready(self.plan.kind)
        {
            return None;
        }
        g.pilot_quote(self.plan.kind, self.staff, self.method)
    }
}

impl App {
    pub(super) fn proposal(&mut self, c: &mut Canvas, study: &Study, m: usize, q: Quote) -> bool {
        let r = Rect(533, 239 + m as i32 * 91, 737, 82);
        let y = r.1;
        let selected = m == self.bench.method;
        let hover = self.hit(r, Pilot(Propose(m)));
        c.panel(
            r,
            if selected {
                BLUE
            } else if hover {
                TEAL
            } else {
                INSET
            },
            if selected {
                SKY
            } else if hover {
                MINT
            } else {
                BOX
            },
        );
        c.oval(557, y + 24, 10, 10, if selected { SKY } else { BORDER });
        c.oval(557, y + 24, 7, 7, PAPER);
        if selected {
            c.oval(557, y + 24, 5, 5, SKY);
        }
        c.fit(
            578,
            y + 10,
            241,
            4,
            study.method_name(self.bench.plan.kind, m),
            NAVY,
        );
        for (i, &ink) in INK.iter().enumerate() {
            c.right(
                886 + i as i32 * 78,
                y + 13,
                3,
                &format!("{} +{}", ["A", "B"][i], q.gains[i]),
                ink,
            );
        }
        c.right(1059, y + 13, 2, &format!("{} days", q.days), MUTED);
        c.right(
            1248,
            y + 10,
            4,
            &money(q.cost),
            if self.g.cash < q.cost { RED } else { NAVY },
        );
        c.fit(552, y + 48, 700, 2, study.methods[m].test, MUTED);
        hover
    }

    pub(super) fn seats(&mut self, c: &mut Canvas, role: usize) {
        let idle = self.g.idle_staff();
        for i in 0..self.g.team.len() {
            let person = &self.g.team[i];
            let (name, rank) = (person.name, person.rank(role));
            let selected = self.bench.staff & (1 << name) != 0;
            let busy = idle & (1 << name) == 0;
            let x = 534 + i as i32 * 93;
            let r = Rect(x, 556, 85, 73);
            let hover = !busy && self.hit(r, Pilot(Seat(name)));
            let tone = if selected {
                MINT
            } else if hover {
                SKY
            } else {
                BORDER
            };
            c.panel(r, if selected { TEAL } else { INSET }, tone);
            art::paint(c, &format!("portrait{name}"), x + 9, 559, 43);
            if !busy {
                c.text(x + 59, 568, 3, &rank.to_string(), tone_for_rank(rank));
            }
            c.center(
                x + 43,
                605,
                1,
                if busy { "Busy" } else { NAMES[name] },
                if selected { MINT } else { NAVY },
            );
        }
    }

    pub(super) fn bench_controls(&mut self, c: &mut Canvas, q: Quote) {
        let k = self.bench.plan.kind;
        let rented = self.g.development.rent;
        let location = if rented {
            "Rented bench   /   Switch to local".into()
        } else {
            format!("{} local CU   /   Switch to rental", q.cu)
        };
        self.button(c, Rect(177, 593, 320, 45), &location, Pilot(Rent), BOX);
        let helper = self.g.development.helper;
        if self.g.passed(5) || self.g.passed(10) {
            let tools = format!("Lab tools   /   {}   >", helper.name());
            self.button(c, Rect(177, 653, 320, 46), &tools, Show(Assistants), LILAC);
        } else {
            c.paragraph(
                Rect(181, 655, 312, 50),
                2,
                "Release a code assistant to use it on future experiments.",
                MUTED,
            );
        }
        let mut color = MUTED;
        let line = if let Some(a) = self.g.development.active {
            self.button(
                c,
                Rect(961, 651, 308, 52),
                "View current pilot",
                Pilot(Open(a.result.kind)),
                SKY,
            );
            format!("Bench busy for another {} days.", a.left)
        } else if let Some(reason) = self.g.pilot_lock(k, self.bench.staff, self.bench.method) {
            color = RED;
            if !self.g.program_ready(k) {
                self.button(
                    c,
                    Rect(961, 651, 308, 52),
                    "See prerequisites",
                    Pilot(Plan),
                    SKY,
                );
            } else if self.g.idle_staff() == 0 {
                self.button(
                    c,
                    Rect(961, 651, 308, 52),
                    "Staff schedule",
                    Show(Work),
                    SKY,
                );
            } else if self.g.cash < q.cost {
                self.button(c, Rect(961, 651, 308, 52), "Finances", Show(Ledger), SKY);
            } else {
                c.center(1115, 665, 3, "Pilot unavailable", MUTED);
            }
            reason
        } else {
            let budget = self
                .g
                .pilot_projection(k, self.bench.staff, self.bench.method)
                .expect("an available pilot can be scheduled");
            let danger = budget.low_cash < 0;
            let label = format!("Run pilot   /   {}   /   {}d", money(q.cost), q.days);
            self.button(
                c,
                Rect(961, 651, 308, 52),
                &label,
                Pilot(Launch),
                if danger { RED } else { MINT },
            );
            let usage = self.g.pilot_capacity(self.bench.staff, q.cu);
            let staff = if usage.systems_loss > 0 {
                format!(
                    "   /   -{} CU while Systems staff are away",
                    usage.systems_loss
                )
            } else {
                String::new()
            };
            c.fit(
                539,
                639,
                401,
                1,
                &format!("{} CU left{staff}", usage.remaining),
                if usage.systems_loss > 0 { GOLD } else { MUTED },
            );
            let advice = if let Some((served, loss)) = budget.shortfall {
                color = RED;
                format!(
                    "APIs get {served}/{} CU. Lose {} today and 1 rep per short day.",
                    self.g.load(),
                    money(loss)
                )
            } else if q.tool_cost > 0 {
                format!("{} tool fee. {}", money(q.tool_cost), saved(q.saved))
            } else if rented {
                "Rental includes the pilot GPUs.".into()
            } else {
                "Local GPUs share capacity with serving.".into()
            };
            c.fit(539, 661, 401, 2, &advice, color);
            let day = self.g.day + budget.days;
            let (label, ink) = if danger {
                (format!("Cash runs out by Day {day}. Check finances."), RED)
            } else {
                let cash = money(budget.low_cash);
                (
                    format!("Est. minimum cash through Day {day}   {cash}"),
                    if budget.low_cash < self.g.cash_buffer() {
                        GOLD
                    } else {
                        MUTED
                    },
                )
            };
            c.fit(539, 685, 401, 2, &label, ink);
            return;
        };
        c.paragraph(Rect(539, 661, 401, 47), 2, &line, color);
    }
}

fn tone_for_rank(rank: i32) -> Color {
    if rank > 0 { SKY } else { MUTED }
}
