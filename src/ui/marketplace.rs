//! Hardware store and GPU exchange. Price labels come from the same quotes
//! and slot selection as the purchase action, including the trade-in credit.
use super::*;
use frontier_lab::infrastructure::RACK_KW;
use frontier_lab::market::{HardwareGate, LEASE_TERM, PRICE_CEILING, PRICE_FLOOR, quote};

const FEATURES: [(&str, &str); KIT.len()] = [
    (
        "2 card slots   /   6 GB",
        "A GPU does many calculations at once. On this card, fitting a model can leave no room to serve customers.",
    ),
    (
        "3 card slots   /   24 GB",
        "Model weights and training examples share GPU memory. Extra memory can fit a larger batch of examples.",
    ),
    (
        "Parallel batches",
        "Each GPU processes a different batch of examples. The cards share their updates to keep the model consistent.",
    ),
    (
        "Fast interconnects",
        "Servers send updates to each other. A faster network cuts the time GPUs spend waiting for those updates.",
    ),
    (
        "Optical links",
        "Fiber carries data between racks as pulses of light. The GPUs at either end still do the math.",
    ),
    (
        "Shared memory pool",
        "A pool can hold weights too large for one card. Reading them across the network still takes time.",
    ),
    (
        "Hybrid accelerators",
        "This fictional cluster pairs different chips for different jobs. Training and serving still share its capacity.",
    ),
];

impl App {
    pub(super) fn compute(&mut self, c: &mut Canvas) {
        let pc = if self.g.pc(self.slot) {
            Some(self.slot)
        } else {
            self.g.rigs.iter().position(|&k| k < 2)
        };
        if let Some(s) = pc {
            self.button(
                c,
                Rect(497, 78, 184, 41),
                &format!("Fit GPUs    /    PC {}", s + 1),
                Show(Cards(s)),
                MINT,
            );
        }
        self.button(
            c,
            Rect(691, 78, 194, 41),
            if self.g.office > 0 {
                "Power & cooling"
            } else {
                "Server rooms"
            },
            Show(Power),
            BOX,
        );
        let detail = self.draw_store(c);
        if let Some(kind) = detail {
            self.draw_machine(c, kind);
        } else {
            self.draw_exchange(c);
        }
        self.draw_facility(c);
        self.draw_cloud(c);
        // Draw the forecast once all of the other hover targets are known.
        self.draw_slots(c);
    }

    fn machine_stats(&self, kind: usize) -> (i32, i32) {
        if self.g.rigs.get(self.slot) == Some(&kind) {
            (self.g.machine_cu(self.slot), self.g.machine_bill(self.slot))
        } else {
            (POWER[kind], WATTS[kind])
        }
    }

    fn draw_machine(&self, c: &mut Canvas, kind: usize) {
        let (cu, bill) = self.machine_stats(kind);
        c.panel(Rect(170, 158, 374, 184), INSET, BOX);
        c.text(186, 170, 4, KIT[kind], NAVY);
        c.right(527, 173, 2, &format!("{cu} CU"), SKY);
        let size = if kind == 0 { 87 } else { 98 };
        crate::scene::machine(c, kind, 236 - size / 2, 251 - size / 2, size);
        c.wrap(301, 201, 226, 1, FEATURES[kind].1, MUTED);
        let power_per_cu = self.g.power_rate(bill) as f32 / cu as f32;
        c.text(
            186,
            311,
            1,
            &format!("Power costs ${power_per_cu:.2} per CU per day."),
            SKY,
        );
    }

