//! Hosting operations, with live forecasts for every change to an endpoint.
use super::benchmarks::offer_terms;
use super::*;
use frontier_lab::{
    benchmarks::offer,
    serving::{API_LIMIT, ApiBill, PRICE_NAMES},
};

impl App {
    pub(super) fn serving(&mut self, c: &mut Canvas) {
        if self.forced() == Home {
            self.button(
                c,
                Rect(461, 78, 114, 41),
                "History",
                Era(origins::Command::Start),
                BOX,
            );
        }
        let bills = self.g.api_bills();
        let count = bills.len();
        let income = bills.iter().map(|bill| bill.earned).sum();
        let loss = bills.iter().map(|bill| bill.potential - bill.earned).sum();
        self.service_header(c, income, loss);
        if count == 0 {
            self.first_api(c);
            return;
        }
        c.text(
            185,
            274,
            0,
            &format!("LIVE APIS    {count} / {API_LIMIT}"),
            MUTED,
        );
        for (x, label) in [
            (396, "QUALITY"),
            (471, "DAYS LEFT"),
            (552, "DEMAND"),
            (652, "PAID / DAY"),
            (782, "PRICE"),
            (912, "FORMAT"),
            (1049, "INFERENCE"),
        ] {
            c.center(x, 274, 0, label, MUTED);
        }
        let stride = if count <= 3 { 64 } else { 344 / count as i32 };
        let mut hover = None;
        for (i, bill) in bills.iter().enumerate() {
            let row = Rect(170, 297 + i as i32 * stride, 1100, stride - 5);
            self.api_row(c, row, i, bill);
            if row.has(self.mouse) {
                hover = Some(i);
            }
        }
        if count <= 3 {
            self.api_aging(c, 304 + stride * count as i32);
        }
        self.service_forecast(c, income, hover.map(|i| (i, &bills[i])));
    }

    fn service_header(&mut self, c: &mut Canvas, income: i32, loss: i32) {
        let (load, served, capacity) = (self.g.load(), self.g.served(), self.g.capacity());
        let fitting = if self.g.fitting() {
            self.g.training()
        } else {
            0
        };
        let idle = capacity - served - fitting;
        let net = income - self.g.expenses();
        let fraction = served as f32 / load.max(1) as f32;
        c.panel(Rect(170, 158, 396, 105), INSET, BOX);
        c.text(186, 168, 4, "Requests served", NAVY);
        c.right(
            548,
            168,
            4,
            &format!("{served} / {load} CU"),
            if served < load { RED } else { MINT },
        );
        let meter = Rect(186, 204, 362, 12);
        c.round(
            meter,
            6,
            if served < load {
                mix(INSET, RED, 100)
            } else {
                BORDER
            },
        );
        c.round(
            Rect(
                meter.0,
                meter.1,
                (meter.2 as f32 * fraction).round() as i32,
                meter.3,
            ),
            6,
            MINT,
        );
        c.text(
            186,
            227,
            1,
            &format!("{capacity} CU total   /   {fitting} fitting   /   {idle} idle"),
            MUTED,
        );

        c.panel(Rect(578, 158, 337, 105), INSET, BOX);
        c.text(594, 168, 4, "API revenue", NAVY);
        c.right(899, 168, 4, &format!("{}/day", money(income)), MINT);
        if self.g.won {
            c.fit(594, 201, 148, 1, &format!("Net {}/day", delta(net)), NAVY);
            c.right(
                899,
                201,
                0,
                &format!(
                    "Rates {}%   /   Next {}%",
                    self.g.service_market(),
                    self.g.service_market_next()
                ),
                SKY,
            );
        } else {
            c.text(594, 201, 2, &format!("Lab net   {}/day", delta(net)), NAVY);
        }
        let (status, color) = if served < load {
            (
                format!("Losing {} and 1 reputation per day", money(loss)),
                RED,
            )
        } else if self.g.apis.iter().any(|a| a.paying_days(&self.g) == 0) {
            ("Retire or refresh stale APIs.".into(), GOLD)
        } else if self.g.apis.iter().any(|a| a.paying_days(&self.g) <= 30) {
            ("An API has 30 or fewer paying days left.".into(), GOLD)
        } else if load == 0 {
            ("No customer traffic yet.".into(), MUTED)
        } else {
            ("All requests covered today.".into(), MINT)
        };
        c.fit(594, 227, 305, 1, &status, color);

        c.panel(Rect(927, 158, 343, 105), INSET, BOX);
        c.text(943, 168, 4, "Training reserve", NAVY);
        c.right(1254, 168, 4, &format!("{} CU now", self.g.reserved()), SKY);
        c.fit(
            943,
            195,
            314,
            1,
            if self.g.priority {
                "Half or 1 CU per fitting job, if higher."
            } else {
                "1 CU per fitting job, up to capacity."
            },
            MUTED,
        );
        self.button(
            c,
            Rect(943, 220, 152, 30),
            if self.g.priority {
                "Use minimum"
            } else {
                "Reserve half"
            },
            Priority,
            BOX,
        );
        self.button(
            c,
            Rect(1104, 220, 150, 30),
            "Add compute",
            Show(Compute),
            SKY,
        );
    }

