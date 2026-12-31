//! Read completed study results without replacing the active draft.
use super::*;

impl App {
    pub(super) fn notebook(&mut self, c: &mut Canvas, p: &Program, state: Progress) {
        let k = self.bench.plan.kind;
        let ready = !self.g.needs_program(k);
        job(c, k, 172, 155, 66);
        c.fit(250, 166, 415, 5, BRIEFS[k].title, NAVY);
        c.text(
            250,
            205,
            2,
            if ready {
                "Ready for full training"
            } else {
                "Results so far"
            },
            MINT,
        );
        for (i, &ink) in INK.iter().enumerate() {
            let x = 746 + i as i32 * 263;
            c.fit(x, 166, 249, 2, p.axes[i], ink);
            if state.step > 0 {
                c.text(
                    x,
                    194,
                    5,
                    &format!("{} / {}", state.achieved[i], state.target[i]),
                    NAVY,
                );
            } else {
                c.text(x, 194, 3, "Reference data", NAVY);
            }
        }
        let mut rows = Vec::with_capacity(state.step);
        let mut spent = 0;
        let mut days = 0;
        let mut saved_days = 0;
        for &r in self.g.development.notebook.iter().filter(|r| r.kind == k) {
            rows.push(r);
            spent += r.fee;
            days += r.days;
            saved_days += r.saved;
        }
        let selected = self.selected_study().unwrap_or(0);
        let offset = selected / 6 * 6;
        if offset > 0 {
            self.button(
                c,
                Rect(171, 247, 453, 31),
                "Earlier tests",
                Pilot(Notebook(offset - 1)),
                BOX,
            );
        }
        for (i, r) in rows.iter().skip(offset).take(6).enumerate() {
            let active = r.step == selected;
            let rect = Rect(171, 285 + 48 * i as i32, 453, 42);
            let hover = self.hit(rect, Pilot(Notebook(r.step)));
            c.panel(
                rect,
                if active {
                    BLUE
                } else if hover {
                    TEAL
                } else {
                    INSET
                },
                if active { SKY } else { BOX },
            );
            c.fit(
                185,
                rect.1 + 9,
                305,
                3,
                &format!("{}    {}", r.step + 1, r.study().method_name(k, r.method)),
                NAVY,
            );
            c.right(538, rect.1 + 10, 2, &format!("+{}", r.gains[0]), SKY);
            c.right(601, rect.1 + 10, 2, &format!("+{}", r.gains[1]), LILAC);
        }
        if state.step > offset + 6 {
            self.button(
                c,
                Rect(171, 581, 453, 34),
                "Later tests",
                Pilot(Notebook(offset + 6)),
                BOX,
            );
        }
        if let Some(r) = rows.get(selected).copied() {
            let study = r.study();
            c.panel(Rect(657, 256, 610, 351), INSET, BOX);
            c.fit(680, 281, 561, 4, study.question, NAVY);
            c.paragraph(
                Rect(680, 328, 561, 65),
                3,
                study.methods[r.method].test,
                MUTED,
            );
            c.paragraph(Rect(680, 400, 561, 103), 3, study.lesson, NAVY);
            c.fit(
                680,
                513,
                563,
                2,
                &format!(
                    "{} days     /     {}     /     {}",
                    r.days,
                    money(r.fee),
                    r.helper.name()
                ),
                SKY,
            );
            if let Some(arch) = self.g.validated_design(k) {
                c.fit(
                    680,
                    557,
                    562,
                    3,
                    &format!(
                        "{} validated     +3 score",
                        self.bench.plan.architectures()[arch].name
                    ),
                    MINT,
                );
            }
        } else {
            c.paragraph(Rect(178, 295, 781, 129), 4, "The lab has an existing reference design. You can start another training run without repeating these experiments.", NAVY);
        }
        c.fit(
            173,
            648,
            535,
            3,
            &format!("Pilots   /   {days} days   /   {}", money(spent)),
            NAVY,
        );
        c.fit(173, 679, 535, 2, &saved(saved_days), MUTED);
        if ready {
            if self.g.passed(5) || self.g.passed(10) {
                self.button(
                    c,
                    Rect(707, 645, 214, 53),
                    "Lab tools",
                    Show(Assistants),
                    BOX,
                );
            }
            self.button(
                c,
                Rect(939, 645, 329, 53),
                "Plan full run",
                Pilot(Plan),
                MINT,
            );
        } else {
            self.button(
                c,
                Rect(909, 645, 359, 53),
                "Continue experiments",
                Pilot(Continue),
                MINT,
            );
        }
    }
}
