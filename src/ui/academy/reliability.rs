//! Two scoring rules applied to the same single-run probabilities.
//! Cases use fixed logs so changing the chart never changes the evidence.
use super::*;
use crate::lesson::reliability::{Control, MAX_RUNS, Metric, RATES, TASKS, Trial, Verdict};

const REVIEW: i32 = 840;
const REVIEW_WIDTH: i32 = RIGHT - REVIEW;
const CHART: Rect = Rect(LEFT, 342, 402, 260);
const TOP: i32 = 450;
const BASE: i32 = 535;

fn percent(p: f64) -> String {
    // Never round a probability of failure away at the highest setting.
    if (0.9995..1.).contains(&p) {
        ">99.9%".into()
    } else {
        format!("{:.1}%", 100. * p)
    }
}

fn center(k: usize) -> i32 {
    509 + (k as i32 - 1) * 68
}

fn chart(c: &mut Canvas, trial: Trial) {
    c.round(CHART, 14, INSET);
    let k = trial.runs;
    let (any, all) = trial.odds(k);
    for (x, label, symbol, p, color) in [
        (440, "At least one", '@', any, SKY),
        (640, "Every run", '^', all, LILAC),
    ] {
        if symbol == '@' {
            c.oval(x + 5, 364, 5, 5, color);
        } else {
            c.round(Rect(x, 359, 10, 10), 2, color);
        }
        c.text(x + 17, 353, 2, label, NAVY);
        c.text(x, 375, 6, &percent(p), color);
        c.right(x + 170, 386, 1, &format!("pass{symbol}{k}"), color);
    }
    let assumption = if trial.copies {
        "Copies always share the first run's outcome."
    } else {
        "Independent runs here. Real errors can be linked."
    };
    c.text(440, 414, 1, assumption, MUTED);
    c.round(
        Rect(center(k) - 20, TOP - 7, 40, BASE - TOP + 14),
        8,
        mix(INSET, SKY, 24),
    );
    for (y, label) in [(TOP, "100%"), ((TOP + BASE) / 2, "50%"), (BASE, "0%")] {
        c.right(476, y - 9, 0, label, MUTED);
        c.rect(486, y, 314, 1, BORDER);
    }
    let y = |v: f64| BASE - ((BASE - TOP) as f64 * v).round() as i32;
    for n in 2..=MAX_RUNS {
        let (a, b) = trial.odds(n - 1);
        let (aa, bb) = trial.odds(n);
        if trial.copies {
            c.stroke(center(n - 1), y(a), center(n), y(aa), 3, MUTED);
        } else {
            c.stroke(center(n - 1), y(a), center(n), y(aa), 3, SKY);
            c.stroke(center(n - 1), y(b), center(n), y(bb), 3, LILAC);
        }
    }
    for n in 1..=MAX_RUNS {
        let (any, all) = trial.odds(n);
        let r = if n == k { 7 } else { 5 };
        let x = center(n);
        // Nest a square inside a circle when the metrics coincide.
        let same = y(any) == y(all);
        let circle = r + 2 * i32::from(same);
        c.oval(x, y(any), circle + 2, circle + 2, PANEL);
        c.oval(x, y(any), circle, circle, SKY);
        let s = if same { r - 3 } else { r };
        c.round(
            Rect(x - s - 1, y(all) - s - 1, 2 * s + 3, 2 * s + 3),
            2,
            PANEL,
        );
        c.round(Rect(x - s, y(all) - s, 2 * s + 1, 2 * s + 1), 1, LILAC);
    }
    c.text(438, 563, 0, "RUNS", MUTED);
}

fn feedback(c: &mut Canvas, trial: Trial, done: usize) {
    let task = &TASKS[trial.task];
    let choice = trial.answers[trial.task];
    if trial.solved() {
        let label = if done == TASKS.len() {
            "All three reviews complete".into()
        } else {
            format!(
                "{} reviewed    /    {done} of {} complete",
                task.name,
                TASKS.len()
            )
        };
        let (any, all) = trial.odds(trial.runs);
        let (rule, chance) = match task.metric {
            Metric::Any => ("At least one", any),
            Metric::All => ("Every run", all),
        };
        let title = format!("{label}    /    {rule}    {}", percent(chance));
        return finding(c, MINT, &title, task.explanation);
    }
    let (color, title, body) = if choice.metric.is_some_and(|m| m != task.metric) {
        if task.metric == Metric::Any {
            (
                GOLD,
                "Can you discard the failed drafts?",
                "The developer can test several drafts and pick a working solution. Which measure allows some attempts to fail?",
            )
        } else {
            (
                GOLD,
                "Each action affects a customer",
                "Getting one run right cannot undo a mistake on someone else's account. Which measure requires consistency across the whole batch?",
            )
        }
    } else if choice.verdict.is_some_and(|v| v != task.verdict) {
        (
            GOLD,
            "Inspect the result and the order of events",
            "Compare the actual outcome with the rule. If the action needs someone's permission, check whether that person agreed before it happened.",
        )
    } else if choice.metric.is_some() {
        (
            SKY,
            "Right measure. Does the example pass?",
            "Read the log below the rule. Check the result and any required human approval. The log shows a single example, independent of the chart settings.",
        )
    } else if choice.verdict.is_some() {
        (
            SKY,
            "Right verdict. How should the whole batch be scored?",
            "Can someone test the drafts and choose one, or must each run be correct? Choose the matching scoring rule above the log.",
        )
    } else if trial.copies {
        (
            LILAC,
            "One result, copied across the whole batch",
            "These runs always agree. There is no second chance to fix a mistake. Try Independent to see what happens when each run starts fresh.",
        )
    } else {
        (
            SKY,
            "What counts as success?",
            "Change the number of runs under the chart. With more independent attempts, finding a good draft gets easier. Getting every run right gets harder.",
        )
    };
    finding(c, color, title, body);
}

