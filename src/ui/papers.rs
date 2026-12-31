//! Research is a choice between committing authors now and learning from a
//! rival later. A finished draft only unlocks the method once it is published.
use super::*;
use frontier_lab::papers::{FIRST_BONUS, MAX_AUTHORS, MAX_PAPERS, TOPICS};

mod board;
mod outcome;

const PALE_TEAL: Color = 0xdff5ef;
const PALE_BLUE: Color = 0xe4f0ff;
const PALE_GOLD: Color = 0xffefd9;
const LAB_COUNT: usize = 15;

struct Shelf(&'static str, usize, &'static [usize]);

const LAB: [Shelf; 5] = [
    Shelf("Models", 3, &[0, 1, 2]),
    Shelf("Systems", 2, &[3, 4, 5]),
    Shelf("Reliability", 4, &[6, 7, 8]),
    Shelf("Decisions", 0, &[9, 10, 11]),
    Shelf("Frontier", 9, &[12, 13, 14]),
];
// Quantization is a lab paper. Link to that original, without counting it twice.
const SERVING: [Shelf; 3] = [
    Shelf("Efficiency", 11, &[15, 22]),
    Shelf("Decoding", 3, &[17, 18, 19]),
    Shelf("Traffic", 4, &[16, 20, 21]),
];

fn folder(id: usize) -> Page {
    if id < LAB_COUNT {
        Research
    } else {
        InferenceTech
    }
}

fn prerequisite(g: &Game, id: usize) -> Option<usize> {
    TECH[id].parent.filter(|&parent| !g.tech[parent])
}

fn first_missing(g: &Game, mut id: usize) -> usize {
    while let Some(parent) = prerequisite(g, id) {
        id = parent;
    }
    id
}

fn paper_icon(c: &mut Canvas, x: i32, y: i32, col: Color, done: bool) {
    // A folded page with a citation mark for papers in the library.
    c.round(Rect(x + 3, y + 3, 20, 24), 3, mix(PAPER, col, 55));
    c.round(Rect(x, y, 20, 24), 3, col);
    for k in 0..7 {
        c.rect(x + 13 + k, y, 7 - k, k + 1, mix(col, PAPER, 125));
    }
    if done {
        c.stroke(x + 4, y + 13, x + 8, y + 17, 2, PAPER);
        c.stroke(x + 8, y + 17, x + 15, y + 9, 2, PAPER);
    } else {
        for (j, w) in [(7, 7), (11, 12), (15, 12), (19, 8)] {
            c.rect(x + 4, y + j, w, 1, PAPER);
        }
    }
}

impl App {
    pub(super) fn toggle_paper_staff(&mut self, slot: usize) {
        let Paper(id) = self.page else { return };
        let Some(worker) = self.g.team.get(slot) else {
            return;
        };
        let bit = 1u32 << worker.name;
        if self.g.tech[id]
            || self.g.paper_study(id).is_some()
            || self.g.papers.ready[id] > 0
            || self.g.staff_busy(worker.name)
        {
            return;
        }
        if self.paper_crew & bit == 0 && self.paper_crew.count_ones() as usize >= MAX_AUTHORS {
            self.tell("Choose up to three authors. Remove one to change the team.");
            return;
        }
        self.paper_crew ^= bit;
    }

    pub(super) fn wait_for_paper(&mut self, id: usize) {
        if self.g.papers.watching == Some(id) {
            self.g.papers.watching = None;
            self.save = true;
            self.tell("Publication reminder removed.");
            return;
        }
        if let Some(reason) = self.g.reminder_lock(id) {
            self.tell(reason);
            return;
        }
        let day = self.g.paper_rival_day(id);
        self.g.papers.watching = Some(id);
        self.save = true;
        self.open(Home);
        if self.speed == 0 {
            self.speed = 1;
        }
        self.tell(format!(
            "Your lab will pause on day {day} when Northline shares {}.",
            TECH[id].name
        ));
    }

    pub(super) fn research(&mut self, c: &mut Canvas) {
        match self.page {
            Paper(id) => self.paper_detail(c, id),
            StopPaper(id) => self.stop_paper(c, id),
            _ => self.paper_board(c),
        }
    }

