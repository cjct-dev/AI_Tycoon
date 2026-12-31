use super::*;
mod activity;
mod objective;

impl App {
    pub(super) fn hud(&mut self, c: &mut Canvas, t: f32) {
        c.card(Rect(18, 12, 1404, 69));
        let name_rect = Rect(24, 18, 253, 56);
        if self.hit(name_rect, Show(Profile)) && self.page == Home {
            c.round(name_rect, 16, INSET)
        }
        icon(
            c,
            frontier_lab::company::LOGOS[self.g.company.logo],
            30,
            17,
            59,
        );
        let name = &self.g.company.name;
        let mut f = 6;
        while f > 0 && width(f, name) > 177 {
            f -= 1;
        }
        c.fit(97, 42 - SIZES[f] / 2, 177, f, name, NAVY);

        let net = self.g.net();
        let balance = self.g.cash;
        let metrics = [
            (
                291,
                5,
                "Cash",
                money(balance),
                if balance < 0 { RED } else { MINT },
                Ledger,
            ),
            (
                535,
                10,
                "Reputation",
                format!("{} / 100", self.g.rep),
                NAVY,
                Reputation,
            ),
            (
                706,
                11,
                "Compute",
                format!("{} CU", self.g.capacity()),
                NAVY,
                Compute,
            ),
            (
                872,
                3,
                "Research",
                format!("{} RP", self.g.science),
                NAVY,
                Research,
            ),
        ];
        for (x, i, label, value, color, page) in metrics {
            c.rect(x - 8, 28, 1, 37, BORDER);
            let over = self.hit(
                Rect(x - 4, 19, if i == 5 { 236 } else { 150 }, 56),
                Show(page),
            );
            if over && self.page == Home {
                c.round(
                    Rect(x - 4, 18, if i == 5 { 236 } else { 150 }, 56),
                    15,
                    INSET,
                )
            }
            icon(c, i, x + 3, 24, 44);
            c.text(x + 52, 22, 0, label, MUTED);
            c.fit(x + 52, 40, if i == 5 { 87 } else { 109 }, 5, &value, color);
        }
        let d = format!("{}/d", delta(net));
        let d = if width(0, &d) > 75 {
            let (scale, unit) = if net.unsigned_abs() >= 1_000_000 {
                (1_000_000., "M")
            } else {
                (1_000., "k")
            };
            format!(
                "{}${:.1}{unit}/d",
                if net > 0 { "+" } else { "-" },
                net.unsigned_abs() as f64 / scale
            )
        } else {
            d
        };
        let accent = if net < 0 { RED } else { MINT };
        if width(0, &d) <= 75 {
            let x = 515 - width(0, &d);
            c.round(
                Rect(x - 6, 34, width(0, &d) + 12, 25),
                10,
                mix(PAPER, accent, 25),
            );
            c.text(x, 38, 0, &d, accent);
        }
        c.rect(1032, 28, 1, 37, BORDER);
        c.center(
            1096,
            21,
            0,
            if self.playing() { "RUNNING" } else { "PAUSED" },
            if self.playing() { MINT } else { GOLD },
        );
        let day = format!("Day {}", self.g.day);
        c.center(
            1096,
            40,
            if width(5, &day) > 114 { 2 } else { 5 },
            &day,
            NAVY,
        );
        for (i, n) in [0, 1, 3, 8].into_iter().enumerate() {
            let r = Rect(1161 + i as i32 * 49, 26, 44, 39);
            let selected = if self.page == Home {
                self.speed == n
            } else {
                n == 0
            };
            self.button(
                c,
                r,
                ["", "1x", "3x", "8x"][i],
                Speed(n),
                if selected {
                    if i == 0 { NAVY } else { MINT }
                } else {
                    BOX
                },
            );
            if i == 0 {
                for dx in [15, 24] {
                    c.round(
                        Rect(r.0 + dx, r.1 + 11, 5, 17),
                        2,
                        if selected { PAPER } else { NAVY },
                    )
                }
            }
        }
        self.menu_button(c, 1364, 26);

        let office = self.g.office;
        let loc = if self.room {
            "Server room"
        } else {
            OFFICES[office]
        };
        let w = width(2, loc) + 98;
        let over = self.hit(
            Rect(23, 101, w, 39),
            Show(if self.room { Power } else { Build }),
        );
        c.glass(
            Rect(23, 101, w, 39),
            19,
            if over { MINT } else { NAVY },
            230,
        );
        c.text(39, 110, 2, loc, PAPER);
        c.rect(52 + width(2, loc), 111, 1, 19, 0x7787a4);
        c.right(
            23 + w - 16,
            110,
            2,
            &if self.room {
                format!("{}/{}", self.g.occupants(Zone::Racks), SLOTS[office])
            } else {
                format!("{}/{}", self.g.team.len(), DESKS[office])
            },
            0xa7f8e7,
        );
        let mut y = 149;
        if office > 0 {
            self.button(
                c,
                Rect(23, y, 221, 39),
                if self.room {
                    "<    Office     [Tab]"
                } else {
                    "Server room    [Tab]    >"
                },
                Room(!self.room),
                if self.room { SKY } else { NAVY },
            );
            y += 49;
            if self.room {
                self.button(
                    c,
                    Rect(23, y, 221, 39),
                    &format!("Power   {} / {} kW", self.g.rack_demand(), self.g.supply()),
                    Show(Power),
                    if self.g.rack_demand() == self.g.supply() {
                        GOLD
                    } else {
                        MINT
                    },
                );
                y += 49;
            }
        }
        for (label, n) in [
            ("Fatigue", self.g.tired),
            ("Throttled", self.g.throttle),
            ("Cloud lease", self.g.market.lease_days),
        ] {
            if n <= 0 {
                continue;
            }
            let msg = format!("{label}   {n}d");
            c.round(
                Rect(23, y, width(2, &msg) + 32, 33),
                15,
                if label == "Cloud lease" { SKY } else { RED },
            );
            c.text(39, y + 6, 2, &msg, PAPER);
            y += 42;
        }
        let ready = self.g.next_draft();
        let paper = ready.or_else(|| self.g.papers.active.first().map(|s| s.tech));
        if let Some(a) = self.g.development.active
            && (self.g.run.is_some() || paper.is_some())
        {
            self.button(
                c,
                Rect(255, y, 229, 39),
                &format!("Pilot    /    {}d left", a.left),
                Pilot(development::Command::Open(a.result.kind)),
                LILAC,
            );
        }
        if self.g.run.is_some() {
            if let Some(k) = paper {
                let text = if ready.is_some() {
                    if self.g.draft_count() > 1 {
                        format!("{} drafts ready   /   Publish", self.g.draft_count())
                    } else {
                        format!("Publish   /   {}", TECH[k].name)
                    }
                } else if self.g.papers.active.len() == 1 {
                    "Writing 1 paper".into()
                } else {
                    format!("Writing {} papers", self.g.papers.active.len())
                };
                self.button(
                    c,
                    Rect(23, y, 219, 39),
                    &text,
                    if ready.is_some() {
                        Show(Paper(k))
                    } else {
                        Show(Research)
                    },
                    LILAC,
                );
            }
            self.active(c)
        } else if let Some(k) = paper {
            self.paper_progress(c, k)
        } else if self.g.development.active.is_some() {
            self.pilot_card(c);
        } else if self.g.idle_staff() == 0 {
            self.away_card(c, net);
        } else if self.g.tutorial <= 1 {
            self.tour(c, t)
        } else {
            self.milestone(c)
        }
        self.pulse(c, net);
        self.dock(c);
    }
    fn paper_progress(&mut self, c: &mut Canvas, k: usize) {
        let paper = self.g.paper_study(k);
        let rival = self.g.paper_rival_day(k);
        c.card(Rect(1030, 99, 389, 324));
        c.text(
            1054,
            119,
            0,
            if paper.is_some() {
                "WRITING A PAPER"
            } else {
                "READY TO PUBLISH"
            },
            LILAC,
        );
        c.right(1394, 119, 0, &format!("RIVAL DAY {}", rival), MUTED);
        c.fit(1054, 153, 336, 5, TECH[k].name, NAVY);
        c.progress(
            Rect(1054, 204, 339, 12),
            paper.map_or(1., |p| 1. - p.left as f32 / p.days as f32),
            LILAC,
        );
        let (detail, note, button, action) = if let Some(study) = paper {
            let idle = self.g.idle_staff().count_ones();
            (
                format!("{} days left    /    {} free staff", study.left, idle),
                if idle > 0 {
                    "You can run another model or start a second paper with the rest of the team."
                } else {
                    "Time will pause when the draft is ready. Publish it to put this method to work."
                },
                if self.speed == 0 {
                    "Resume writing"
                } else {
                    "View paper"
                },
                if self.speed == 0 {
                    Speed(1)
                } else {
                    Show(Paper(k))
                },
            )
        } else {
            (
                if self.g.draft_count() > 1 {
                    format!(
                        "{} drafts ready. Review this one first.",
                        self.g.draft_count()
                    )
                } else {
                    "The authors have finished.".into()
                },
                if self.g.day < rival {
                    "Publish before your rival to get a 12% lead on eligible first sales for a limited time."
                } else {
                    "Northline got there first. Publish your work to use the method in your own lab."
                },
                "Review & publish",
                Show(Paper(k)),
            )
        };
        c.fit(1055, 234, 336, 3, &detail, NAVY);
        c.paragraph(Rect(1055, 268, 336, 76), 2, note, MUTED);
        self.button(c, Rect(1055, 352, 338, 47), button, action, LILAC);
    }
    fn dock(&mut self, c: &mut Canvas) {
        c.card(Rect(19, 718, 1402, 79));
        for i in 0..8 {
            let x = 29 + i as i32 * 173;
            let r = Rect(x, 725, 172, 65);
            let hover = self.hit(r, Show(TABS[i])) && self.page == Home;
            if i > 0 {
                c.rect(x - 1, 738, 1, 39, BORDER)
            }
            if hover {
                c.round(r, 17, mix(PAPER, COLORS[i], 29))
            }
            icon(c, ICONS[i], x + 3, 729 - if hover { 6 } else { 0 }, 57);
            c.text(
                x + 63,
                745,
                4,
                LABELS[i],
                if hover { COLORS[i] } else { NAVY },
            );
            c.text(x + 151, 730, 9, &(i + 1).to_string(), MUTED);
        }
    }

