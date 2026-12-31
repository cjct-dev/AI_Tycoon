//! Hiring and staff development. One selected profile contains
//! the detailed development choices. The roster stays visible for comparison.
mod pay;
use super::*;
use frontier_lab::careers::{SKILLS, TRACKS, Visit as Trip};

const INKS: [u32; 5] = [GOLD, SKY, MINT, LILAC, 0xab4c18];
const FAINT: [u32; 5] = [0xffefd6, 0xe2efff, 0xdaf6ee, 0xefe8fe, 0xffebdc];
const SPECIALTY: [&str; 5] = [
    "Faster work across all phases",
    "Quicker data prep and better scores",
    "Faster fitting and better scores",
    "Faster tests and stronger reviews",
    "More local CU and fewer incidents",
];

const EFFECT: [&str; 5] = [
    "Leadership speeds all phases and raises score and assurance.",
    "Data speeds preparation and raises score and assurance.",
    "ML speeds model fitting and raises the starting score.",
    "Safety speeds evaluation and raises score and assurance.",
    "Systems adds 8% of base local CU per rank and raises assurance.",
];

/// Papers, courses and staff projects all remove systems skills from
/// operations. Apply the same exclusion as an absence for this preview.
pub(super) fn absence(g: &Game, mask: u32) -> Option<(String, bool)> {
    if g.team_skill(mask, 4) == 0 {
        return None;
    }
    let mut future = g.clone();
    for p in &mut future.team {
        if mask & (1 << p.name) != 0 {
            p.course = 1;
        }
    }
    let (capacity, available) = (g.capacity(), future.capacity());
    if available == capacity {
        return None;
    }
    let served = future.served();
    let impact = served < g.served();
    let msg = if impact {
        let lost = g.income() - future.income();
        let demand = g.load();
        if lost > 0 {
            format!(
                "Capacity {available} CU. APIs serve {served}/{demand} CU. {} less today.",
                money(lost)
            )
        } else {
            format!("Capacity falls to {available} CU. APIs serve {served} of {demand} CU.")
        }
    } else {
        format!("Capacity falls from {capacity} to {available} CU while away.")
    };
    Some((msg, impact))
}

fn skill_bar(c: &mut Canvas, p: &Person, skill: usize, x: i32, y: i32, w: i32) {
    let (xp, total) = p.experience(skill);
    let rank = p.rank(skill);
    let step = w / 4;
    for n in 0..4 {
        let r = Rect(x + n * step, y, step - 3, 9);
        c.round(r, 4, if n < rank { INKS[skill] } else { BORDER });
        if n == rank && xp > 0 && total > 0 {
            let part = (r.2 * xp as i32 / total as i32).max(3);
            c.round(Rect(r.0, y, part, 9), 3, mix(INKS[skill], PAPER, 92));
        }
    }
}
fn compact(c: &mut Canvas, p: &Person, x: i32, y: i32) {
    for s in 1..SKILLS.len() {
        let xx = x + (s as i32 - 1) * 84;
        c.fit(
            xx,
            y,
            78,
            1,
            &format!("{}  {}", SKILLS[s], p.rank(s)),
            INKS[s],
        );
        skill_bar(c, p, s, xx, y + 24, 72);
    }
}