    fn first_api(&mut self, c: &mut Canvas) {
        c.panel(Rect(170, 281, 1100, 429), INSET, BOX);
        c.panel(Rect(213, 322, 329, 349), PANEL, BOX);
        for (j, (image, label, note)) in [
            (1, "Customer", "Sends a request"),
            (4, "Your API", "Runs the model"),
            (5, "Daily income", "Paid per response"),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 335 + j as i32 * 111;
            if j > 0 {
                for step in 0..3 {
                    c.oval(287, y - 15 + step * 7, 2, 2, BORDER);
                }
            }
            icon(c, image, 237, y, 100);
            c.text(354, y + 22, 4, label, NAVY);
            c.text(354, y + 52, 1, note, MUTED);
        }
        let (title, advice) = if self.g.contract_secured() {
            (
                "Target secured",
                format!(
                    "Your contract pays {} on day {}. You can run other projects or leave these machines free until then.",
                    money(self.g.contract_award()),
                    self.g.deadline
                ),
            )
        } else if self.g.contract_out_of_time() {
            (
                "Too few days left",
                format!(
                    "Set aside up to {} for the missed contract. The next client arrives on day {}.",
                    money(self.g.contract_penalty()),
                    self.g.deadline
                ),
            )
        } else if self.g.won {
            let (kind, score, days) = self.g.challenge();
            (
                self.g.contract_name(),
                format!(
                    "Host a fresh {} scoring {score} or better. Meet the service requirement for {days} days by day {}. {}.",
                    BRIEFS[kind].title,
                    self.g.deadline,
                    self.g.contract_condition()
                ),
            )
        } else {
            (
                "Host an API",
                "An API lets customers request predictions from your model. Hosting pays less up front than licensing, then earns money for each request you can serve.".to_owned(),
            )
        };
        c.text(593, 341, 6, title, NAVY);
        c.wrap(593, 394, 574, 3, &advice, MUTED);
        c.wrap(
            593, 487, 574, 3,
            "Choose Host API after evaluation. Check Benchmarks for daily bonuses. Clients pay extra when your price, quality and speed meet their needs.",
            MUTED,
        );
        self.button(
            c,
            Rect(593, 592, 228, 43),
            if self.g.run.is_some() {
                "View current run"
            } else {
                "View projects"
            },
            Show(Projects),
            MINT,
        );
    }