    fn paper_detail(&mut self, c: &mut Canvas, id: usize) {
        self.button(
            c,
            Rect(498, 78, 181, 40),
            "<    All papers",
            Show(folder(id)),
            BOX,
        );
        self.button(
            c,
            Rect(691, 78, 188, 40),
            "AI history    >",
            Era(origins::Command::Start),
            BOX,
        );
        let topic = TOPICS[id];
        let tech = &TECH[id];
        let g = &self.g;
        let ready = g.papers.ready[id] > 0;
        let active = g.paper_study(id).copied();
        let known = g.tech[id];
        let parent = prerequisite(g, id);
        let free = g.read_lock(id).is_none();
        c.round(Rect(170, 157, 506, 167), 17, NAVY);
        paper_icon(c, 191, 179, 0x4b91e2, known);
        c.fit(228, 173, 424, 6, tech.name, PAPER);
        c.fit(191, 215, 463, 4, topic.title, 0x90dcff);
        c.paragraph(Rect(191, 248, 463, 68), 3, topic.description, 0xe6edff);
        c.panel(Rect(170, 337, 506, 91), INSET, BOX);
        c.text(191, 348, 2, "What you unlock", SKY);
        c.paragraph(Rect(191, 375, 464, 47), 3, tech.desc, NAVY);
        self.paper_race(c, id);

        if let Some(study) = active {
            self.paper_writing(c, &study);
        } else if known || ready || parent.is_some() || free {
            self.paper_outcome(c, id);
        } else {
            self.authors(c, id);
        }
    }