impl App {
    pub(super) fn team(&mut self, c: &mut Canvas) {
        let (n, office) = (self.g.team.len(), self.g.office);
        let free = DESKS[office] - n;
        let selected = match self.page {
            Member(i) => Some(i),
            _ if free == 0 => Some(0),
            _ => None,
        };
        if self.g.completed() >= 3 {
            self.button(
                c,
                Rect(513, 79, 175, 39),
                "Staff projects",
                Show(SideProjects),
                LILAC,
            );
        }
        self.button(c, Rect(700, 79, 177, 39), "Staff schedule", Show(Work), BOX);
        c.text(
            171,
            158,
            5,
            &format!("Team    {n}/{} desks", DESKS[office]),
            NAVY,
        );
        c.right(
            724,
            161,
            3,
            &format!("{} payroll / day", money(self.g.payroll())),
            MUTED,
        );
        for i in 0..n {
            let p = self.g.team[i].clone();
            let y = 203 + i as i32 * 59;
            let r = Rect(168, y, 561, 54);
            let here = selected == Some(i);
            let hot = self.hit(r, Show(Member(i)));
            c.panel(
                r,
                if here { 0xe0efff } else { INSET },
                if here || hot { SKY } else { BOX },
            );
            art::paint(c, &format!("portrait{}", p.name), 176, y + 1, 52);
            c.fit(
                237,
                y + 5,
                157,
                3,
                &format!("{}   /   {}", NAMES[p.name], p.level),
                NAVY,
            );
            c.fit(237, y + 28, 166, 1, ROLES[p.role], MUTED);
            let (status, ink) = match self.g.busy_label(p.name) {
                Some(label) if p.course > 0 => (label, GOLD),
                Some(label) => (label, SKY),
                None => ("Available".into(), MINT),
            };
            c.fit(412, y + 7, 182, 2, &status, ink);
            skill_bar(c, &p, p.role, 412, y + 34, 139);
            let salary = if i == 0 {
                "Unpaid".into()
            } else {
                format!("{}/d", money(p.salary()))
            };
            c.right(682, y + 15, 2, &salary, MUTED);
            c.text(697, y + 13, 4, ">", if here { SKY } else { MUTED });
        }
        let y = 203 + n as i32 * 59;
        if n < 8 {
            if free > 0 {
                self.button(
                    c,
                    Rect(169, y + 4, 559, 44),
                    &format!(
                        "Recruit     /     {free} free {} >",
                        if free == 1 { "desk" } else { "desks" }
                    ),
                    Show(Team),
                    if selected.is_some() { SKY } else { BOX },
                );
            } else {
                self.button(
                    c,
                    Rect(169, y + 4, 559, 44),
                    "All desks filled   /   Explore larger offices",
                    Show(Build),
                    SKY,
                );
            }
        }
        if n <= 5 {
            c.text(173, 568, 4, "Growing your team", NAVY);
            c.paragraph(Rect(173,605,551,63),3,"People learn from the work they do. Click a name to study another skill or send your founder on a trip. Staff away from the lab still draw pay.",MUTED);
        }
        c.fit(
            171,
            685,
            555,
            2,
            &format!(
                "On duty     Data {}      ML {}      Safety {}      Systems {}",
                self.g.skill(1),
                self.g.skill(2),
                self.g.skill(3),
                self.g.skill(4)
            ),
            SKY,
        );
        c.rect(748, 157, 1, 552, BORDER);
        if let Some(i) = selected {
            self.member(c, i);
            return;
        }
        c.text(773, 158, 5, "Choose a vacancy", NAVY);
        c.fit(
            773,
            196,
            493,
            2,
            "Compare skills, hiring fees and daily pay for each role.",
            MUTED,
        );
        for role in 1..=4 {
            let y = 237 + (role as i32 - 1) * 108;
            // The first available applicant may be a specialist or a returning
            // employee on a higher salary. Quote the offer the player can take.
            let applicant = self.g.applicant(role, 0);
            let quote = applicant.as_ref().map_or_else(
                || "No applicants available".to_owned(),
                |a| {
                    format!(
                        "From {}    /    {} a day",
                        money(a.fee),
                        money(a.person.salary())
                    )
                },
            );
            c.round(Rect(770, y, 501, 99), 13, FAINT[role]);
            c.round(Rect(771, y + 17, 5, 65), 2, INKS[role]);
            c.text(789, y + 10, 4, ROLES[role], NAVY);
            c.fit(789, y + 42, 295, 2, SPECIALTY[role], MUTED);
            c.fit(789, y + 68, 295, 1, &quote, INKS[role]);
            self.button(
                c,
                Rect(1093, y + 26, 160, 43),
                if applicant.is_some() {
                    "Applicants  >"
                } else {
                    "Availability  >"
                },
                Show(Applicants(role)),
                if applicant.is_some() { INKS[role] } else { BOX },
            );
        }
        c.fit(
            773,
            680,
            495,
            2,
            "Skills can cross roles. Retrain a teammate to fill a gap.",
            MUTED,
        );
    }
    fn member(&mut self, c: &mut Canvas, i: usize) {
        let p = self.g.team[i].clone();
        let id = p.name;
        let busy = self.g.staff_busy(id);
        art::paint(c, &format!("portrait{id}"), 762, 147, 78);
        c.text(848, 153, 5, NAMES[id], NAVY);
        c.fit(
            848,
            188,
            252,
            2,
            &format!("{}   /   Rank {}", ROLES[p.role], p.level),
            MUTED,
        );
        let jump = if let Some(k) = self.g.model_job(id) {
            Some(("Project", Crew(Some(k))))
        } else if let Some(k) = self.g.paper_assignment(id) {
            Some(("Paper", Paper(k)))
        } else if self.g.assignment_days(i) > 0 {
            Some(("Staff project", SideProjects))
        } else if !busy && i > 0 {
            Some(("Let go", Fire(i)))
        } else {
            None
        };
        if let Some(k) = self.g.pilot_assignment(id) {
            self.button(
                c,
                Rect(1121, 165, 144, 38),
                "Pilot",
                Pilot(development::Command::Open(k)),
                BOX,
            );
        } else if let Some((label, dest)) = jump {
            self.button(c, Rect(1121, 165, 144, 38), label, Show(dest), BOX);
        }
        let status = if p.course > 0 {
            format!(
                "{}    /    Back on day {}",
                p.away_label(),
                self.g.day + p.course
            )
        } else if let Some(job) = self.g.busy_label(id) {
            format!("Assigned to {job}. Finish first to train.")
        } else {
            format!(
                "Courses take {} days off site. Practice reduces the fee.",
                self.g.course_days()
            )
        };
        let mut status = (status, if busy { GOLD } else { MUTED });
        let away = (!busy).then(|| absence(&self.g, 1 << id)).flatten();
        for s in usize::from(i > 0)..SKILLS.len() {
            let y = 267 + (s - usize::from(i > 0)) as i32 * 57;
            let row = Rect(770, y, 501, 53);
            let hover = row.has(self.mouse);
            c.round(row, 10, if hover { FAINT[s] } else { INSET });
            if hover {
                status = (EFFECT[s].into(), INKS[s]);
            }
            c.text(
                783,
                y + 4,
                2,
                &format!("{}    {}", SKILLS[s], p.rank(s)),
                INKS[s],
            );
            let (xp, total) = p.experience(s);
            if total > 0 {
                c.right(1096, y + 6, 1, &format!("{xp}/{total} XP"), MUTED);
            }
            skill_bar(c, &p, s, 783, y + 32, 303);
            if let Some(price) = p.course_price(s) {
                if !busy {
                    self.button(
                        c,
                        Rect(1115, y + 8, 143, 35),
                        &format!("Train   {}", money(price)),
                        if s == p.role { Teach(i) } else { Class(i, s) },
                        if self.g.cash < price {
                            BOX
                        } else if away.as_ref().is_some_and(|(_, short)| *short) {
                            GOLD
                        } else {
                            MINT
                        },
                    )
                } else if p.studying() == Some(s) {
                    c.text(1121, y + 5, 1, "Studying", SKY);
                    c.progress(
                        Rect(1121, y + 32, 126, 8),
                        1. - p.course as f32 / self.g.course_length(i) as f32,
                        SKY,
                    );
                } else {
                    c.right(1254, y + 15, 2, &money(price), MUTED);
                }
            } else {
                c.right(1254, y + 15, 2, "Mastered", MINT);
            }
        }
        if i == 0 {
            c.text(773, 557, 3, "Founder invitations", NAVY);
            c.fit(
                952,
                559,
                306,
                1,
                "Next invite in 30d after a talk, 20d after press.",
                MUTED,
            );
            for (j, v) in [Trip::Conference, Trip::Press].into_iter().enumerate() {
                let x = 769 + j as i32 * 257;
                let lock = self.g.visit_lock(v);
                let gain = v.reputation().min(100 - self.g.rep);
                let text = format!(
                    "{}d   +{gain} reputation{}",
                    v.days(),
                    if matches!(v, Trip::Conference) {
                        " & 1 RP"
                    } else {
                        ""
                    }
                );
                c.round(Rect(x, 587, 245, 118), 12, INSET);
                c.text(x + 11, 595, 3, v.label(), NAVY);
                c.fit(x + 11, 622, 224, 1, &text, MUTED);
                if let Some(why) = lock {
                    c.fit(x + 11, 661, 221, 2, &why, GOLD);
                } else {
                    let label = if v.cost() > 0 {
                        format!("Attend   {}", money(v.cost()))
                    } else {
                        "Attend   /   Free".into()
                    };
                    let tone = if away.as_ref().is_some_and(|(_, short)| *short) {
                        GOLD
                    } else {
                        SKY
                    };
                    self.button(c, Rect(x + 10, 651, 225, 39), &label, Visit(v), tone);
                }
            }
        } else {
            c.text(774, 516, 4, &format!("{} per day", money(p.salary())), NAVY);
            if let Some(n) = p.until_review() {
                c.fit(
                    774,
                    553,
                    493,
                    2,
                    &format!(
                        "Pay review after {n} more skill {}.",
                        if n == 1 { "increase" } else { "increases" }
                    ),
                    GOLD,
                );
            }
            c.paragraph(Rect(774,591,490,64),3,"People gain experience in their specialty and the project's subject. Courses advance the skill you choose by one rank.",MUTED);
            self.button(
                c,
                Rect(773, 665, 492, 40),
                "Staff schedule",
                Show(Work),
                BOX,
            );
        }
        if let Some((msg, short)) = away
            && matches!(self.hot, Some(Teach(_) | Class(_, _) | Visit(_)))
        {
            status = (msg, if short { RED } else { GOLD });
        }
        c.fit(774, 232, 489, 2, &status.0, status.1);
    }

