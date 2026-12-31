//! Local customization, plus a trophy case that doubles as a list of optional goals.
use super::*;
use frontier_lab::company::{LOGOS, NAME_LIMIT, TROPHIES, permitted};

#[derive(Default)]
pub(super) struct Edit {
    pub name: String,
    pub focused: bool,
    pub replacing: bool,
    pub logo: usize,
    pub founder: usize,
}
impl Edit {
    pub fn from_lab(g: &Game) -> Self {
        Self {
            name: g.company.name.clone(),
            logo: g.company.logo,
            founder: g.team[0].name,
            ..Self::default()
        }
    }
    pub fn delete(&mut self) {
        if self.replacing {
            self.name.clear();
            self.replacing = false;
        } else {
            self.name.pop();
        }
    }
}
impl App {
    pub fn typing(&self) -> bool {
        self.page == Profile && self.profile.focused
    }
    pub fn text_input(&mut self, s: &str) {
        if !self.typing() {
            return;
        }
        for c in s.chars().filter(|ch| permitted(*ch)) {
            if self.profile.replacing {
                self.profile.delete();
            }
            if self.profile.name.len() < NAME_LIMIT {
                self.profile.name.push(c)
            }
        }
    }
    fn tile(&mut self, c: &mut Canvas, r: Rect, a: Action, selected: bool, enabled: bool) {
        let over = enabled && self.hit(r, a);
        let edge = if selected {
            SKY
        } else if over {
            MINT
        } else {
            BORDER
        };
        c.round(r, 14, edge);
        let pad = if selected || over { 2 } else { 1 };
        c.round(
            Rect(r.0 + pad, r.1 + pad, r.2 - 2 * pad, r.3 - 2 * pad),
            14 - pad,
            if selected {
                0xe2f0ff
            } else if over {
                0xe4f7f3
            } else {
                PAPER
            },
        );
        if selected {
            let x = r.0 + r.2 - 14;
            let y = r.1 + 15;
            c.oval(x, y, 10, 10, SKY);
            c.stroke(x - 5, y, x - 1, y + 4, 2, PAPER);
            c.stroke(x - 1, y + 4, x + 5, y - 4, 2, PAPER)
        }
    }
    pub(super) fn profile(&mut self, c: &mut Canvas) {
        c.round(Rect(170, 158, 490, 482), 17, INSET);
        c.text(192, 178, 4, "Lab name", NAVY);
        c.right(
            638,
            182,
            1,
            &format!("{} / {NAME_LIMIT}", self.profile.name.len()),
            MUTED,
        );
        let field = Rect(192, 218, 446, 60);
        let active = self.typing();
        let hover = self.hit(field, Rename);
        c.round(
            field,
            12,
            if active {
                SKY
            } else if hover {
                MINT
            } else {
                BORDER
            },
        );
        c.round(Rect(194, 220, 442, 56), 10, PAPER);
        let s = &self.profile.name;
        if active && self.profile.replacing {
            c.round(Rect(205, 230, width(5, s) + 6, 34), 4, 0xc7e4ff)
        }
        if !s.is_empty() {
            c.text(208, 233, 5, s, NAVY)
        } else if !active {
            c.text(208, 234, 4, "Choose a name", MUTED)
        }
        if active && !self.profile.replacing {
            c.rect(209 + width(5, s), 232, 2, 31, SKY)
        }
        c.text(
            193,
            292,
            1,
            if active {
                "Type to edit. Press Enter to save, Esc to stop editing."
            } else {
                "Click the name to change it. Use English letters or digits."
            },
            MUTED,
        );
        c.text(192, 343, 4, "Emblem", NAVY);
        for (j, &logo) in LOGOS.iter().enumerate() {
            let (x, y) = (192 + (j % 4) as i32 * 114, 387 + (j / 4) as i32 * 115);
            self.tile(
                c,
                Rect(x, y, 104, 101),
                Emblem(j),
                j == self.profile.logo,
                true,
            );
            icon(c, logo, x + 13, y + 15, 78)
        }
        c.round(Rect(678, 158, 591, 482), 17, INSET);
        let change = self.g.can_change_founder();
        c.text(702, 178, 4, "Founder", NAVY);
        c.right(
            1244,
            182,
            1,
            if change {
                "All founders start with the same skills."
            } else {
                "Choose before hiring, while off duty."
            },
            MUTED,
        );
        for (j, &name) in NAMES[..FOUNDERS].iter().enumerate() {
            let x = 701 + 139 * (j % 4) as i32;
            let y = 218 + 155 * (j / 4) as i32;
            self.tile(
                c,
                Rect(x, y, 127, 144),
                Founder(j),
                self.profile.founder == j,
                change,
            );
            art::paint(c, &format!("portrait{j}"), x + 13, y + 10, 101);
            c.center(x + 63, y + 112, 2, name, NAVY);
        }
        c.rect(703, 539, 541, 1, BORDER);
        icon(c, LOGOS[self.profile.logo], 700, 548, 82);
        c.fit(796, 556, 437, 5, &self.profile.name, NAVY);
        c.fit(
            796,
            592,
            437,
            2,
            &format!(
                "Founded by {}    /    {} briefs passed    /    Day {}",
                NAMES[self.profile.founder],
                self.g.completed(),
                self.g.day
            ),
            MUTED,
        );
        self.button(c, Rect(171, 658, 309, 48), "Cancel", Show(Home), BOX);
        self.button(
            c,
            Rect(499, 658, 385, 48),
            &format!(
                "Trophy case     {} / {}",
                self.g.company.count(),
                TROPHIES.len()
            ),
            Show(Trophies),
            LILAC,
        );
        self.button(
            c,
            Rect(903, 658, 366, 48),
            "Save profile",
            ApplyProfile,
            MINT,
        );
    }
    pub(super) fn trophies(&mut self, c: &mut Canvas) {
        c.text(
            173,
            157,
            3,
            "Click a trophy you have earned to display it in your office.",
            MUTED,
        );
        c.right(
            1266,
            157,
            3,
            &format!("{} / {} collected", self.g.company.count(), TROPHIES.len()),
            MINT,
        );
        for (i, &(name, desc)) in TROPHIES.iter().enumerate() {
            let x = 170 + (i % 4) as i32 * 278;
            let y = 197 + (i / 4) as i32 * 224;
            let day = self.g.company.awards[i];
            let shown = self.g.company.shown() == Some(i);
            self.tile(c, Rect(x, y, 265, 211), Exhibit(Some(i)), shown, day > 0);
            art::paint(c, &format!("award{i}"), x + 82, y + 2, 101);
            if day == 0 {
                c.glass(Rect(x + 67, y + 1, 130, 102), 12, PAPER, 128);
            }
            c.center(x + 132, y + 103, 4, name, NAVY);
            c.wrap(x + 13, y + 132, 240, 1, desc, MUTED);
            let (label, color) = if shown {
                (format!("ON DISPLAY    /    EARNED DAY {day}"), SKY)
            } else if day > 0 {
                (format!("EARNED DAY {day}"), MINT)
            } else if i == 3 {
                (format!("{} / 20 DAYS", self.g.company.uptime), MUTED)
            } else {
                ("LOCKED".into(), MUTED)
            };
            c.center(x + 132, y + 182, 0, &label, color);
        }
        self.button(
            c,
            Rect(172, 662, 313, 45),
            "Lab profile",
            Show(Profile),
            BOX,
        );
        self.button(
            c,
            Rect(502, 662, 398, 45),
            "Display latest trophy",
            Exhibit(None),
            BOX,
        );
        self.button(
            c,
            Rect(918, 662, 349, 45),
            "Return to lab",
            Show(Home),
            MINT,
        );
    }
}