    pub(super) fn tooltip(&self, c: &mut Canvas, prop: Prop, r: Rect) {
        let g = &self.g;
        let (title, desc) = match prop {
            Prop::Trophy(id) => (
                frontier_lab::company::TROPHIES[id].0.to_owned(),
                "View your trophy case".to_owned(),
            ),
            Prop::Pilot(kind) => (
                BRIEFS[kind].title.into(),
                "Pilot   /   Click to inspect".into(),
            ),
            Prop::Paper(id) => (
                TECH[id].name.into(),
                "Paper   /   Click for the authors".into(),
            ),
            Prop::Run(kind) => {
                let r = g.jobs().find(|r| r.plan.kind == kind).unwrap();
                (
                    r.brief().title.into(),
                    format!("{}    /    Click to inspect", r.phase_name()),
                )
            }
            Prop::Desk(i) => {
                let p = &g.team[i];
                let job = if let Some(id) = g.pilot_assignment(p.name) {
                    format!("Pilot   /   {}", BRIEFS[id].title)
                } else if let Some(id) = g.paper_assignment(p.name) {
                    format!("Author   /   {}", TECH[id].name)
                } else if let Some(id) = g.model_job(p.name) {
                    format!("{}   /   {}", ROLES[p.role], BRIEFS[id].title)
                } else if g.assignment_days(i) > 0 {
                    format!("Staff project    /    {}d left", g.assignment_days(i))
                } else if p.course > 0 {
                    p.away_label()
                } else {
                    format!("{}    /    Level {}", ROLES[p.role], p.level)
                };
                (format!("{}    /    Team", NAMES[p.name]), job)
            }
            Prop::RackBay(i) => (
                format!("Rack bay {}", i + 1),
                if g.rigs.len() == SLOTS[g.office] {
                    "Trade in a PC to free a circuit.".to_owned()
                } else {
                    "Choose a rack in Compute.".to_owned()
                },
            ),
            Prop::Plant => (
                "Power & cooling".into(),
                format!("{} of {} kW in use", g.rack_demand(), g.supply()),
            ),
            Prop::Rig(i) => {
                let k = g.rigs[i];
                (
                    KIT[k].into(),
                    format!(
                        "{} CU    /    {}    /    {}",
                        g.machine_cu(i),
                        if g.pc(i) {
                            let sizes = g
                                .installed_cards(i)
                                .map(|card| card.gb.to_string())
                                .collect::<Vec<_>>()
                                .join("+");
                            format!("{sizes} GB")
                        } else {
                            format!("{} x {} GB", g.device_count(i), g.machine_gb(i))
                        },
                        if g.pc(i) {
                            "Fit GPUs".into()
                        } else {
                            format!("{} kW", frontier_lab::infrastructure::RACK_KW[k])
                        }
                    ),
                )
            }
            Prop::Facility(i) => {
                if let Some(f) = FACILITIES.get(i) {
                    (f.name.into(), f.benefit.to_string())
                } else {
                    ("Unpacked crates".into(), "Click to build a facility".into())
                }
            }
        };
        let w = width(1, &desc).max(width(4, &title)) + 38;
        let x = (r.0 + r.2 / 2 - w / 2).clamp(28, 1010 - w);
        let y = (r.1 - 73).clamp(103, 587);
        c.glass(Rect(x, y, w, 65), 16, NAVY, 248);
        c.text(x + 18, y + 8, 4, &title, PAPER);
        c.text(x + 18, y + 36, 1, &desc, 0xd4e7fa);
        let mid = (r.0 + r.2 / 2).clamp(x + 20, x + w - 20);
        for j in 0..9 {
            c.rect(mid - 9 + j, y + 65 + j, 18 - j * 2, 1, NAVY)
        }
    }