    fn paper_race(&mut self, c: &mut Canvas, id: usize) {
        let g = &self.g;
        let peer = self.g.paper_rival_day(id);
        let end = g.paper_end(id);
        let draft = g.papers.ready[id];
        let published = g.papers.published[id];
        let borrowed = g.papers.read[id];
        let study = g.paper_study(id);
        let known = g.tech[id];
        let blocked = prerequisite(g, id).is_some();
        let free = g.read_lock(id).is_none();
        let finish = if published > 0 {
            published
        } else if borrowed > 0 {
            borrowed
        } else if draft > 0 || free {
            g.day
        } else {
            g.day + study.map_or_else(|| g.paper_days(id, self.paper_crew), |s| s.left)
        };
        let first = if known {
            g.paper_first(id)
        } else {
            finish < peer
        };
        c.panel(Rect(170, 442, 506, 269), PAPER, BORDER);
        let head = if known {
            "Publication record"
        } else {
            "Who publishes first?"
        };
        c.text(191, 458, 5, head, NAVY);
        c.right(654, 462, 2, &format!("Today    Day {}", g.day), MUTED);
        let our_label = if published > 0 {
            "You published"
        } else if borrowed > 0 {
            "You read it"
        } else if known {
            "Learned"
        } else if draft > 0 {
            "Publish today"
        } else if free {
            "Read today"
        } else if blocked {
            "Your draft"
        } else if study.is_none() && self.paper_crew == 0 {
            "Base estimate"
        } else {
            "Your draft"
        };
        let origin = if known || peer <= g.day { 0 } else { g.day };
        let no_record = known && published == 0 && borrowed == 0;
        let uncertain = no_record || blocked;
        let span = (if uncertain {
            peer - origin
        } else {
            finish.max(peer) - origin
        })
        .max(1) as f32;
        for (y, date, name, col) in [
            (496, finish, our_label, SKY),
            (533, peer, "Northline", LILAC),
        ] {
            c.text(191, y, 2, name, col);
            let x = 338;
            let w = 198;
            let unknown = uncertain && y == 496;
            if !unknown {
                let n = (((date - origin) as f32 / span) * w as f32).round() as i32;
                c.round(Rect(x, y + 6, w, 8), 4, BOX);
                c.round(Rect(x, y + 6, n.max(3), 8), 4, col);
                c.oval(x + n, y + 10, 7, 7, col);
                c.oval(x + n, y + 10, 3, 3, PAPER);
                c.right(654, y, 2, &format!("Day {date}"), NAVY);
            } else {
                c.right(
                    654,
                    y,
                    2,
                    if no_record { "Earlier lab" } else { "Locked" },
                    MUTED,
                );
            }
        }
        let all_passed = TOPICS[id].projects.iter().all(|&kind| g.passed(kind));
        let (headline, copy, col, bg) = if all_passed {
            (
                "All linked projects passed".into(),
                "You already completed these projects. Repeat work earns standard fees.".into(),
                MUTED,
                INSET,
            )
        } else if blocked && peer > g.day {
            (
                format!("Potential bonus    +{FIRST_BONUS}%"),
                format!(
                    "Learn the earlier methods and publish before day {peer}. First deliveries qualify through day {end}."
                ),
                NAVY,
                INSET,
            )
        } else if known && first && g.day > end {
            (
                "Bonus period ended".into(),
                format!(
                    "You published first. The bonus applied to linked deliveries through day {end}."
                ),
                MUTED,
                INSET,
            )
        } else if known && !first {
            (
                "Standard fees".into(),
                "You can use this method. This paper adds no delivery bonus.".into(),
                MUTED,
                INSET,
            )
        } else if !first {
            let note = if peer <= g.day {
                "Northline published first. You can still learn the method without a publication bonus."
            } else if study.is_some() {
                "The draft will miss the bonus. You can still publish to unlock the method."
            } else {
                "Your draft would miss the bonus. Try a faster team or wait for the free paper."
            };
            ("Northline leads".into(), note.into(), GOLD, PALE_GOLD)
        } else {
            let note = if known {
                format!(
                    "First successful deliveries of linked projects earn {FIRST_BONUS}% more through day {end}. Paper bonuses never stack."
                )
            } else {
                format!(
                    "Publish before day {peer}. The bonus covers first successful deliveries through day {end}."
                )
            };
            (
                if known {
                    "You published first".to_owned()
                } else {
                    format!("First publication    +{FIRST_BONUS}%")
                },
                note,
                MINT,
                PALE_TEAL,
            )
        };
        let planning = !known && !blocked && draft == 0 && !free;
        c.round(Rect(185, 569, 476, if planning { 81 } else { 119 }), 13, bg);
        let y = if planning { 576 } else { 585 };
        c.fit(200, y, 447, 4, &headline, col);
        c.paragraph(
            Rect(200, y + 26, 447, if planning { 41 } else { 66 }),
            3,
            &copy,
            NAVY,
        );
        if planning {
            self.project_links(c, id);
        }
    }

    // The author panel occupies the full right column while planning
    // or writing. Keep the same project links in two compact rows here.
    fn project_links(&mut self, c: &mut Canvas, id: usize) {
        let projects = TOPICS[id].projects;
        let cols = if projects.len() > 3 { 3 } else { 2 };
        let pitch = 474 / cols;
        let single = projects.len() == 1;
        let even = projects.len().is_multiple_of(2);
        c.text(
            191,
            if single || even { 671 } else { 658 },
            1,
            "Linked projects",
            MUTED,
        );
        for (j, &kind) in projects.iter().enumerate() {
            // With two or four links, keep the label in its own column.
            let i = j as i32 + 1 + i32::from(even && j >= projects.len() / 2);
            let x = 186 + i % cols * pitch;
            let y = if single { 663 } else { 654 + (i / cols) * 26 };
            let r = Rect(x, y, pitch - 4, if single { 35 } else { 24 });
            let over = self.hit(r, board::project_action(self, kind));
            c.round(r, 7, if over { PALE_BLUE } else { INSET });
            c.fit(
                x + 6,
                y + r.3 / 2 - 9,
                pitch - 28,
                1,
                BRIEFS[kind].title,
                SKY,
            );
            chevron(c, x + pitch - 14, y + r.3 / 2, SKY);
        }
    }

