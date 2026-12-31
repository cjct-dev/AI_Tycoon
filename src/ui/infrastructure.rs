//! PC workshop and physical site. All purchase previews use the same actions
//! as the simulation. The main lab clock is paused while a plan is open.
use super::*;
use frontier_lab::infrastructure::*;
use frontier_lab::market::quote;

impl App {
    pub(super) fn cards(&mut self, c: &mut Canvas, slot: usize) {
        if !self.g.pc(slot) {
            return;
        }
        let case = self.g.rigs[slot];
        let cards = self.g.sockets(slot);
        let sockets = SOCKETS[case];
        let bay = self.bay.min(sockets - 1);
        let fitted = cards[bay];
        let count = self.g.device_count(slot);
        let draw = self.g.pc_watts(slot);
        let price_index = quote(self.g.day).index;
        self.button(
            c,
            Rect(617, 78, 258, 40),
            "All machines    >",
            Show(Compute),
            BOX,
        );
        c.panel(Rect(170, 158, 380, 398), INSET, BOX);
        c.text(190, 176, 5, KIT[case], NAVY);
        c.right(530, 180, 2, &format!("Slot {}", slot + 1), MUTED);
        c.round(Rect(190, 219, 340, 123), 16, 0xdbe8f4);
        let name = if count > 1 {
            format!("gpu{case}{count}")
        } else {
            format!("gpu{case}")
        };
        let w = if case == 0 { 224 } else { 200 };
        art::paint(c, &name, 257 - w / 2, if case == 0 { 151 } else { 171 }, w);
        c.text(337, 237, 5, &format!("{} CU", self.g.machine_cu(slot)), SKY);
        c.text(337, 270, 2, &format!("{draw} / {} W", PSU[case]), NAVY);
        c.progress(
            Rect(337, 304, 168, 10),
            draw as f32 / PSU[case] as f32,
            if draw * 10 >= PSU[case] * 9 {
                GOLD
            } else {
                MINT
            },
        );
        c.text(190, 358, 1, "Choose a PCIe slot", MUTED);
        c.right(530, 358, 1, &format!("{count} / {sockets} fitted"), MUTED);
        for (j, &card) in cards[..sockets].iter().enumerate() {
            let r = Rect(190, 387 + j as i32 * 51, 340, 43);
            let over = self.hit(r, Bay(j));
            c.panel(
                r,
                if j == bay { 0xe2eeff } else { PAPER },
                if j == bay || over { SKY } else { BOX },
            );
            c.oval(213, r.1 + 21, 14, 14, if j == bay { SKY } else { MUTED });
            c.center(213, r.1 + 12, 1, &(j + 1).to_string(), PAPER);
            if let Some(card) = card {
                let gpu = CARDS[card];
                c.text(239, r.1 + 10, 2, gpu.name, NAVY);
                c.right(
                    513,
                    r.1 + 10,
                    1,
                    &format!("{} GB    /    {} CU", gpu.gb, gpu.cu),
                    SKY,
                );
            } else {
                c.text(239, r.1 + 10, 2, "+   Empty slot", MUTED);
            }
        }
        if sockets == 2 {
            self.button(
                c,
                Rect(190, 489, 340, 41),
                &format!("Larger case   /   {}", money(self.g.rehouse_cost())),
                Rehouse,
                BOX,
            );
        }
        c.text(576, 161, 5, "Graphics cards", NAVY);
        c.right(
            1265,
            165,
            2,
            &format!("Daily quote   {price_index}% of list"),
            SKY,
        );
        let credit = fitted.map_or(0, |id| CARDS[id].trade_in());
        let note = if let Some(card) = fitted {
            format!(
                "Slot {}    /    Replace {} with a {} trade-in credit",
                bay + 1,
                CARDS[card].name,
                money(credit)
            )
        } else {
            format!(
                "Slot {}    /    Add a card without replacing the others",
                bay + 1
            )
        };
        c.text(576, 198, 2, &note, MUTED);
        let mut preview = None;
        for (id, gpu) in CARDS.iter().enumerate() {
            let y = 234 + id as i32 * 110;
            let rect = Rect(573, y, 695, 101);
            let lock = self.g.card_lock(slot, bay, id);
            let over = rect.has(self.mouse);
            c.panel(
                rect,
                if over { 0xe7f4fa } else { INSET },
                if over { SKY } else { BOX },
            );
            art::paint(c, &format!("gpuCard{id}"), 578, y + 4, 159);
            c.text(756, y + 19, 5, gpu.name, NAVY);
            c.text(
                756,
                y + 56,
                2,
                &format!("{} CU   /   {} GB   /   {} W", gpu.cu, gpu.gb, gpu.watts),
                MUTED,
            );
            if let Some(why) = lock {
                c.center(
                    1147,
                    y + 39,
                    2,
                    &why,
                    if fitted == Some(id) { MINT } else { MUTED },
                );
            } else {
                let price = self.g.card_cost(slot, bay, id);
                let inc = gpu.cu - fitted.map_or(0, |old| CARDS[old].cu);
                self.button(
                    c,
                    Rect(1047, y + 16, 201, 40),
                    &format!("Fit for {}", money(price)),
                    FitCard(id),
                    if self.g.cash < price { BOX } else { MINT },
                );
                c.center(
                    1147,
                    y + 66,
                    1,
                    &format!(
                        "+{inc} CU   /   +{} W",
                        gpu.watts - fitted.map_or(0, |old| CARDS[old].watts)
                    ),
                    SKY,
                );
                if over {
                    preview = Some(id)
                }
            }
        }
        c.panel(Rect(170, 571, 1098, 139), INSET, BOX);
        let (title, body, ink) = if let Some(id) = preview {
            match self.g.proposed_card(slot, bay, id) {
                Ok(change) => {
                    let after = change.after;
                    let short = after.cash.saturating_neg().max(0);
                    let title = if short > 0 {
                        format!(
                            "Need another {} to fit this card    /    {} CU after fitting",
                            money(short),
                            after.raw()
                        )
                    } else {
                        format!(
                            "{} CU owned    /    {} GB largest GPU    /    {} per day",
                            after.raw(),
                            after.device_memory(),
                            delta(after.net())
                        )
                    };
                    let (body, ink) = if let Some(q) = self.hardware_quote(&after) {
                        (q.workshop(after.cash), MINT)
                    } else if short == 0
                        && let Some((advice, ink)) = self.tour_purchase(&after)
                    {
                        (
                            format!("{} left after fitting. {advice}", money(after.cash)),
                            ink,
                        )
                    } else {
                        let funds = if short == 0 {
                            format!("After fitting you would have {} left.", money(after.cash))
                        } else {
                            "Check your finances before upgrading.".to_string()
                        };
                        (
                            format!(
                                "{funds} Local power and support would cost {} a day, up from {}.",
                                money(after.power()),
                                money(self.g.power())
                            ),
                            MINT,
                        )
                    };
                    (title, body, if short > 0 { RED } else { ink })
                }
                Err(s) => ("Check your funds".into(), s, RED),
            }
        } else if self.hot == Some(Rehouse) {
            ("Keep your cards".into(),"Move them to a tower with 3 sockets and 750 W for GPUs. Case power costs $2 more per day. The tower comes without extra cards.".into(),SKY)
        } else if self.g.tutorial == 1 && self.g.raw() < 3 && count == sockets {
            ("Trade in a Pico 6".into(),"Both sockets are full. Select a Pico 6, then fit a Studio 12. You get credit for the old card and gain 1 CU.".into(),SKY)
        } else if self.g.tutorial == 1 && self.g.raw() == 2 {
            ("One more CU to go".into(),"Fit a Pico 6 in a free socket for the lowest cost. The Studio 12 has more memory for larger models.".into(),SKY)
        } else if self.g.raw() < 3 && self.g.tutorial == 1 {
            ("Next job needs 3 owned CU".into(), "Fit a Studio 12 in the free socket. The two cards can split batches. Each one still needs enough memory for its own work.".into(),SKY)
        } else {
            ("Memory and compute".into(),"More cards can process more examples at once. Each card has its own video memory (VRAM). A larger card helps a model fit. The watt limit is for GPUs only.".into(),NAVY)
        };
        c.fit(191, 586, 791, 4, &title, ink);
        c.paragraph(Rect(191, 622, 764, 72), 2, &body, MUTED);
        if fitted.is_some() && count > 1 {
            self.button(
                c,
                Rect(986, 591, 260, 43),
                &format!("Sell for {}", money(credit)),
                Show(SellCard(slot, bay)),
                BOX,
            );
        }
        self.button(
            c,
            Rect(986, 646, 260, 43),
            if self.shop_back.is_some() {
                "Back to model"
            } else {
                "Back to the lab"
            },
            Show(self.shop_back.unwrap_or(Home)),
            SKY,
        );
    }