    fn api_row(&mut self, c: &mut Canvas, row: Rect, slot: usize, bill: &ApiBill) {
        let api = self.g.apis[slot].clone();
        let brief = &BRIEFS[api.kind];
        let expanded = row.3 >= 52;
        let mid = row.1 + row.3 / 2;
        let y = mid - if expanded { 21 } else { 11 };
        let fading = bill.potential * 4 < bill.fresh * 3;
        let short = bill.earned < bill.potential;
        let remaining = api.paying_days(&self.g);
        let stale = remaining == 0;
        let bonus = self.g.client_bonus(&api);
        self.hit(Rect(row.0, row.1, 545, row.3), Show(Benchmarks(api.kind)));
        let status = if short {
            RED
        } else if fading {
            GOLD
        } else {
            MINT
        };
        let contract = self.g.won && self.g.challenge().0 == api.kind;
        let fill = if row.has(self.mouse) {
            mix(INSET, SKY, 13)
        } else if contract {
            mix(INSET, GOLD, 12)
        } else {
            INSET
        };
        c.panel(row, fill, if row.has(self.mouse) { BORDER } else { BOX });
        c.round(Rect(170, row.1 + 9, 4, row.3 - 18), 2, status);
        let size = if expanded { 38 } else { 31 };
        job(c, api.kind, 196 - size / 2, mid - size / 2, size);
        c.fit(219, y, 138, 2, brief.title, NAVY);
        c.center(
            396,
            y,
            2,
            &api.score.to_string(),
            if api.score < brief.target { GOLD } else { NAVY },
        );
        c.center(
            471,
            y,
            2,
            &format!("{remaining}d"),
            if remaining <= 30 { GOLD } else { MUTED },
        );
        c.center(552, y, 2, &format!("{} CU", self.g.api_load(&api)), SKY);
        if stale {
            c.center(652, y, 2, "$0   Stale", GOLD);
        } else {
            c.center(
                652,
                y,
                2,
                &money(bill.earned),
                if short { RED } else { MINT },
            );
        }
        if expanded {
            let design = api.plan().design();
            c.fit(
                219,
                mid + 2,
                138,
                0,
                if api.student {
                    "Distilled student"
                } else {
                    design.name
                },
                MUTED,
            );
            c.center(396, mid + 2, 0, &format!("Goal {}", brief.target), MUTED);
            c.progress(
                Rect(444, mid + 10, 54, 6),
                bill.potential as f32 / bill.fresh.max(1) as f32,
                if fading { GOLD } else { MINT },
            );
            c.center(552, mid + 2, 0, "Requested", MUTED);
            if bonus > 0 && !short {
                c.center(652, mid + 2, 0, &format!("incl. +{bonus}%"), MINT);
            } else {
                c.center(
                    652,
                    mid + 2,
                    0,
                    &format!("of {}", money(bill.potential)),
                    MUTED,
                );
            }
        }
        let h = (row.3 - 8).min(36);
        let button = |x, w| Rect(x, mid - h / 2, w, h);
        self.button(
            c,
            button(724, 115),
            PRICE_NAMES[api.price],
            Price(slot),
            if bonus > 0 {
                MINT
            } else if api.price == 1 {
                BOX
            } else {
                SKY
            },
        );
        if self.g.tech[6] || api.compact {
            self.button(
                c,
                button(847, 129),
                if api.compact {
                    "Quantized"
                } else {
                    "Full precision"
                },
                Compact(slot),
                if api.compact { LILAC } else { BOX },
            );
        } else {
            self.button(c, button(847, 129), "Research", Show(InferenceTech), BOX);
        }
        let active = self.g.inference[api.kind].count_ones();
        let label = if active == 0 {
            "Tune".to_owned()
        } else {
            format!("Tune   ({active})")
        };
        self.button(
            c,
            button(984, 130),
            &label,
            Show(Inference(slot)),
            if active == 0 { BOX } else { MINT },
        );
        self.button(c, button(1122, 133), "Retire", Show(Retire(slot)), BOX);
    }

    fn api_aging(&mut self, c: &mut Canvas, y: i32) {
        let curve = self.g.aging_curve();
        let height = 635 - y;
        let baseline = 598;
        c.panel(Rect(170, y, 1100, height), INSET, BOX);
        c.text(188, y + 9, 4, "Daily client offers", NAVY);
        c.right(607, y + 12, 1, "Click for targets", MUTED);
        let count = self.g.apis.len();
        let stride = if count < 3 { 40 } else { 31 };
        for i in 0..count {
            let api = &self.g.apis[i];
            let kind = api.kind;
            let deal = offer(kind);
            let (status, ink) = if api.paying_days(&self.g) == 0 {
                ("Stale", GOLD)
            } else if self.g.client_bonus(api) > 0 {
                ("Active", MINT)
            } else {
                ("Check", SKY)
            };
            let r = Rect(185, y + 39 + i as i32 * stride, 424, stride - 4);
            let over = self.hit(r, Show(Benchmarks(kind)));
            c.round(r, 8, if over { mix(PAPER, ink, 25) } else { PAPER });
            let top = r.1 + (r.3 - 20) / 2;
            c.fit(195, top, 158, 2, BRIEFS[kind].client, NAVY);
            c.text(
                356,
                top,
                2,
                &format!("{} +{}%", PRICE_NAMES[deal.price()], deal.bonus()),
                ink,
            );
            c.right(598, top, 2, &format!("{status}   >"), ink);
        }
        if count < 3 {
            let top = y + 44 + count as i32 * stride;
            c.paragraph(
                Rect(188, top, 414, 63),
                1,
                "Earn a bonus on each served call by meeting the client's price, speed and quality targets. A green price means the bonus is active.",
                MUTED,
            );
            if count == 1 {
                let advice = if self.g.tech[8] {
                    "Monitoring slows future losses. Host a new version to restore demand."
                } else {
                    "Monitoring halves future losses. Only a new deployment restores lost demand."
                };
                c.wrap(188, top + 78, 407, 1, advice, SKY);
            }
        }
        c.rect(627, y + 17, 1, height - 34, BORDER);
        c.text(649, y + 9, 4, "API revenue as models age", NAVY);
        c.right(1246, y + 12, 1, "At today's rates", MUTED);
        for (i, value) in curve.into_iter().enumerate() {
            let x = 696 + 121 * i as i32;
            let h = ((height - 111) as f32 * value as f32 / curve[0].max(1) as f32).round() as i32;
            let col = if i == 0 { MINT } else { SKY };
            c.round(Rect(x - 31, baseline - h, 62, h), 7, mix(INSET, col, 202));
            c.center(x, baseline - h - 24, 2, &money(value), col);
            let label = if i == 0 {
                "Today".into()
            } else {
                format!("+{} days", i * 30)
            };
            c.center(x, baseline + 6, 0, &label, MUTED);
        }
    }