    fn author_tile(&mut self, c: &mut Canvas, r: Rect, slot: usize, id: usize) {
        let Rect(x, y, w, h) = r;
        let p = self.g.team[slot].clone();
        let picked = self.paper_crew & (1 << p.name) != 0;
        let busy = self.g.busy_label(p.name);
        let enabled =
            busy.is_none() && (picked || (self.paper_crew.count_ones() as usize) < MAX_AUTHORS);
        let over = enabled && self.hit(r, PaperStaff(slot));
        let specialist = p.rank(TOPICS[id].role) > 0;
        let col = if picked {
            SKY
        } else if !enabled {
            MUTED
        } else if specialist {
            MINT
        } else {
            NAVY
        };
        c.panel(
            r,
            if picked {
                PALE_BLUE
            } else if !enabled {
                INSET
            } else {
                PAPER
            },
            if picked || over { SKY } else { BORDER },
        );
        art::paint(c, &format!("portrait{}", p.name), x + 6, y + 6, h - 12);
        c.text(x + 67, y + 10, 4, NAMES[p.name], col);
        if busy.is_none() {
            let days = self.g.paper_days(id, 1 << p.name);
            c.right(
                x + w - 46,
                y + 12,
                2,
                &format!("{days}d solo"),
                if specialist && enabled { MINT } else { MUTED },
            );
        }
        let status = busy.unwrap_or_else(|| format!("{}  /  Lv {}", ROLES[p.role], p.level));
        c.fit(
            x + 67,
            y + 39,
            w - 76,
            1,
            &status,
            if specialist && enabled { MINT } else { MUTED },
        );
        let a = x + w - 24;
        let b = y + 21;
        if enabled {
            c.oval(a, b, 11, 11, if picked || over { SKY } else { BOX });
            let ink = if picked || over { PAPER } else { MUTED };
            if picked {
                c.stroke(a - 5, b, a - 1, b + 4, 2, ink);
                c.stroke(a - 1, b + 4, a + 6, b - 4, 2, ink);
            } else {
                c.rect(a - 5, b - 1, 11, 2, ink);
                c.rect(a - 1, b - 5, 2, 11, ink);
            }
        } else if self.g.staff_busy(p.name) {
            c.right(x + w - 13, y + 10, 2, "Busy", MUTED);
        }
    }

    // A paper can be blocking the player's own draft. Opening that draft
    // again would leave them with no way to earn the missing points.
    fn earn_points(&self) -> Option<Plan> {
        let lab = self.planning_copy();
        let viable = |p: Plan| {
            if lab.lock(p.kind).is_some() || lab.setup(p) > lab.cash || !lab.training_fit(&p).fits()
            {
                return false;
            }
            let q = lab.forecast(p);
            q.can_pass && q.reserve <= i64::from(lab.cash) && q.short_days == 0
        };
        if self.draft && viable(self.plan) {
            return Some(self.plan);
        }
        // Base briefs have no paper, staffing or equipment prerequisites.
        ORDER
            .into_iter()
            .filter(|&kind| BRIEFS[kind].research.is_empty() && BRIEFS[kind].needs.is_empty())
            .filter_map(|kind| {
                [true, false]
                    .into_iter()
                    .map(|curated| Plan {
                        kind,
                        curated,
                        ..Default::default()
                    })
                    .find(|&p| viable(p))
            })
            .min_by_key(|p| (std::cmp::Reverse(lab.reward(p.kind)), lab.setup(*p)))
    }