    fn draw_exchange(&self, c: &mut Canvas) {
        let today = quote(self.g.day);
        let color = match today.index {
            ..=96 => MINT,
            107.. => RED,
            _ => SKY,
        };
        c.panel(Rect(170, 158, 374, 184), INSET, BOX);
        c.text(186, 170, 4, "GPU prices", NAVY);
        let change = match today.index - 100 {
            0 => "At list price".into(),
            n => format!("{n:+}% vs list"),
        };
        c.right(527, 171, 4, &change, color);
        c.text(186, 201, 1, today.news, MUTED);

        let graph = Rect(234, 230, 293, 62);
        let xp = |day: i32| graph.0 + graph.2 * day / 27;
        let yp = |index: i32| {
            graph.1 + (PRICE_CEILING - index) * graph.3 / (PRICE_CEILING - PRICE_FLOOR)
        };
        let price = |day| quote(self.g.day - 27 + day).index;
        for (i, label) in [(80, "-20%"), (100, "List"), (130, "+30%")] {
            c.text(186, yp(i) - 8, 0, label, MUTED);
            c.rect(
                graph.0,
                yp(i),
                graph.2,
                1,
                if i == 100 { BORDER } else { BOX },
            );
        }
        for i in 0..27 {
            let (x1, y1) = (xp(i), yp(price(i)));
            let (x2, y2) = (xp(i + 1), yp(price(i + 1)));
            for x in x1..x2 {
                let y = y1 + (x - x1) * (y2 - y1) / (x2 - x1);
                c.tint(Rect(x, y, 1, graph.1 + graph.3 - y), color, 33);
            }
            c.stroke(x1, y1, x2, y2, 3, color);
        }
        c.oval(xp(27), yp(today.index) + 1, 4, 4, color);
        if graph.has(self.mouse) {
            let d = ((self.mouse.0 - graph.0) * 27 + graph.2 / 2) / graph.2;
            let ago = match 27 - d {
                0 => "Today".into(),
                1 => "Yesterday".into(),
                n => format!("{n} days ago"),
            };
            c.rect(xp(d), graph.1, 1, graph.3, BORDER);
            c.oval(xp(d), yp(price(d)) + 1, 5, 5, NAVY);
            c.text(186, 305, 1, &ago, NAVY);
            c.right(527, 305, 1, &format!("{}% of list", price(d)), NAVY);
        } else {
            c.text(186, 305, 1, "Last 28 days", MUTED);
            c.right(
                527,
                305,
                1,
                &format!("Next news on day {}", today.next_news),
                MUTED,
            );
        }
    }

    // Show the cost of putting a purchase to work before a new founder
    // commits their last cash to the hardware itself.
    pub(super) fn tour_purchase(&self, after: &Game) -> Option<(String, Color)> {
        if self.g.tutorial != 1
            || self.shop_back.is_some()
            || self.g.run.is_some()
            || self.g.completed() != 2
            || !self.g.passed(0)
            || !self.g.passed(1)
        {
            return None;
        }
        let kind = after.goal();
        if after.lock(kind).is_some() {
            return None;
        }
        let plan = Plan {
            kind,
            curated: self.plan.curated,
            deep: self.plan.deep,
            ..Default::default()
        };
        if !after.training_fit(&plan).fits() {
            return None;
        }
        let q = after.forecast(plan);
        let cash = i64::from(after.cash);
        let buffer = after.cash_buffer();
        let amount = money(q.reserve.min(i64::from(i32::MAX)) as i32);
        let title = BRIEFS[kind].title;
        Some(if q.reserve > cash {
            (
                format!(
                    "{title} needs about {amount} with a paid review. You'd be {} short.",
                    money((q.reserve - cash) as i32)
                ),
                RED,
            )
        } else if q.reserve + i64::from(buffer) > cash {
            (
                format!(
                    "{title} needs about {amount}. Allow {} extra for a setback and two days of bills.",
                    money(buffer)
                ),
                GOLD,
            )
        } else {
            (
                format!("{title} needs about {amount} for setup, bills and a paid review."),
                SKY,
            )
        })
    }

    fn market_preview(&self, action: Action) -> Result<Game, String> {
        if let Buy(kind) = action {
            return Ok(self.g.proposed_purchase(kind, self.slot)?.after);
        }
        let mut after = self.g.clone();
        match action {
            Move => after.expand()?,
            Lease(choice) => after.lease(choice)?,
            _ => unreachable!(),
        };
        Ok(after)
    }

