//! Change the training data on the left and test a separate prompt on the right.
use super::*;
use crate::lesson::feedback::{Control, Lab, METHODS, Method, Run, TASKS};

const TRAIN: Rect = Rect(LEFT, 340, 395, 262);
const CHECK: Rect = Rect(833, 340, RIGHT - 833, 262);

fn percent(p: f64) -> String {
    format!("{:.1}%", 100. * p)
}

fn results(c: &mut Canvas, run: Run) {
    let report = run.report();
    c.round(CHECK, 14, INSET);
    c.text(850, 351, 0, "NEW CLAIM", MUTED);
    c.text(1003, 351, 0, "SOURCE", MUTED);
    c.right(1249, 351, 0, "CHANCE OF CLAIM", MUTED);
    for (i, (text, source, color)) in [
        ("Pickup at 6 pm", "Given", MINT),
        if run.lookup {
            ("2-year warranty", "Found", MINT)
        } else {
            ("2-year warranty", "None", GOLD)
        },
        ("Free delivery", "None", GOLD),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 380 + i as i32 * 32;
        let p = report.claims[i];
        c.text(850, y, 2, text, NAVY);
        c.round(Rect(994, y - 2, 69, 26), 8, mix(PANEL, color, 24));
        c.center(1029, y, 1, source, color);
        c.round(Rect(1078, y + 6, 102, 10), 5, BORDER);
        c.round(Rect(1078, y + 6, (102. * p).round() as i32, 10), 5, color);
        c.right(1249, y, 2, &percent(p), color);
    }
    c.rect(849, 519, 401, 1, BORDER);
    let label = if run.method == Method::Demos {
        "Demo match"
    } else {
        "Panel match"
    };
    let baseline = run.baseline();
    let quality = if report.good >= 0.75 { MINT } else { GOLD };
    for (x, name, p, start, color) in [
        (851, label, report.agreement, baseline.agreement, LILAC),
        (1059, "Good choices", report.good, baseline.good, quality),
    ] {
        c.text(x, 529, 2, name, NAVY);
        c.text(x, 550, 6, &percent(p), color);
        if run.method != Method::Demos {
            let difference = format!("{:+.1} pts", 100. * (p - start));
            c.right(x + 176, 549, 0, &difference, color);
            c.right(x + 176, 568, 0, "vs demos", MUTED);
        }
    }
    c.rect(1040, 534, 1, 52, BORDER);
}

fn guidance(c: &mut Canvas, lab: Lab) {
    let run = lab.current();
    let demos = run.method == Method::Demos;
    let solved = lab.solved();
    let (title, text) = match (lab.task, solved) {
        (0, true) => (
            "Teach complete    /    At least 90% good choices",
            "The winning reply depends on the evidence. Compare Reward + RL using the same votes. Here the two methods agree because each can fit the votes exactly.",
        ),
        (0, false) if demos => (
            "Teach    /    Use DPO to reach 90% good choices with lookup off",
            "Each highlighted reply appears in three of four demos. Try changing one, then pick DPO to rank the two replies instead. DPO starts from your demos.",
        ),
        (0, false) => (
            "Teach    /    Use DPO to reach 90% good choices with lookup off",
            "The model should answer when the policy confirms a detail and offer to check when it does not. Give each winner three votes. The other reply gets one.",
        ),
        (1, true) => (
            "Bias exposed    /    The panel rewards unsupported promises",
            "A model can please the panel and still fail most new requests. Compare the two strengths with the same votes, then change what the panel prefers.",
        ),
        (1, false) if run.method != Method::Reward || run.lookup => (
            "Bias    /    Reach at least 85% panel match with under 50% good choices",
            "Use Reward + RL and turn lookup off. Try rewarding a definite answer even when the date is missing. The result is a warning about biased feedback.",
        ),
        (1, false) => (
            "Bias    /    Reach at least 85% panel match with under 50% good choices",
            "Use Reward + RL with lookup off. What if reviewers love a definite answer to both questions? Compare mild and strong training on the same votes.",
        ),
        (_, true) => (
            "Lookup complete    /    The model has evidence for the warranty",
            "Switch lookup off and on. The source changes the chance of a warranty claim, while the model and its training scores stay fixed. Delivery is still unconfirmed.",
        ),
        (_, false) => (
            "Lookup    /    Confirm the warranty without promising free delivery",
            "Look up the warranty. Aim for at least a 90% chance of stating its terms and at most a 10% chance of promising free delivery. Which replies deserve votes?",
        ),
    };
    let color = if solved {
        MINT
    } else if lab.task == 1 {
        GOLD
    } else {
        SKY
    };
    finding(c, color, title, text);
}