    fn authors(&mut self, c: &mut Canvas, id: usize) {
        let n = self.paper_crew.count_ones();
        let topic = TOPICS[id];
        let tech = &TECH[id];
        let team_size = self.g.team.len();
        c.text(700, 158, 5, "Choose your authors", NAVY);
        c.right(1268, 161, 4, &format!("{n} / {MAX_AUTHORS} selected"), SKY);
        c.fit(
            700,
            193,
            568,
            3,
            &format!(
                "{} skills speed up this paper. Anyone can help.",
                frontier_lab::careers::SKILLS[topic.role]
            ),
            MUTED,
        );
        for i in 0..team_size {
            self.author_tile(
                c,
                Rect(
                    700 + 290 * (i % 2) as i32,
                    228 + 76 * (i / 2) as i32,
                    278,
                    68,
                ),
                i,
                id,
            );
        }
        if team_size <= 4 {
            let hire = team_size < DESKS[self.g.office];
            if team_size == 1 || team_size == 3 {
                let y = 228 + 76 * (team_size / 2) as i32;
                self.button(
                    c,
                    Rect(990, y + 10, 278, 45),
                    if hire {
                        "+    Hire a teammate"
                    } else {
                        "View team"
                    },
                    Show(Team),
                    BOX,
                );
            }
            c.panel(Rect(700, 390, 568, 120), INSET, BOX);
            let remaining = (self.g.idle_staff() & !self.paper_crew).count_ones();
            c.text(717, 405, 4, "While they write", NAVY);
            let info = if remaining == 0 && self.paper_crew != 0 {
                "No one will be free to start other work. Daily bills continue until the authors return.".into()
            } else if self.paper_crew == 0 {
                "Choosing an author previews the finish day. Staff work only on this paper until the draft is ready.".into()
            } else {
                format!(
                    "{remaining} staff available for other work. Your authors return when the draft is ready."
                )
            };
            c.paragraph(
                Rect(717, 440, 528, 61),
                3,
                &info,
                if remaining == 0 && self.paper_crew != 0 {
                    GOLD
                } else {
                    MUTED
                },
            );
        }
        let g = &self.g;
        let lock = g.paper_lock(id, self.paper_crew);
        let days = g.paper_days(id, self.paper_crew);
        let active = g.papers.active.len();
        let away = super::staff::absence(g, self.paper_crew);
        let need = tech.price - g.science;
        let job = if need > 0 && active < MAX_PAPERS {
            self.earn_points()
        } else {
            None
        };
        let msg = if g.idle_staff() == 0 {
            "Everyone is busy. Wait for staff to finish or hire a teammate.".into()
        } else if let Some(p) = job {
            format!(
                "You need {need} more RP. A passing {} delivery earns {} RP.",
                BRIEFS[p.kind].title,
                g.reward(p.kind)
            )
        } else if need > 0 && active < MAX_PAPERS {
            format!(
                "You need {need} more RP. Deliver a model to earn points or wait for the free paper."
            )
        } else if let Some(msg) = &lock {
            msg.clone()
        } else {
            if let Some((change, _)) = &away {
                format!("{days} days to write. {change}")
            } else {
                format!("Draft ready in {days} days. Publish it here to unlock the method.")
            }
        };
        c.paragraph(
            Rect(700, 540, 566, 48),
            3,
            &msg,
            if lock.is_some() {
                NAVY
            } else if away.as_ref().is_some_and(|(_, short)| *short) {
                RED
            } else {
                MINT
            },
        );
        self.wait_note(c, id);
        self.wait_button(c, id);
        let launch = Rect(990, 657, 278, 48);
        let label = format!("Start paper    {} RP", tech.price);
        if lock.is_none() {
            self.button(
                c,
                launch,
                &label,
                Study(id),
                if away.is_some_and(|(_, short)| short) {
                    GOLD
                } else {
                    MINT
                },
            );
        } else if let Some(p) = job {
            if self.draft && p == self.plan {
                self.button(c, launch, "Back to project", Show(Projects), SKY);
            } else {
                self.button(
                    c,
                    launch,
                    &format!("Plan {}", BRIEFS[p.kind].title),
                    PreviewPlan(p),
                    SKY,
                );
            }
        } else if self.g.idle_staff() == 0 {
            self.button(c, launch, "View team", Show(Team), SKY);
        } else {
            c.round(launch, 14, BOX);
            c.center(1129, 669, 4, &label, MUTED);
        }
    }