impl App {
    pub(super) fn saved_labs(&mut self, c: &mut Canvas) {
        use crate::save::slots::{COUNT, Choice, Summary};
        if let Some(name) = self.files.recovery_name() {
            c.fit(173,158,1095,3,&format!("External change. This session saves to {name}. The three original files are safe."), GOLD);
        } else {
            c.text(173,158,3,"Opening a lab saves your current game. Copy a lab to try a different strategy from the same point.",MUTED);
        }
        for id in 0..COUNT {
            let y = 204 + id as i32 * 137;
            let selected = id == self.files.active;
            c.panel(
                Rect(170, y, 1098, 122),
                if selected { 0xe3f7f3 } else { INSET },
                if selected { MINT } else { BORDER },
            );
            let view = if selected {
                Summary::from(&self.g)
            } else {
                self.files.list[id].clone()
            };
            if selected && self.files.recovery_name().is_some() {
                c.text(187, y + 18, 0, "RECOVERY", GOLD);
            } else {
                c.text(194, y + 18, 0, &format!("SLOT {}", id + 1), MUTED);
            }
            match view {
                Summary::Saved {
                    name,
                    founder,
                    day,
                    cash,
                    office,
                    completed,
                } => {
                    art::paint(c, &format!("portrait{founder}"), 185, y + 40, 71);
                    c.fit(277, y + 21, 476, 5, &name, NAVY);
                    c.fit(
                        277,
                        y + 67,
                        539,
                        2,
                        &format!(
                            "{}   /   Day {day}   /   {}   /   {completed} of {} passed",
                            OFFICES[office],
                            money(cash),
                            BRIEFS.len()
                        ),
                        MUTED,
                    );
                    if selected {
                        c.right(1023, y + 48, 2, "Current lab", MINT);
                        self.button(c, Rect(1052, y + 37, 190, 45), "Save now", Save, MINT);
                    } else {
                        self.button(
                            c,
                            Rect(939, y + 36, 303, 46),
                            "Open this lab",
                            Lab(id, Choice::Resume),
                            SKY,
                        );
                    }
                }
                Summary::Free => {
                    c.text(277, y + 21, 5, "Empty slot", NAVY);
                    c.text(
                        277,
                        y + 67,
                        2,
                        "Start with one desktop and $4,200 or open a copy of this lab.",
                        MUTED,
                    );
                    self.button(
                        c,
                        Rect(849, y + 37, 180, 45),
                        "New lab",
                        Lab(id, Choice::New),
                        SKY,
                    );
                    self.button(
                        c,
                        Rect(1043, y + 37, 199, 45),
                        "Copy here",
                        Lab(id, Choice::Copy),
                        BOX,
                    );
                }
                Summary::Blocked => {
                    c.text(277, y + 23, 5, "Cannot open this save", NAVY);
                    c.text(277,y+67,2,"The file is damaged, inaccessible or from a newer version. It will be left untouched.",GOLD);
                }
            }
        }
        c.text(
            175,
            632,
            2,
            "Only the current lab advances. Your Academy badges and desktop settings are shared.",
            MUTED,
        );
        if self.files.recovery_name().is_none() {
            self.button(
                c,
                Rect(171, 670, 307, 43),
                "Reset current lab",
                Show(Reset),
                BOX,
            );
        }
        self.button(
            c,
            Rect(947, 668, 319, 45),
            "Back to the lab",
            Show(Home),
            MINT,
        );
    }
}