    fn active(&mut self, c: &mut Canvas) {
        let Some(r) = self.g.run.as_ref() else { return };
        const X: i32 = 1055;
        c.card(Rect(1030, 99, 389, 324));
        c.text(X, 122, 0, "ACTIVE PROJECT", MINT);
        c.right(
            1394,
            122,
            0,
            &format!("DUE DAY {}", r.due),
            if self.g.day > r.due { RED } else { GOLD },
        );
        c.text(X, 153, 6, r.brief().title, NAVY);
        c.fit(X, 200, 254, 4, r.phase_name(), SKY);
        let v = r.done / r.work();
        c.right(1394, 200, 4, &format!("{}%", (v * 100.) as i32), SKY);
        c.progress(Rect(X, 234, 339, 13), v, SKY);
        let phases = r.brief().phases;
        let w = 344 / phases.len() as i32;
        for (i, &p) in phases.iter().enumerate() {
            let x = X + w * i as i32;
            let col = if i < r.stage {
                MINT
            } else if i == r.stage {
                SKY
            } else {
                BORDER
            };
            c.round(Rect(x, 272, w - 6, 5), 3, col);
            c.center(
                x + (w - 6) / 2,
                284,
                0,
                r.phase_short(p),
                if i == r.stage { SKY } else { MUTED },
            )
        }
        let share = if r.fitting() {
            self.g.gpu_pool().fitting_percent()
        } else {
            100
        };
        let text = if share < 100 {
            format!("VRAM swapping   /   {share}% fitting speed")
        } else if self.speed == 0 {
            "Time paused. Press Space to continue.".into()
        } else if self.g.tutorial <= 1 && r.plan.kind == 0 {
            "Tour  2/8    Review will pause time.".into()
        } else if r.rounds() > 1 && r.phase() >= 4 {
            format!(
                "Review cycle {} of {}     /     {} spent",
                r.round + 1,
                r.rounds(),
                money(r.spent)
            )
        } else {
            format!("{}    /    {} spent", r.brief().client, money(r.spent))
        };
        c.fit(
            X,
            315,
            339,
            2,
            &text,
            if share < 100 { GOLD } else { MUTED },
        );
        let stopped = self.speed == 0 && self.forced() == Home;
        if self.g.team.len() > 1 {
            let count = self.g.jobs().count();
            self.button(
                c,
                Rect(X, 353, 162, 47),
                if stopped { "Resume" } else { "Inspect" },
                if stopped { Speed(1) } else { Show(Report) },
                MINT,
            );
            self.button(
                c,
                Rect(X + 174, 353, 165, 47),
                &format!("Projects    {count}"),
                Show(Work),
                BOX,
            );
            return;
        }
        self.button(
            c,
            Rect(X, 353, 339, 47),
            if stopped {
                "Resume run"
            } else {
                "Inspect training"
            },
            if stopped { Speed(1) } else { Show(Report) },
            MINT,
        )
    }
    fn away_card(&mut self, c: &mut Canvas, net: i32) {
        let g = &self.g;
        let (n, name) = self.next_staff_return().unwrap_or((1, "Someone"));
        c.card(Rect(1030, 99, 389, 324));
        c.text(1055, 121, 0, "STAFF SCHEDULE", SKY);
        c.fit(
            1055,
            157,
            340,
            5,
            &format!("{name} returns on day {}", g.day + n),
            NAVY,
        );
        let msg = if net < 0 {
            format!(
                "All staff are away or assigned. At today's rate, the next {n} days will cost {}. Time passes in the lab.",
                money(-net * n)
            )
        } else {
            format!(
                "Everyone is busy. Your APIs keep serving customers. The next teammate returns in {n} days."
            )
        };
        c.paragraph(Rect(1055, 201, 334, 124), 3, &msg, MUTED);
        self.button(c, Rect(1055, 353, 158, 47), "Schedule", Show(Work), BOX);
        self.button(
            c,
            Rect(1223, 353, 171, 47),
            "Wait for return",
            AwaitStaff,
            MINT,
        );
    }
    fn milestone(&mut self, c: &mut Canvas) {
        let (title, msg, button, mut p) = self.objective();
        let goal = self.g.goal();
        let pinned = self.g.pinned();
        c.card(Rect(1030, 99, 389, 324));
        if p == Show(Projects) && (!self.draft || self.plan.kind != goal) {
            p = Repeat(goal);
        }
        if let Some(id) = pinned {
            self.button(
                c,
                Rect(1047, 110, 221, 33),
                &format!("Goal   /   {}   >", BRIEFS[id].title),
                Show(Roadmap),
                BOX,
            );
        } else {
            c.text(
                1055,
                123,
                0,
                if self.g.won {
                    "SERVICE CONTRACT"
                } else {
                    "NEXT MILESTONE"
                },
                MINT,
            );
        }
        let g = &self.g;
        c.right(
            1394,
            123,
            0,
            &if g.won {
                format!("{} WON", g.wins)
            } else {
                format!("{} / {} PASSED", g.completed(), ORDER.len())
            },
            MUTED,
        );
        if g.won {
            c.progress(
                Rect(1055, 154, 339, 8),
                g.reliable_days.min(g.challenge().2) as f32 / g.challenge().2 as f32,
                MINT,
            );
        } else {
            for (j, &i) in ORDER.iter().enumerate() {
                c.round(
                    Rect(1055 + 19 * j as i32, 154, 15, 8),
                    4,
                    if g.passed(i) {
                        MINT
                    } else if i == goal {
                        0xffb443
                    } else {
                        BORDER
                    },
                );
            }
        }
        c.fit(1055, 184, 337, 6, &title, NAVY);
        c.paragraph(Rect(1055, 231, 338, 111), 3, &msg, MUTED);
        self.button(c, Rect(1055, 353, 339, 47), button, p, MINT)
    }
}