    pub(super) fn power_panel(&mut self, c: &mut Canvas) {
        self.button(
            c,
            Rect(499, 78, 119, 40),
            "History",
            Era(origins::Command::Start),
            BOX,
        );
        let site = self.g.office;
        if site == 0 {
            art::paint(c, "roomData1_565", 203, 177, 565);
            c.text(791, 224, 5, "Make space for racks", NAVY);
            c.paragraph(Rect(791,276,444,208),4,"The loft supports desktop PCs and towers. Move to the research floor for a dedicated equipment room with an 8 kW electrical and cooling budget.",MUTED);
            self.button(
                c,
                Rect(789, 488, 423, 48),
                "See office upgrades",
                Show(Build),
                SKY,
            );
            return;
        }
        let demand = self.g.rack_demand();
        let supply = self.g.supply();
        let tier = self.g.infra.feed;
        let next = self.g.next_feed();
        let free = supply - demand;
        let count = self.g.rigs.iter().filter(|&&k| k >= 2).count();
        self.button(
            c,
            Rect(628, 78, 250, 40),
            "View server room    >",
            Room(true),
            SKY,
        );
        c.panel(Rect(170, 158, 486, 394), INSET, BOX);
        c.text(191, 174, 5, OFFICES[site], NAVY);
        c.right(635, 179, 2, &format!("{count} racks"), MUTED);
        art::paint(c, &format!("roomData{site}_416"), 204, 204, 416);
        c.text(
            191,
            468,
            2,
            &format!("{demand} of {supply} kW in use"),
            NAVY,
        );
        c.right(
            635,
            468,
            2,
            &format!("{free} kW free"),
            if free < 2 { GOLD } else { MINT },
        );
        c.progress(
            Rect(191, 508, 444, 13),
            demand as f32 / supply as f32,
            if free < 2 { GOLD } else { SKY },
        );
        c.text(683, 163, 4, "Room upgrades", NAVY);
        c.right(1265, 166, 1, "Offices have a separate PC circuit", MUTED);
        for (i, &kw) in FEED[site].iter().enumerate() {
            if kw == 0 {
                continue;
            }
            let y = 204 + i as i32 * 88;
            let current = tier == i;
            c.panel(
                Rect(680, y, 588, 79),
                if current { 0xe1f6ee } else { INSET },
                if current { MINT } else { BOX },
            );
            c.text(
                698,
                y + 12,
                4,
                FEED_NAMES[i],
                if current { MINT } else { NAVY },
            );
            c.text(
                698,
                y + 43,
                1,
                &format!("{kw} kW   /   {} per day", money(SERVICE[i])),
                MUTED,
            );
            if next == Some(i) {
                self.button(
                    c,
                    Rect(1025, y + 18, 224, 41),
                    &format!("Fit    {}", money(UPGRADE[i])),
                    UpgradeFeed,
                    if self.g.cash >= UPGRADE[i] { SKY } else { BOX },
                );
            } else {
                let label = if current {
                    "In service".to_string()
                } else if i < tier {
                    "Included".into()
                } else {
                    format!("Then   {}", money(UPGRADE[i]))
                };
                c.right(1245, y + 27, 2, &label, if current { MINT } else { MUTED });
            }
        }
        if site == 1 {
            c.wrap(
                695,
                483,
                548,
                2,
                "Move to campus for larger feeds. Upgrades move with you.",
                MUTED,
            );
        }
        c.panel(Rect(170, 569, 1098, 141), INSET, BOX);
        let note = if self.hot == Some(UpgradeFeed)
            && let Some(n) = next
        {
            format!(
                "Adds {} kW and {} per day to support. Cash after fitting would be {}. Power limits apply to peak rack demand even when idle.",
                FEED[site][n] - supply,
                money(SERVICE[n] - SERVICE[tier]),
                money(self.g.cash - UPGRADE[n])
            )
        } else {
            format!(
                "Racks reserve peak power and cooling. Today's bill includes {} for hardware after cooling savings and {} for the room. The cooling plant cuts the hardware bill by 20%.",
                money(self.g.power() - self.g.feed_service()),
                money(self.g.feed_service())
            )
        };
        c.text(191, 586, 4, "Power and heat", NAVY);
        c.paragraph(Rect(191, 622, 767, 76), 2, &note, MUTED);
        self.button(
            c,
            Rect(990, 590, 254, 43),
            "Shop computers",
            Show(Compute),
            SKY,
        );
        self.button(
            c,
            Rect(990, 645, 254, 43),
            "Build & expand",
            Show(Build),
            BOX,
        );
    }
}