    fn service_forecast(&self, c: &mut Canvas, income: i32, row: Option<(usize, &ApiBill)>) {
        c.panel(Rect(170, 647, 1100, 64), INSET, BOX);
        let mut title = "Adjust a live API".to_owned();
        let mut description = "Click a model to see its daily offer. Click its price to change demand. Tune the service to earn the client bonus.".to_owned();
        let mut stat = String::new();
        let mut color = SKY;
        if let Some(action @ (Price(_) | Compact(_) | Show(Retire(_)) | Priority)) = self.hot {
            let mut after = self.g.clone();
            match preview_change(&mut after, action) {
                Ok((headline, note)) => {
                    title = headline;
                    description = note;
                    let revenue = after.income();
                    let change = revenue - income;
                    let (served, load) = (after.served(), after.load());
                    stat = format!(
                        "API revenue   {}/day   ({})     {served} / {load} CU served",
                        money(revenue),
                        delta(change)
                    );
                    color = if served < load {
                        RED
                    } else if change < 0 {
                        GOLD
                    } else {
                        MINT
                    };
                    if self.g.won && self.g.contract_status() != after.contract_status() {
                        if after.contract_ready() {
                            description = format!(
                                "This change qualifies for {} today.",
                                self.g.contract_name()
                            );
                        } else if self.g.contract_ready() {
                            description = format!(
                                "This would pause progress on {}. {}.",
                                self.g.contract_name(),
                                after.contract_status()
                            );
                            color = RED;
                        } else {
                            description = format!(
                                "{} would still need attention. {}.",
                                self.g.contract_name(),
                                after.contract_status()
                            );
                        }
                    }
                }
                Err(reason) => {
                    title = "Keep the current format".into();
                    description = reason;
                    color = GOLD;
                }
            }
        } else if let Some(Show(Inference(i))) = self.hot {
            if let Some(stats) = self.g.inference_stats(i) {
                title = format!("Tune {}", BRIEFS[self.g.apis[i].kind].title);
                stat = format!(
                    "{} CU   /   {} ms to first result   /   {} {}",
                    stats.load, stats.first_ms, stats.rate, stats.unit
                );
                description = format!("Client offer    /    {}", offer_terms(self.g.apis[i].kind));
            }
        } else if let Some((i, bill)) = row {
            let api = &self.g.apis[i];
            title = format!(
                "{}   /   {}",
                BRIEFS[api.kind].title, BRIEFS[api.kind].client
            );
            stat = format!(
                "Paid {}    /    Full service {}    /    New version {}",
                money(bill.earned),
                money(bill.potential),
                money(bill.fresh)
            );
            description = if api.paying_days(&self.g) == 0 {
                format!(
                    "This API still needs {} CU but earns nothing. Retire it or train and host a fresh version.",
                    self.g.api_load(api)
                )
            } else if self.hot == Some(Show(InferenceTech)) {
                "Research Quantization to serve a model at lower precision. It costs 4 quality points and cuts demand roughly in half.".into()
            } else {
                let open = if self.g.library.public(api.kind).is_some() {
                    "    /    Open source -15%"
                } else {
                    ""
                };
                format!(
                    "Age {} days    /    {} paying days left{open}    /    Offer    {}",
                    api.age,
                    api.paying_days(&self.g),
                    offer_terms(api.kind),
                )
            };
        } else if let Some(Show(Benchmarks(kind))) = self.hot {
            title = format!("{}    /    {}", BRIEFS[kind].client, BRIEFS[kind].title);
            stat = "View client benchmarks".into();
            description = format!("Daily offer    /    {}", offer_terms(kind));
        } else if self.g.won && Rect(578, 158, 337, 105).has(self.mouse) {
            title = "Competition affects API prices".into();
            stat = format!(
                "Current rates   {}%    /    Next period   {}%",
                self.g.service_market(),
                self.g.service_market_next()
            );
            description = "New competitors can lower rates every 60 days. Retire stale APIs or host fresh versions to earn revenue again.".into();
        } else if self.g.contract_secured() && !self.g.run.as_ref().is_some_and(|r| r.phase() == 6)
        {
            title = "Target secured".into();
            stat = format!(
                "{} due on day {}",
                money(self.g.contract_award()),
                self.g.deadline
            );
            color = MINT;
            description = "You can retire, replace or tune APIs without losing this award. A new contract starts on the payment date.".into();
        } else if self.g.won && !self.g.run.as_ref().is_some_and(|r| r.phase() == 6) {
            let (kind, score, days) = self.g.challenge();
            title = format!(
                "{}   /   {}",
                self.g.contract_name(),
                self.g.contract_status()
            );
            stat = format!(
                "{} / {days} days earned     Due day {}",
                self.g.reliable_days, self.g.deadline
            );
            color = if self.g.contract_ready() && !self.g.contract_out_of_time() {
                MINT
            } else {
                GOLD
            };
            description = format!(
                "{}   /   Quality {score}+   /   Age below 60 days   /   {}",
                BRIEFS[kind].title,
                self.g.contract_condition()
            );
        } else if self.g.apis.len() == API_LIMIT {
            title = format!("All {API_LIMIT} API slots are in use");
            description = "Retire an API before hosting a different model. Hosting a new version of an existing API replaces the old one in its slot.".into();
        } else if self.g.served() < self.g.load() {
            title = "Requests are going unanswered".into();
            description = "Rent GPUs or reduce demand to protect your reputation. Hover over a price or format to see how a change would affect every API.".into();
        } else if self.g.apis.iter().any(|a| a.paying_days(&self.g) <= 30) {
            title = "Customer demand is fading".into();
            description =
                "Only a new deployment restarts sales. Retire a stale API to free its compute."
                    .into();
        } else if self.g.apis.len() >= 4 {
            description = "Click a model for its offer. Green prices earn a bonus. Days left shows how long this version can earn at today's rates.".into();
        }
        c.fit(186, 656, 1050 - width(2, &stat), 2, &title, NAVY);
        c.right(1253, 656, 2, &stat, color);
        c.fit(186, 681, 1068, 1, &description, MUTED);
    }
}

