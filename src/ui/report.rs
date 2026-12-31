//! A checkpoint is a real game state. Previews reuse the live rules for the
//! effect on scores, cash, capacity and the rest of the service portfolio.
use super::*;
use frontier_lab::{reputation::Reason, training::Forecast};

mod checkpoints;
mod release;

const SELECTED: Color = 0xe6f0ff;
const START: i32 = 630;
const END: i32 = 1264;

fn finish(day: i32, due: i32) -> (String, Color) {
    if day <= due {
        (format!("Day {day}"), NAVY)
    } else {
        (format!("Day {day}   /   {}d late", day - due), GOLD)
    }
}

// This is separate from the one-time buyer's due date. A newly hosted
// API needs enough billing days left to satisfy the current contract.
fn launch_by(g: &Game, r: &Run) -> Option<i32> {
    (g.pursuing_contract()
        && !g.contract_ready()
        && (g.challenge().0 == r.plan.kind || g.contract_project() == r.plan.kind))
        .then(|| g.deadline - (g.challenge().2 - g.reliable_days))
}

fn amount_ink(amount: i32) -> Color {
    if amount < 0 { RED } else { MINT }
}

// Costly actions have no hit area when the lab cannot pay. Free paths and
// the panel's financing shortcut stay available at the same checkpoint.
fn unavailable(c: &mut Canvas, rect: Rect, missing: i32, choice: Option<&str>) {
    let Rect(x, y, w, h) = rect;
    c.panel(rect, PAPER, BORDER);
    let label = format!("Short {}", money(missing));
    if let Some(name) = choice {
        c.center(x + w / 2, y + 3, 2, name, MUTED);
        c.center(x + w / 2, y + 24, 1, &label, RED);
    } else {
        c.center(x + w / 2, y + (h - SIZES[2]) / 2 - 2, 2, &label, RED);
    }
}

// The left panel keeps its headline and targets when the mouse moves into a
// choice. Only the chart area changes. Hovering never commits a decision.
fn preview(c: &mut Canvas, title: &str, lines: [(&str, String, Color); 4], foot: &str) {
    c.fit(194, 443, 286, 4, title, NAVY);
    c.right(571, 448, 0, "PREVIEW", SKY);
    for (j, (label, value, ink)) in lines.into_iter().enumerate() {
        let y = 484 + 34 * j as i32;
        c.fit(194, y, 367 - width(2, &value), 3, label, MUTED);
        c.right(571, y, 2, &value, ink);
    }
    c.rect(194, 625, 377, 1, BORDER);
    c.paragraph(Rect(194, 638, 378, 56), 1, foot, MUTED);
}

fn license_preview(c: &mut Canvas, title: &str, q: &Forecast, trial: bool) {
    preview(
        c,
        title,
        [
            (
                if trial && !q.can_pass {
                    "Private report"
                } else {
                    "License and grants"
                },
                money(q.offer),
                NAVY,
            ),
            ("Check", money(-q.checks), NAVY),
            ("Lab bills", money(-q.bills), NAVY),
            ("Net from now", delta(q.net()), amount_ink(q.net())),
        ],
        &format!(
            "Cash needed {}. Net excludes earlier spending, existing API income and unexpected events.",
            money(q.reserve.min(i64::from(i32::MAX)) as i32)
        ),
    );
}

fn loss_chart(c: &mut Canvas, r: &Run) {
    let x = 194;
    c.text(x, 446, 4, "Learning curve", NAVY);
    c.right(571, 448, 1, "Simulated loss", MUTED);
    c.round(Rect(x, 487, 379, 128), 12, PAPER);
    for j in 0..4 {
        c.rect(x + 16, 499 + j * 34, 347, 1, BOX)
    }
    if r.loss.len() == 1 {
        c.center(384, 539, 2, "Appears when fitting begins", MUTED)
    } else {
        for (i, w) in r.loss.windows(2).enumerate() {
            let px = |id: usize| x + 16 + (346 * id / (r.loss.len() - 1)) as i32;
            let py = |v: f32| 601 - (100. * v).round() as i32;
            for (a, b, col) in [(w[0].1, w[1].1, LILAC), (w[0].0, w[1].0, SKY)] {
                c.stroke(px(i), py(a), px(i + 1), py(b), 3, col);
                if i + 2 == r.loss.len() {
                    c.oval(px(i + 1), py(b), 4, 4, col)
                }
            }
        }
    }
    let (train, valid) = r.loss.last().copied().unwrap_or_default();
    for (x, label, v, col) in [
        (199, "Training", train, SKY),
        (378, "Validation", valid, LILAC),
    ] {
        c.oval(x + 5, 641, 5, 5, col);
        c.text(x + 18, 630, 2, &format!("{label}   {v:.2}"), col);
    }
    c.fit(
        194,
        672,
        382,
        1,
        if r.plan.overfit_gap() > 0 && r.loss.len() > 21 {
            "Validation rose as training loss fell."
        } else {
            "Lower loss means smaller prediction errors."
        },
        MUTED,
    );
}