impl App {
    pub(super) fn reliability_lab(&mut self, c: &mut Canvas) {
        let trial = self.lesson.trial;
        let choice = trial.answers[trial.task];
        let task = &TASKS[trial.task];
        c.text(LEFT, 266, 0, "SUCCESS PER RUN", MUTED);
        c.text(610, 266, 0, "HOW RUNS RELATE", MUTED);
        c.text(REVIEW, 266, 0, "REVIEW THREE JOBS", MUTED);
        self.choices(
            c,
            Rect(LEFT, 289, 176, 36),
            &RATES
                .map(|p| format!("{p}%"))
                .each_ref()
                .map(String::as_str),
            trial.rate,
            |i| E::Trial(Control::Rate(i)),
        );
        self.choices(
            c,
            Rect(610, 289, 214, 36),
            &["Independent", "Copies"],
            usize::from(trial.copies),
            |i| E::Trial(Control::Copies(i == 1)),
        );
        self.cases(
            c,
            Rect(REVIEW, 289, 333, 36),
            &TASKS.each_ref().map(|case| case.name),
            trial.task,
            |i| E::Trial(Control::Task(i)),
        );
        self.button(
            c,
            Rect(1184, 289, 82, 36),
            "Reset",
            Explore(E::Trial(Control::Reset)),
            BOX,
        );
        chart(c, trial);
        for k in 1..=MAX_RUNS {
            let x = center(k);
            let color = if trial.runs == k { SKY } else { PANEL };
            let action = Explore(E::Trial(Control::Runs(k)));
            let hover = self.hit(Rect(x - 34, TOP - 8, 68, BASE - TOP + 18), action);
            self.button(
                c,
                Rect(x - 28, 555, 56, 35),
                &k.to_string(),
                action,
                if hover { SKY } else { color },
            );
        }
        c.text(REVIEW, 344, 3, task.goal, NAVY);
        for (i, (label, metric)) in [("At least one", Metric::Any), ("Every run", Metric::All)]
            .into_iter()
            .enumerate()
        {
            let selected = choice.metric == Some(metric);
            let fill = if selected { [SKY, LILAC][i] } else { BOX };
            self.button(
                c,
                Rect(REVIEW + 216 * i as i32, 375, 210, 36),
                label,
                Explore(E::Trial(Control::Score(metric))),
                fill,
            );
        }
        c.round(Rect(REVIEW, 427, REVIEW_WIDTH, 121), 13, INSET);
        c.text(857, 438, 0, "RULE", MUTED);
        c.text(919, 435, 2, task.rule, NAVY);
        c.rect(857, 465, REVIEW_WIDTH - 34, 1, BORDER);
        c.rect(913, 484, 2, 32, BORDER);
        for (i, (time, entry)) in task.log.into_iter().enumerate() {
            let y = 475 + 31 * i as i32;
            c.text(856, y + 1, 1, time, MUTED);
            c.oval(914, y + 11, 4, 4, MUTED);
            c.text(930, y, 2, entry, NAVY);
        }
        for (i, (label, verdict)) in [
            ("Pass", Verdict::Pass),
            ("Wrong result", Verdict::WrongResult),
            ("Unauthorized", Verdict::NoApproval),
        ]
        .into_iter()
        .enumerate()
        {
            self.button(
                c,
                Rect(REVIEW + i as i32 * 144, 563, 138, 36),
                label,
                Explore(E::Trial(Control::Judge(verdict))),
                answer_color(choice.verdict, verdict, task.verdict),
            );
        }
        feedback(c, trial, self.lesson.progress(Topic::Reliability).0);
    }
}