/// Apply the same operation as a click to a private copy of the lab.
fn preview_change(after: &mut Game, action: Action) -> Result<(String, String), String> {
    match action {
        Price(i) => {
            after.cycle_price(i)?;
            let api = &after.apis[i];
            let bonus = after.client_bonus(api);
            let preference = match api.price {
                0 => "More calls. Buyers value throughput.",
                1 => "Buyers value both speed and throughput.",
                _ => "Fewer calls. Buyers value quick replies.",
            };
            let explanation = if api.paying_days(after) == 0 {
                "Demand has ended. Train and host a new version.".into()
            } else if bonus > 0 {
                format!("Includes a +{bonus}% client bonus on each served call.")
            } else {
                format!("Client offer    /    {}", offer_terms(api.kind))
            };
            Ok((
                format!("Switch to {} pricing", PRICE_NAMES[api.price]),
                format!(
                    "{} CU needed. {preference} {explanation}",
                    after.api_load(api)
                ),
            ))
        }
        Compact(i) => {
            after.toggle_compact(i)?;
            let api = &after.apis[i];
            let (title, effect) = if api.compact {
                (
                    "Quantize this model",
                    "Using fewer bits per weight costs 4 quality points.",
                )
            } else {
                ("Restore full precision", "Restore 4 quality points.")
            };
            Ok((
                title.into(),
                format!(
                    "{effect} This API would score {} and need {} CU.",
                    api.score,
                    after.api_load(api)
                ),
            ))
        }
        Priority => {
            after.priority = !after.priority;
            Ok((
                "Change training reserve".into(),
                "Reserving more compute can speed up fitting but leave fewer resources for paying customers.".into(),
            ))
        }
        Show(Retire(i)) => {
            after.retire(i)?;
            Ok((
                "Retire this API".into(),
                "Hosting it again requires another training run.".into(),
            ))
        }
        _ => unreachable!(),
    }
}

#[cfg(test)]
mod tests;