    pub(super) fn applicants(&mut self, c: &mut Canvas, role: usize) {
        self.button(c, Rect(593, 78, 282, 41), "Your team", Show(Team), BOX);
        for s in 1..5 {
            self.button(
                c,
                Rect(171 + (s - 1) as i32 * 278, 157, 264, 43),
                ROLES[s],
                Show(Applicants(s)),
                if s == role { INKS[s] } else { BOX },
            );
        }
        c.text(174, 225, 4, "Candidate shortlist", NAVY);
        c.fit(
            460,
            228,
            801,
            2,
            "Whole bars count now. Partial bars show progress to the next rank.",
            MUTED,
        );
        let candidates = self.g.shortlist(role);
        let count = candidates.len() as i32;
        let current = self.g.capacity();
        let mut after = self.g.clone();
        for (j, candidate) in candidates.into_iter().enumerate() {
            let p = &candidate.person;
            let y = 271 + j as i32 * 121;
            let r = Rect(171, y, 1096, 111);
            let affordable = self.g.cash >= candidate.fee;
            c.panel(
                r,
                if r.has(self.mouse) {
                    FAINT[role]
                } else {
                    INSET
                },
                BOX,
            );
            art::paint(c, &format!("portrait{}", p.name), 181, y + 4, 104);
            c.text(298, y + 20, 5, NAMES[p.name], NAVY);
            c.fit(
                298,
                y + 58,
                135,
                2,
                if candidate.returning {
                    "Returning"
                } else {
                    TRACKS[candidate.track]
                },
                INKS[role],
            );
            c.rect(440, y + 16, 1, 79, BORDER);
            compact(c, p, 460, y + 35);
            c.rect(800, y + 16, 1, 79, BORDER);
            c.text(
                820,
                y + 22,
                3,
                &format!("{} per day", money(p.salary())),
                NAVY,
            );
            after.team.push(candidate.person);
            let net = after.net();
            let capacity = after.capacity();
            after.team.pop();
            let left = self.g.cash - candidate.fee;
            let (detail, ink) = if left < 0 {
                (format!("Need {} more", money(-left)), RED)
            } else if capacity != current {
                (format!("{current} to {capacity} CU"), SKY)
            } else if net < 0 {
                let days = left / -net;
                (
                    format!("{} left  /  {days} days", money(left)),
                    if days < 15 { RED } else { MUTED },
                )
            } else {
                (format!("{} left", money(left)), MUTED)
            };
            c.fit(820, y + 84, 202, 1, &detail, ink);
            c.fit(
                820,
                y + 60,
                202,
                2,
                &format!("Net after hire   {}/d", delta(net)),
                if net < 0 { GOLD } else { MINT },
            );
            self.button(
                c,
                Rect(1037, y + 31, 209, 48),
                &format!("Hire    {}", money(candidate.fee)),
                if j == 0 { Hire(role) } else { Recruit(role, j) },
                if affordable { MINT } else { BOX },
            );
        }
        let y = if count == 0 {
            c.wrap(175,294,1047,4,"No applicants are available in this specialty. Try another role or cross-train a teammate. Former employees can reapply after 30 days.",GOLD);
            481
        } else {
            271 + count * 121
        };
        c.fit(
            176,
            y + 9,
            1085,
            2,
            &format!(
                "{} Skills count towards project requirements across all roles.",
                BENEFITS[role]
            ),
            MUTED,
        );
        c.fit(176,y+43,1085,2,"New hires request a raise after two new skill ranks. Declining the request means they take another offer.",GOLD);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn course_preview_shows_lost_sales_before_enrollment() {
        let mut g = Game {
            cash: 30_000,
            ..Game::default()
        };
        g.hire(4).unwrap();
        g.team[1].level = 4;
        g.buy(1, 0).unwrap();
        g.apis.push(Api {
            kind: 14,
            score: 90,
            age: 0,
            price: 1,
            student: false,
            compact: false,
            arch: 0,
        });
        let earned = g.income();
        let mut app = App::new(g);
        let mut canvas = Canvas::new(W, H);
        app.act(Show(Member(1)));
        app.mouse = (1190, 293);
        app.draw(&mut canvas, 0.);
        assert_eq!(app.g.income(), earned);
        app.g.train_skill(1, 1).unwrap();
        let lost = earned - app.g.income();
        assert!(lost > 0);
        let warning = format!("{} less today.", money(lost));
        assert!(canvas.labels.iter().any(|(_, s)| s.ends_with(&warning)));
    }

    #[test]
    fn vacancy_prices_follow_the_current_shortlist() {
        let mut lab = Game {
            office: 2,
            cash: 30_000,
            ..Game::default()
        };
        lab.hire(1).unwrap();
        lab.hire(1).unwrap();
        let mut app = App::new(lab);
        let mut canvas = Canvas::new(W, H);
        app.act(Show(Team));
        app.draw(&mut canvas, 0.);
        assert!(
            canvas
                .labels
                .iter()
                .any(|(_, text)| text.contains("From $1,250") && text.contains("$38 a day"))
        );
        while app.g.applicant(1, 0).is_some() {
            app.g.hire(1).unwrap();
        }
        app.draw(&mut canvas, 0.);
        assert!(
            canvas
                .labels
                .iter()
                .any(|(_, text)| text == "No applicants available")
        );
    }
}