    fn draw_slots(&mut self, c: &mut Canvas) {
        let used = self.g.rigs.len();
        let capacity = SLOTS[self.g.office];
        c.panel(Rect(170, 353, 374, 196), INSET, BOX);
        c.text(186, 363, 4, &format!("Slots   {used}/{capacity}"), NAVY);
        c.right(527, 365, 2, &format!("{} CU owned", self.g.raw()), SKY);
        for i in 0..(used + 1).min(capacity) {
            let x = 186 + 174 * (i as i32 % 2);
            let y = 396 + 36 * (i as i32 / 2);
            let label = self.g.rigs.get(i).map_or_else(
                || "+  Empty slot".into(),
                |&k| format!("{}   {}", i + 1, KIT[k]),
            );
            self.button(
                c,
                Rect(x, y, 166, 30),
                &label,
                Slot(i),
                if self.slot == i { SKY } else { BOX },
            );
        }
        if capacity == 2 && !matches!(self.hot, Some(Buy(_))) {
            c.wrap(
                186,
                441,
                338,
                1,
                "Fit GPUs to add compute units (CU) to a PC. Select a machine here to trade it in at half list price.",
                MUTED,
            );
        } else if capacity > 2 && used < 4 {
            c.text(
                186,
                477,
                1,
                "Trade-ins pay half the original list price.",
                MUTED,
            );
        }
        if let Some(action @ (Buy(_) | Move | Lease(_))) = self.hot {
            let preview = self.market_preview(action);
            if matches!(action, Buy(_))
                && let Ok(after) = &preview
                && let Some(quote) = self.hardware_quote(after)
            {
                quote.draw(c);
            }
            if capacity == 2 && matches!(action, Buy(_)) {
                if let Ok(after) = &preview
                    && after.cash >= 0
                    && let Some((advice, ink)) = self.tour_purchase(after)
                {
                    c.paragraph(Rect(186, 441, 338, 64), 1, &advice, ink);
                } else {
                    c.wrap(186, 441, 338, 1, "Choose a slot to trade in its PC for half the list price. Fit GPUs to upgrade one card at a time.", MUTED);
                }
            }
            let after = match preview {
                Ok(after) => after,
                Err(reason) => return c.fit(186, 511, 340, 1, &reason, RED),
            };
            let (label, color) = if after.cash < 0 {
                (
                    format!(
                        "Need another {} in cash.",
                        money(after.cash.saturating_neg())
                    ),
                    RED,
                )
            } else if after.served() < self.g.served() {
                (
                    format!(
                        "Afterwards, {} CU of demand unmet",
                        after.load() - after.served()
                    ),
                    RED,
                )
            } else {
                let net = after.net();
                (
                    format!("Afterwards   {}    {} / day", money(after.cash), delta(net)),
                    if after.cash.saturating_add(net.saturating_mul(7)) < 0 {
                        RED
                    } else {
                        SKY
                    },
                )
            };
            c.fit(186, 511, 340, 1, &label, color);
            return;
        }
        let credit = self.g.trade_in(self.slot);
        let status = if self.shop_back.is_some() {
            "Hover a Buy button to check model fit".into()
        } else if credit > 0 {
            format!("Prices include {} trade-in", money(credit))
        } else {
            "New slot keeps all installed hardware".into()
        };
        c.text(186, 511, 1, &status, MUTED);
    }

    fn draw_facility(&mut self, c: &mut Canvas) {
        let current = self.g.office;
        let next = current + 1;
        c.panel(Rect(170, 561, 374, 149), INSET, BOX);
        c.text(186, 572, 4, OFFICES[current], NAVY);
        c.right(
            527,
            574,
            1,
            &format!("Rent {}/day", money(RENT[current])),
            MUTED,
        );
        if next < OFFICES.len() {
            let net = self.g.net() + RENT[current] - RENT[next];
            c.text(186, 598, 2, OFFICES[next], SKY);
            c.right(
                527,
                598,
                2,
                &format!("Net {}/day", delta(net)),
                if net < 0 { RED } else { MINT },
            );
            c.text(
                186,
                620,
                1,
                &format!(
                    "{} desks   /   {} slots   /   {} kW server room",
                    DESKS[next],
                    SLOTS[next],
                    frontier_lab::infrastructure::FEED[next][self.g.infra.feed]
                ),
                MUTED,
            );
            if net < 0 {
                c.text(186, 641, 1, "API income can help cover your rent.", GOLD);
            }
            self.button(
                c,
                Rect(186, 666, 341, 32),
                &format!("Move for {}", money(MOVE[current])),
                Move,
                if self.g.cash >= MOVE[current] {
                    GOLD
                } else {
                    BOX
                },
            );
        } else {
            c.wrap(
                186,
                611,
                338,
                1,
                "The office and server room share 6 machine slots. Upgrading an installed PC to a rack moves it to the server room.",
                MUTED,
            );
        }
    }