fn run_card(c: &mut Canvas, g: &Game, r: &Run) {
    let b = r.brief();
    c.round(Rect(170, 157, 427, 554), 17, INSET);
    job(c, r.plan.kind, 184, 173, 66);
    c.fit(262, 175, 311, 5, b.title, NAVY);
    let name = if r.student {
        format!("{}   /   Student", r.plan.design().name)
    } else {
        r.plan.design().name.to_owned()
    };
    c.fit(262, 208, 311, 2, &name, SKY);
    c.text(
        194,
        265,
        2,
        if r.phase() == 6 {
            "Test score"
        } else {
            "Current score"
        },
        NAVY,
    );
    c.right(
        571,
        265,
        4,
        &format!("{} / {}", r.score(), b.target),
        if r.score() >= b.target { MINT } else { GOLD },
    );
    if b.safety > 0 {
        c.text(194, 300, 2, "Assurance", NAVY);
        c.right(
            571,
            300,
            4,
            &format!("{} / {}", r.assurance, b.safety),
            if r.assurance >= b.safety { MINT } else { GOLD },
        );
    } else {
        c.text(194, 300, 2, "Serving load", NAVY);
        c.right(
            571,
            300,
            2,
            &format!("{} CU", g.deployment_load(r.plan, r.student)),
            SKY,
        );
    }
    c.text(194, 336, 2, "Setup and checks", MUTED);
    c.right(571, 336, 2, &money(r.spent), NAVY);
    c.text(194, 372, 2, &format!("Day {}", g.day), MUTED);
    c.right(
        571,
        372,
        2,
        &format!("Due day {}", r.due),
        if g.day <= r.due { NAVY } else { RED },
    );
    c.rect(194, 418, 377, 1, BORDER);
}

fn run_history(c: &mut Canvas, r: &Run) {
    if r.rounds() > 1 && !r.revisions.is_empty() {
        c.text(194, 446, 4, "Revision log", NAVY);
        c.text(194, 488, 0, "ROUND", MUTED);
        c.center(399, 488, 0, "SCORE", MUTED);
        c.right(571, 488, 0, "ASSURANCE", MUTED);
        for (j, &(q, s)) in r.revisions.iter().enumerate() {
            let y = 522 + 35 * j as i32;
            c.text(194, y, 2, &format!("Review {}", j + 1), NAVY);
            c.center(399, y, 2, &q.to_string(), SKY);
            c.right(571, y, 2, &s.to_string(), MINT);
        }
        c.paragraph(
            Rect(194, 640, 378, 54),
            1,
            "Assurance tracks evidence in this simulation. It cannot prove a real system safe.",
            MUTED,
        );
    } else {
        loss_chart(c, r)
    }
}

impl App {
    pub(super) fn report(&mut self, c: &mut Canvas) {
        let Some(r) = self.g.run.clone() else { return };
        run_card(c, &self.g, &r);
        let previewing = if r.phase() == 6 {
            self.release_options(c, &r)
        } else if r.post_review {
            self.distillation(c, &r)
        } else if r.decision {
            self.review_options(c, &r)
        } else {
            self.active_run(c, &r);
            false
        };
        if !previewing {
            run_history(c, &r);
        }
    }
    fn active_run(&mut self, c: &mut Canvas, r: &Run) {
        let time = self.g.timing(r);
        c.fit(633, 165, 430, 6, r.phase_name(), NAVY);
        let phase = format!("Phase {} of {}", r.stage + 1, r.brief().phases.len());
        c.right(
            1261,
            173,
            2,
            if self.speed == 0 {
                "Clock paused"
            } else {
                &phase
            },
            if self.speed == 0 { GOLD } else { MUTED },
        );
        c.progress(Rect(632, 218, 630, 12), r.done / r.work(), SKY);
        c.paragraph(Rect(633, 253, 628, 68), 3, r.phase_note(), MUTED);

        c.text(633, 342, 0, "TRAINING PLAN", SKY);
        let (date, ink) = finish(time.finish, r.due);
        c.right(
            1255,
            337,
            2,
            &format!("Estimated finish    /    {date}"),
            ink,
        );
        let next = r.phase() < 5;
        let audit = r.audit_required();
        for (j, &p) in r.brief().phases.iter().enumerate() {
            let y = 376 + j as i32 * 36;
            let col = if j < r.stage {
                MINT
            } else if j == r.stage {
                c.round(Rect(628, y - 5, 639, 32), 9, SELECTED);
                SKY
            } else {
                MUTED
            };
            if j + 1 < r.brief().phases.len() {
                c.rect(646, y + 16, 2, 26, BORDER);
            }
            c.oval(647, y + 11, 6, 6, if j <= r.stage { col } else { BORDER });
            c.fit(666, y, 282, 2, r.name_for(p), col);
            let status = if j == r.stage {
                if time.phase_days == 1 {
                    "About 1 day left".into()
                } else {
                    format!("About {} days left", time.phase_days)
                }
            } else if p == 5 && next {
                let n = r.rounds() - r.round;
                if n == 1 {
                    "Choose a review".into()
                } else {
                    format!("{n} reviews left")
                }
            } else if p == 6 && audit {
                format!("Requires audit   /   {}", money(r.audit_cost()))
            } else {
                String::new()
            };
            c.right(1253, y, 2, &status, col);
        }
        let fees = r.checks_left();
        let note = if fees > 0 {
            let label = match (next, audit) {
                (true, true) => "All paid reviews and audit",
                (true, false) => "Optional paid review",
                _ => "Required audit",
            };
            format!("{label}    /    {} at today's rates", money(fees))
        } else if r.audit {
            "The audit fee has been paid. Release follows testing.".into()
        } else {
            "Review complete. Release follows the final test.".into()
        };
        c.fit(
            633,
            606,
            628,
            2,
            &note,
            if fees > self.g.cash { GOLD } else { MUTED },
        );
        self.button(c, Rect(633, 651, 300, 47), "Open Academy", Show(Guide), BOX);
        self.button(
            c,
            Rect(949, 651, 310, 47),
            if self.speed > 0 {
                "Continue training"
            } else {
                "Back to the lab"
            },
            Show(Home),
            MINT,
        )
    }
}

#[cfg(test)]
mod tests;
