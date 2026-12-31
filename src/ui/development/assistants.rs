//! A lab-wide preference applies only to newly scheduled work.
use super::*;
use frontier_lab::careers::MAX_PRACTICE_DAYS;

impl App {
    pub(in crate::ui) fn assistants(&mut self, c: &mut Canvas) {
        c.text(173, 162, 5, "Use your own models at work", NAVY);
        c.fit(174, 209, 1094, 3, "Pick a default for new jobs. Existing teams keep their tools. A human still signs off each result.", MUTED);
        let plan = if self.bench.back == Experiments {
            self.bench.plan
        } else {
            self.plan
        };
        let k = plan.kind;
        let pilot = self.bench.back == Experiments && self.g.needs_program(k);
        let task = self
            .g
            .progress(k)
            .map_or(Task::Data, |s| s.study(program(k).unwrap()).task);
        let mut preview = self.planning_copy();
        if k != self.plan.kind {
            preview.selection = None;
        }
        let mut manual_days = 0;
        for (i, helper) in Assistant::ALL.into_iter().enumerate() {
            let x = 172 + 370 * i as i32;
            let active = helper == self.g.development.helper;
            let unlocked = helper.available(&self.g);
            c.panel(
                Rect(x, 259, 351, 311),
                if active { TEAL } else { INSET },
                if active { MINT } else { BOX },
            );
            if i == 0 {
                icon(c, 1, x + 12, 276, 60);
            } else {
                job(c, [0, 5, 10][i], x + 12, 276, 60);
            }
            c.fit(x + 83, 293, 254, 4, helper.name(), NAVY);
            preview.development.helper = helper;
            let (cost, days, copy) = if pilot {
                let q = preview
                    .pilot_quote(k, self.bench.staff, self.bench.method)
                    .unwrap();
                (q.tool_cost, q.days, helper.task_note(task))
            } else {
                let quote = preview.forecast(plan);
                let note = [
                    "Prepare data, code and feedback with your own team.",
                    "Draft data scripts and tests. An engineer reviews changes before use.",
                    "Run bounded comparisons and prepare feedback in a private sandbox.",
                ][i];
                (helper.fee(plan.cost()), quote.days, note)
            };
            c.paragraph(Rect(x + 20, 341, 311, 84), 3, copy, MUTED);
            if helper == Assistant::Off {
                manual_days = days;
            }
            let (timing, ink) = match manual_days - days {
                _ if helper == Assistant::Off => ("Baseline".into(), MUTED),
                0 => ("No time saved".into(), GOLD),
                1 => ("Save 1 day".into(), MINT),
                -1 => ("Adds 1 day".into(), RED),
                n if n > 0 => (format!("Save {n} days"), MINT),
                n => (format!("Adds {} days", -n), RED),
            };
            c.fit(
                x + 20,
                424,
                163,
                3,
                &timing,
                if unlocked { ink } else { MUTED },
            );
            let practice = days.min(i32::from(MAX_PRACTICE_DAYS));
            c.right(x + 330, 425, 2, &format!("{practice}d practice"), MUTED);
            let price = if cost == 0 {
                "No fee".into()
            } else {
                format!("{} fee (+{}%)", money(cost), helper.rate())
            };
            c.fit(
                x + 20,
                456,
                307,
                3,
                &format!("{days} days    /    {price}"),
                if unlocked { NAVY } else { MUTED },
            );
            if unlocked {
                self.button(
                    c,
                    Rect(x + 17, 500, 317, 49),
                    if active {
                        "In use for new jobs"
                    } else {
                        "Use on new jobs"
                    },
                    Pilot(Use(helper)),
                    if active { MINT } else { SKY },
                );
            } else {
                c.center(x + 175, 511, 2, "Pass this project to unlock", GOLD);
            }
        }
        c.fit(
            173,
            599,
            1094,
            3,
            &format!(
                "Forecast for {}   /   {}",
                BRIEFS[k].title,
                if pilot {
                    "Next pilot"
                } else {
                    "Current training plan"
                }
            ),
            NAVY,
        );
        c.paragraph(Rect(174, 643, 736, 66), 2, &format!("Fees cover private inference. GPU fitting, final tests and audits take the same time. Each person earns practice for up to {MAX_PRACTICE_DAYS} days on this job."), MUTED);
        self.button(
            c,
            Rect(949, 645, 319, 53),
            "Done",
            Show(self.bench.back),
            MINT,
        );
    }
}