    fn draw_store(&mut self, c: &mut Canvas) -> Option<usize> {
        c.text(563, 162, 4, "Hardware store", NAVY);
        c.text(795, 165, 0, "CAPACITY", MUTED);
        c.text(902, 165, 0, "POWER / DAY", MUTED);
        let slot = if self.slot < self.g.rigs.len() {
            format!("Upgrade slot {}", self.slot + 1)
        } else {
            "Install in new slot".into()
        };
        c.center(1139, 165, 2, &slot, SKY);
        let old = self.g.rigs.get(self.slot).copied();
        let owned = self.g.machine_cu(self.slot);
        let mut detail = None;
        for k in 0..KIT.len() {
            let y = 194 + 53 * k as i32;
            let price = self.g.kit_cost(k, self.slot);
            let row = Rect(561, y, 706, 49);
            let button = Rect(1024, y + 7, 230, 36);
            let hovered = row.has(self.mouse);
            let show_detail = hovered && self.mouse.0 < 780;
            if show_detail {
                detail = Some(k);
            }
            c.panel(row, INSET, if hovered { BORDER } else { BOX });
            crate::scene::machine(c, k, 570, y + 2, 45);
            c.text(623, y + 3, 2, KIT[k], if show_detail { SKY } else { NAVY });
            if hovered && old.is_none_or(|old| old < k && owned < POWER[k]) {
                let extra = POWER[k] - owned;
                c.text(
                    623,
                    y + 25,
                    0,
                    &format!("+{extra} CU for {}", money(price)),
                    SKY,
                );
            } else if k >= 2 {
                c.text(
                    623,
                    y + 25,
                    0,
                    &format!(
                        "{} kW   /   {} GB each",
                        RACK_KW[k],
                        frontier_lab::infrastructure::RACK_GB[k]
                    ),
                    MUTED,
                );
            } else if old == Some(k) {
                c.text(
                    623,
                    y + 25,
                    0,
                    &format!(
                        "{} cards   /   {} GB max",
                        self.g.device_count(self.slot),
                        self.g.machine_gb(self.slot)
                    ),
                    MUTED,
                );
            } else {
                c.text(623, y + 25, 0, FEATURES[k].0, MUTED);
            }
            let (cu, bill) = self.machine_stats(k);
            c.text(795, y + 13, 2, &format!("{cu} CU"), NAVY);
            c.text(902, y + 13, 2, &money(self.g.power_rate(bill)), MUTED);
            if self.g.fitout[1] {
                c.text(954, y + 15, 0, "-20%", MINT);
            }
            if old.is_some_and(|old| old >= k || owned >= POWER[k]) {
                if old == Some(k) {
                    c.center(1139, y + 13, 2, "Installed", SKY);
                } else {
                    let retail = self.g.kit_cost(k, self.g.rigs.len());
                    c.center(
                        1139,
                        y + 13,
                        1,
                        &if hovered {
                            "No downgrades".into()
                        } else {
                            format!("Retail   {}", money(retail))
                        },
                        MUTED,
                    );
                }
            } else if let Some(gate) = self.g.hardware_gate(k) {
                let reason = gate.reason();
                if matches!(gate, HardwareGate::Office(_)) {
                    self.button(c, button, &reason, Show(Build), BOX);
                } else if matches!(gate, HardwareGate::Research(_)) {
                    self.button(c, button, &reason, Show(Research), BOX);
                } else {
                    c.center(1139, y + 13, 2, &reason, MUTED)
                }
            } else if self.g.draw_after(self.slot, k) > self.g.supply() {
                let need = self.g.draw_after(self.slot, k);
                let maximum = *frontier_lab::infrastructure::FEED[self.g.office]
                    .iter()
                    .max()
                    .unwrap();
                let dest = if need > maximum { Build } else { Power };
                self.button(c, button, &format!("Need {need} kW   >"), Show(dest), BOX);
            } else {
                self.button(
                    c,
                    button,
                    &format!("Buy   {}", money(price)),
                    Buy(k),
                    if self.g.cash >= price { MINT } else { BOX },
                );
            }
        }
        detail
    }

    fn draw_cloud(&mut self, c: &mut Canvas) {
        let active = self.g.market.lease_days > 0;
        let (units, rate) = if active {
            (self.g.cloud(), self.g.cloud_cost())
        } else {
            self.g.cloud_offer()
        };
        let days = if active {
            self.g.market.lease_days
        } else {
            LEASE_TERM
        };
        c.panel(Rect(561, 572, 706, 138), INSET, BOX);
        c.text(
            580,
            587,
            4,
            if active {
                "Cloud rental active"
            } else {
                "Rent cloud GPUs"
            },
            NAVY,
        );
        let duration = match days {
            1 => "1 day".to_string(),
            n => format!("{n} days"),
        };
        c.text(
            580,
            622,
            2,
            &format!(
                "+{units} CU   /   {} per day   /   {duration}{}",
                money(rate),
                if active { " left" } else { "" }
            ),
            SKY,
        );
        let (explanation, color) = if active {
            let mut local = self.g.clone();
            local.market = Default::default();
            if local.served() < local.load() {
                (
                    "Local GPUs alone cannot cover current API demand. Add GPUs or reduce demand.",
                    RED,
                )
            } else {
                (
                    "Your rate is fixed. Cancel to stop billing and return the rented capacity immediately.",
                    MUTED,
                )
            }
        } else if self.g.throttle > 0 {
            (
                "Cloud GPUs keep working at full speed while your cooling system is offline.",
                SKY,
            )
        } else {
            (
                "Speed up training or serve more users. Only owned GPUs count for project entry.",
                MUTED,
            )
        };
        c.wrap(580, 658, 423, 1, explanation, color);
        self.button(
            c,
            Rect(1024, 607, 230, 41),
            if active { "End rental" } else { "Start rental" },
            Lease(usize::from(!active)),
            if active { BOX } else { SKY },
        );
        c.center(
            1139,
            658,
            1,
            &format!("{} if kept to term", money(rate * days)),
            MUTED,
        );
    }
}