    fn wait_note(&self, c: &mut Canvas, id: usize) {
        let day = self.g.paper_rival_day(id);
        let text = match self.g.papers.watching {
            Some(i) if i == id => format!("Reminder set. Your lab will pause on day {day}."),
            Some(i) => format!("A new reminder will replace the one for {}.", TECH[i].name),
            None => {
                format!("Set a reminder to resume time and pause for a free copy on day {day}.")
            }
        };
        c.rect(700, 596, 568, 1, BORDER);
        let net = self.g.net();
        let danger = net < 0 && self.g.cash / (-net) < day - self.g.day;
        c.fit(700, 602, 567, 3, &text, MUTED);
        if danger {
            c.fit(
                700,
                625,
                567,
                2,
                &format!(
                    "At {} per day, cash lasts {} days. Keep earning as you wait.",
                    money(net),
                    self.g.cash / (-net)
                ),
                RED,
            );
        } else {
            c.fit(
                700,
                625,
                567,
                1,
                "Other projects can run while you wait. Daily costs continue.",
                MUTED,
            );
        }
    }

    fn wait_button(&mut self, c: &mut Canvas, id: usize) {
        let label = if self.g.papers.watching == Some(id) {
            "Remove reminder"
        } else if self.g.papers.watching.is_some() {
            "Replace reminder"
        } else {
            "Remind me when free"
        };
        self.button(c, Rect(700, 657, 278, 48), label, WaitPaper(id), BOX);
    }

    fn paper_writing(&mut self, c: &mut Canvas, study: &frontier_lab::papers::Study) {
        let id = study.tech;
        c.text(700, 158, 5, "Writing in progress", NAVY);
        c.right(
            1268,
            162,
            4,
            &format!("{} / {} days complete", study.days - study.left, study.days),
            LILAC,
        );
        c.progress(
            Rect(700, 204, 568, 11),
            1. - study.left as f32 / study.days as f32,
            LILAC,
        );
        c.text(700, 241, 4, "Authors", NAVY);
        for (j, p) in self
            .g
            .team
            .iter()
            .filter(|p| study.staff & (1 << p.name) > 0)
            .enumerate()
        {
            let y = 281 + 75 * j as i32;
            c.panel(Rect(700, y, 568, 66), INSET, BOX);
            art::paint(c, &format!("portrait{}", p.name), 710, y + 5, 56);
            c.text(781, y + 19, 4, NAMES[p.name], NAVY);
            c.text(890, y + 21, 3, ROLES[p.role], MUTED);
            c.right(1249, y + 22, 2, &format!("Level {}", p.level), SKY);
        }
        let message = if self.g.day >= self.g.paper_rival_day(id) {
            "Northline has published. Finish your draft or stop research and read their paper for free. Stopping forfeits the RP spent.".to_owned()
        } else {
            format!(
                "Your team will finish on day {}. The authors will return to other work. Open this paper again to publish the draft.",
                self.g.day + study.left
            )
        };
        c.panel(Rect(700, 520, 568, 103), INSET, BOX);
        c.paragraph(Rect(719, 537, 526, 75), 3, &message, NAVY);
        self.button(
            c,
            Rect(700, 657, 278, 48),
            "Stop research...",
            Show(StopPaper(id)),
            BOX,
        );
        self.button(c, Rect(990, 657, 278, 48), "Return to lab", Show(Home), SKY);
    }

    fn stop_paper(&mut self, c: &mut Canvas, id: usize) {
        let Some(study) = self.g.paper_study(id) else {
            self.paper_detail(c, id);
            return;
        };
        c.panel(Rect(322, 196, 796, 401), PAPER, BORDER);
        icon(c, 3, 649, 213, 141);
        c.center(
            720,
            354,
            6,
            &format!("Stop work on {}?", TECH[id].name),
            NAVY,
        );
        let people = self.g.roster(study.staff);
        c.center(720, 406, 4, &format!("Authors released    {people}"), MUTED);
        c.center(
            720,
            450,
            4,
            &format!(
                "You lose the draft and the {} RP you spent.",
                TECH[id].price
            ),
            RED,
        );
        self.button(
            c,
            Rect(404, 510, 296, 49),
            "Keep writing",
            Show(Paper(id)),
            SKY,
        );
        self.button(
            c,
            Rect(740, 510, 296, 49),
            "Stop and lose progress",
            CancelPaper(id),
            RED,
        );
    }
}

#[cfg(test)]
mod tests;