impl App {
    pub(super) fn challenges(&mut self, c: &mut Canvas) {
        use frontier_lab::challenges::{self as goals, Status};
        let g = &self.g;
        let p = g.challenges();
        let statuses = g.challenge_status();
        let medals = g.company.medal_count();
        c.text(
            173,
            157,
            3,
            "Optional goals for this lab. You can finish the campaign at your own pace.",
            MUTED,
        );
        c.right(
            1265,
            157,
            3,
            &format!("{medals} / {} medals", goals::NAMES.len()),
            MINT,
        );
        let descriptions = [
            (
                6,
                format!(
                    "Pass the ASI trial by day {}. Research and train in parallel to save time.",
                    goals::SPRINT_DAY
                ),
                format!("Day {}    /    {} projects passed", g.day, g.completed()),
            ),
            (
                5,
                format!(
                    "Make ASI your {}th distinct pass. Pick one starter or wait for a free paper. Repeats are fine.",
                    goals::FOCUS_LIMIT
                ),
                format!(
                    "{} passed    /    {} minimum with ASI",
                    g.completed(),
                    g.minimum_portfolio()
                ),
            ),
            (
                1,
                format!(
                    "Beat Northline to {} models. Open all {} and clear your debt by day {}.",
                    goals::FIRSTS,
                    BRIEFS.len(),
                    goals::OPEN_DAY
                ),
                format!(
                    "{} open    /    {} firsts    /    {} debt",
                    g.library.repositories.len(),
                    p.firsts,
                    money(g.debt)
                ),
            ),
            (
                3,
                format!(
                    "Deliver {} different passing models and publish {} original research papers within seven days.",
                    goals::WEEK_MODELS,
                    goals::WEEK_PAPERS
                ),
                format!(
                    "Last 7 days    /    {} models    /    {} papers",
                    p.week_models, p.week_papers
                ),
            ),
        ];
        for (i, (art, desc, progress)) in descriptions.iter().enumerate() {
            let x = 170 + (i % 2) as i32 * 556;
            let y = 198 + (i / 2) as i32 * 224;
            let (label, color) = match statuses[i] {
                Status::Active => ("IN PLAY".into(), SKY),
                Status::Closed => ("CLOSED FOR THIS LAB".into(), MUTED),
                Status::Earned(day) => (format!("EARNED DAY {day}"), MINT),
            };
            let earned = matches!(statuses[i], Status::Earned(_));
            c.panel(
                Rect(x, y, 542, 210),
                if earned { 0xe5f8f3 } else { INSET },
                if earned { MINT } else { BORDER },
            );
            c.oval(
                x + 70,
                y + 89,
                53,
                53,
                if earned { 0xc6f0e3 } else { PAPER },
            );
            art::paint(c, &format!("award{art}"), x + 17, y + 33, 106);
            c.fit(x + 139, y + 20, 382, 5, goals::NAMES[i], NAVY);
            c.wrap(x + 139, y + 61, 381, 2, desc, MUTED);
            c.rect(x + 19, y + 156, 503, 1, BORDER);
            c.fit(x + 19, y + 171, 319, 2, progress, NAVY);
            c.right(x + 522, y + 174, 0, &label, color);
        }
        self.button(
            c,
            Rect(171, 661, 260, 46),
            "Trophy case",
            Show(Trophies),
            BOX,
        );
        self.button(c, Rect(445, 661, 260, 46), "Saved labs", Show(Saves), BOX);
        self.button(c, Rect(719, 661, 260, 46), "Model map", Show(Roadmap), SKY);
        self.button(
            c,
            Rect(993, 661, 274, 46),
            "Return to lab",
            Show(Home),
            MINT,
        );
    }
}