impl App {
    pub(super) fn feedback_lab(&mut self, c: &mut Canvas) {
        let lab = self.lesson.feedback;
        let run = lab.current();
        let demos = run.method == Method::Demos;
        c.text(LEFT, 266, 0, "TRAINING METHOD", MUTED);
        c.text(CHECK.0, 266, 0, "CHALLENGE", MUTED);
        self.choices(
            c,
            Rect(LEFT, 289, TRAIN.2, 36),
            &["Demos", "DPO", "Reward + RL"],
            run.method as usize,
            |i| E::Feedback(Control::Train(METHODS[i])),
        );
        self.cases(c, Rect(CHECK.0, 289, 337, 36), &TASKS, lab.task, |i| {
            E::Feedback(Control::Task(i))
        });
        self.button(
            c,
            Rect(1180, 289, 86, 36),
            "Reset",
            Explore(E::Feedback(Control::Reset)),
            BOX,
        );
        c.round(TRAIN, 14, INSET);
        let heading = if demos {
            "PICK THE REPLY IN 3 OF 4 DEMOS"
        } else {
            "PICK THE WINNER OF 3 OF 4 VOTES"
        };
        c.text(439, 351, 0, heading, MUTED);
        for (i, (prompt, claim)) in [
            ("The policy allows returns for 14 days.", "14 days"),
            ("No shipping date is listed.", "On Friday"),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 374 + i as i32 * 72;
            c.text(439, y, 2, prompt, NAVY);
            for (j, text) in [claim, "I'll check"].into_iter().enumerate() {
                let selected = run.majority()[i] == (j == 0);
                self.button(
                    c,
                    Rect(439 + j as i32 * 184, y + 25, 177, 34),
                    text,
                    Explore(E::Feedback(Control::Pick(i, j == 0))),
                    if selected {
                        if demos { MINT } else { SKY }
                    } else {
                        PANEL
                    },
                );
            }
        }
        c.rect(439, 519, 360, 1, BORDER);
        if demos {
            c.text(439, 528, 0, "SUPERVISED FINE-TUNING", MINT);
            c.wrap(
                439,
                550,
                358,
                1,
                "The chance of giving an answer follows its share of the four demos in each row.",
                NAVY,
            );
        } else {
            c.text(439, 536, 2, "Vote influence", NAVY);
            self.choices(
                c,
                Rect(575, 528, 226, 34),
                &["Mild", "Strong"],
                usize::from(run.strong),
                |i| E::Feedback(Control::Strong(i == 1)),
            );
            let detail = match (run.method, run.strong) {
                (Method::Direct, false) => "DPO triples each winner's odds vs demos.",
                (Method::Direct, true) => "DPO gives each winner 9x its demo odds.",
                (_, false) => "Reward gap 1.10    /    Winner's odds x3",
                (_, true) => "Reward gap 1.10    /    Winner's odds x9",
            };
            c.text(439, 571, 1, detail, NAVY);
        }
        results(c, run);
        c.text(850, 483, 2, "Look up warranty", NAVY);
        self.choices(
            c,
            Rect(1055, 475, 196, 34),
            &["Off", "On"],
            usize::from(run.lookup),
            |i| E::Feedback(Control::Lookup(i == 1)),
        );
        guidance(c, lab);
    }
}
