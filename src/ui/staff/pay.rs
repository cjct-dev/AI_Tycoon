//! Retention offers and their impact on payroll and existing work.
use super::*;

impl App {
    pub(in crate::ui) fn pay_reviews(&mut self, c: &mut Canvas) {
        c.text(172, 156, 5, "Staff with other offers", NAVY);
        let mut totals = self.g.clone();
        let _ = totals.match_all_offers();
        let net = self.g.net();
        let payroll = self.g.payroll();
        let total_payroll = totals.payroll();
        let raises = total_payroll - payroll;
        let count = self
            .g
            .team
            .iter()
            .filter(|p| p.requested_raise().is_some())
            .count();
        if count > 1 {
            self.button(
                c,
                Rect(907, 146, 362, 39),
                &format!("Keep all {count}    /    +{} per day", money(raises)),
                KeepAll,
                MINT,
            );
        }
        c.fit(172,196,1093,3,"Match the raise to keep them on duty. Open Options to sponsor a course or let them take the other offer.",MUTED);
        let mut n = 0;
        for i in 1..self.g.team.len() {
            let p = &self.g.team[i];
            let Some(extra) = p.requested_raise() else {
                continue;
            };
            let y = 241 + n * 66;
            n += 1;
            c.round(Rect(170, y, 1100, 61), 12, INSET);
            art::paint(c, &format!("portrait{}", p.name), 177, y + 1, 59);
            c.text(244, y + 6, 3, NAMES[p.name], NAVY);
            c.fit(244, y + 32, 165, 1, ROLES[p.role], MUTED);
            compact(c, p, 416, y + 12);
            c.fit(
                762,
                y + 7,
                139,
                2,
                &format!("{} to {}/d", money(p.salary()), money(p.salary() + extra)),
                NAVY,
            );
            c.fit(
                762,
                y + 33,
                141,
                1,
                &format!("Net {}/d", delta(net - extra)),
                if net < extra { RED } else { MUTED },
            );
            self.button(
                c,
                Rect(908, y + 10, 131, 39),
                "Options...",
                Show(Offer(i)),
                BOX,
            );
            self.button(
                c,
                Rect(1051, y + 10, 205, 39),
                &format!("Keep   +{}/day", money(extra)),
                Settle(i, true),
                MINT,
            );
        }
        if n < 6 {
            let y = 617;
            c.round(Rect(170, y, 1100, 85), 13, 0xe3effe);
            c.text(
                188,
                y + 13,
                4,
                &format!("Current payroll    {}/day", money(payroll)),
                NAVY,
            );
            c.fit(189,y+48,1049,2,&format!("Keeping everyone brings payroll to {}/day and net cash flow to {}/day from tomorrow.",money(total_payroll),delta(net - raises)),MUTED);
            c.right(
                1250,
                y + 13,
                4,
                &format!("Current net    {}/day", delta(net)),
                SKY,
            );
        }
    }

    pub(in crate::ui) fn retention(&mut self, c: &mut Canvas, i: usize) {
        let p = self.g.team[i].clone();
        let Some(extra) = p.requested_raise() else {
            return;
        };
        let name = NAMES[p.name];
        self.button(
            c,
            Rect(626, 79, 246, 40),
            "<   Pay reviews",
            Show(PayReview),
            BOX,
        );
        c.round(Rect(170, 157, 1099, 128), 17, INSET);
        art::paint(c, &format!("portrait{}", p.name), 183, 159, 123);
        c.text(
            326,
            179,
            5,
            &format!("{name}   /   {}", ROLES[p.role]),
            NAVY,
        );
        c.fit(
            327,
            220,
            494,
            2,
            &format!(
                "{} a day now    /    {} a day offered elsewhere",
                money(p.salary()),
                money(p.salary() + extra)
            ),
            MUTED,
        );
        compact(c, &p, 908, 198);
        let mut depart = self.g.clone();
        if depart.settle_pay(i, false).is_err() {
            return;
        }
        let mut course = self.g.clone();
        let offer = p.course_offer();
        let tuition = offer.map_or(0, |o| o.fee);
        let affordable = tuition <= self.g.cash;
        // The preview uses the real course and the employee's actual absence,
        // including capacity loss if this employee contributes Systems ranks.
        if !affordable {
            course.cash = tuition;
        }
        let has_course = course.sponsor_course(i).is_ok();
        let gap = self.g.course_days();
        let (net, capacity, day) = (self.g.net(), self.g.capacity(), self.g.day);
        let mut compare = |column: i32,
                           heading: &str,
                           label: &str,
                           note: &str,
                           daily: &str,
                           payroll: &str,
                           button: &str,
                           action: Option<Action>,
                           ink: Color| {
            let x = 170 + column * 371;
            let left = x + 20;
            c.panel(Rect(x, 307, 357, 399), INSET, BOX);
            c.fit(left, 326, 315, 5, heading, NAVY);
            c.fit(left, 372, 315, 4, label, ink);
            c.paragraph(Rect(left, 414, 317, 114), 3, note, MUTED);
            c.rect(left, 542, 317, 1, BORDER);
            c.fit(left, 559, 317, 2, daily, NAVY);
            c.fit(left, 590, 317, 2, payroll, MUTED);
            let rect = Rect(left, 635, 317, 49);
            if let Some(a) = action {
                self.button(c, rect, button, a, ink)
            } else {
                c.round(rect, 14, BOX);
                c.center(left + 158, 650, 2, button, MUTED);
            }
        };
        compare(
            0,
            "Match the offer",
            &format!("+{} per day", money(extra)),
            &format!(
                "Keep {name} on duty today. All current skills remain available for projects, research and serving."
            ),
            &format!("Daily net   {}", delta(net - extra)),
            &format!("Capacity   {capacity} CU"),
            "Match and keep",
            Some(Settle(i, true)),
            MINT,
        );
        if let Some(o) = offer.filter(|_| has_course) {
            let skill = SKILLS[o.skill];
            let rank = p.rank(o.skill) + 1;
            let short = course.served() < course.load();
            let message = format!(
                "{name} wants {skill} training. Pay {} now for rank {rank} and half the raise. {gap} paid days away, back on day {}.",
                money(tuition),
                day + gap
            );
            compare(
                1,
                "Sponsor a course",
                &format!("+{} per day", money(o.raise)),
                &message,
                &format!("Net while away   {}/day", delta(course.net())),
                &format!(
                    "{} CU while away{}",
                    course.capacity(),
                    if short { "    /    Traffic lost" } else { "" }
                ),
                if affordable {
                    "Fund course and keep"
                } else {
                    "Not enough cash"
                },
                affordable.then_some(Sponsor(i)),
                LILAC,
            );
        } else {
            compare(
                1,
                "Sponsor a course",
                "All skills at rank 4",
                "There are no more courses to take. Match the salary to keep this team member.",
                "",
                "",
                "No course available",
                None,
                LILAC,
            );
        }
        compare(
            2,
            "Part ways",
            &format!("Save {} per day", money(p.salary())),
            &format!(
                "{name} leaves today, freeing a desk. They can reapply in 30 days at the higher salary. Reputation stays the same."
            ),
            &format!("Daily net   {}", delta(depart.net())),
            &format!(
                "Capacity   {} CU{}",
                depart.capacity(),
                if depart.served() < depart.load() {
                    "    /    Traffic lost"
                } else {
                    ""
                }
            ),
            &format!("Let {name} leave"),
            Some(Settle(i, false)),
            RED,
        );
    }
}
