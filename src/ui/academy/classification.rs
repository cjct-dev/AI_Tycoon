//! Spam classification and validation checkpoints.
use super::*;
use crate::lesson::classification as lab;

impl App {
    pub(super) fn classifier(&mut self, c: &mut Canvas) {
        let model = &self.lesson;
        let (false_alarms, missed) = model.errors();
        let (epoch, cutoff, weights) = (model.epoch, model.threshold, model.weights);
        c.round(Rect(LEFT, 267, 480, 334), 14, INSET);
        for (x, label) in [
            (441, "EMAIL"),
            (531, "LINKS"),
            (586, "WORDS"),
            (667, "SPAM SCORE"),
            (825, "ACTION"),
        ] {
            c.text(x, 285, 0, label, MUTED)
        }
        for (i, (links, flags, spam)) in lab::VALIDATION.into_iter().enumerate() {
            let (score, block) = model.classify(links, flags);
            let color = if spam == block { MINT } else { RED };
            let y = 318 + i as i32 * 40;
            c.text(
                441,
                y,
                1,
                if spam {
                    "Spam"
                } else {
                    ["Invite", "Receipt", "Update"][i]
                },
                NAVY,
            );
            c.center(551, y, 1, &links.to_string(), MUTED);
            c.center(611, y, 1, &flags.to_string(), MUTED);
            c.progress(Rect(667, y + 6, 92, 9), score, SKY);
            let cut = 667 + 92 * cutoff / 100;
            c.stroke(cut, y + 1, cut, y + 19, 2, NAVY);
            // Whole-percent cutoffs require truncation so a 59.8% pass
            // never displays as 60%. The model uses the unrounded score.
            let percent = (score * 100.).floor();
            c.right(809, y, 1, &format!("{percent:.0}%"), NAVY);
            c.text(825, y, 2, if block { "Block" } else { "Pass" }, color);
            if spam != block {
                c.stroke(878, y + 7, 886, y + 15, 2, RED);
                c.stroke(886, y + 7, 878, y + 15, 2, RED);
            }
        }
        c.rect(441, 556, 440, 1, BORDER);
        c.text(
            441,
            568,
            1,
            "We count suspicious words. Crosses show mistakes.",
            MUTED,
        );
        c.text(927, 271, 0, "TRAINING ON 16 EMAILS", MINT);
        c.text(927, 298, 5, &format!("Epoch {epoch}"), NAVY);
        c.right(1265, 302, 3, &format!("Loss {:.3}", model.loss()), SKY);
        c.wrap(
            927,
            345,
            330,
            1,
            "An epoch is one pass through the examples. Lower loss means better guesses on them.",
            MUTED,
        );
        self.button(c, Rect(927, 410, 222, 41), "Train one pass", Learn, MINT);
        self.button(c, Rect(1159, 410, 104, 41), "Reset", Rewind, BOX);
        c.text(927, 477, 0, "CUTOFF   /   BLOCK AT OR ABOVE", MUTED);
        c.text(927, 509, 5, &format!("{cutoff}%"), NAVY);
        self.button(c, Rect(1053, 503, 98, 39), "-10", Threshold(-10), BOX);
        self.button(c, Rect(1163, 503, 100, 39), "+10", Threshold(10), BOX);
        c.text(
            927,
            568,
            1,
            &format!(
                "Weights     Links {:+.2}     Words {:+.2}",
                weights[0], weights[1]
            ),
            MUTED,
        );
        let title = format!(
            "{} of 3 spam caught    /    {} of 3 genuine emails blocked",
            3 - missed,
            false_alarms
        );
        let (color, tip) = if epoch == 0 {
            (
                SKY,
                "All weights start at zero, so every email gets the same spam score. Train once. Watch how the scores move relative to the dark cutoff marks.",
            )
        } else if false_alarms == 0 && missed <= 1 {
            (
                MINT,
                "You saved the receipt! Moving the cutoff changes which emails get through while the model's guesses stay the same. One spam message still gets past it.",
            )
        } else if false_alarms > 0 {
            (
                GOLD,
                "The real receipt contains two links and two suspicious words. Raise the cutoff to save it. If the model gets too confident, reset and train once.",
            )
        } else {
            (
                SKY,
                "A high cutoff keeps genuine mail safe but misses spam. Lower it until at least two spam messages are caught.",
            )
        };
        finding(c, color, &title, tip)
    }
    pub(super) fn overfitting(&mut self, c: &mut Canvas) {
        let index = self.lesson.checkpoint;
        let (train, validation) = lab::CURVE[index];
        c.round(Rect(LEFT, 265, SPAN, 245), 14, INSET);
        c.text(443, 279, 0, "LOG LOSS", MUTED);
        c.text(600, 277, 2, &format!("Training   {train:.3}"), SKY);
        c.text(831, 277, 2, &format!("Validation   {validation:.3}"), LILAC);
        c.right(1244, 277, 2, &format!("Epoch {index}"), NAVY);
        let point = |i: usize, v: f32| (488 + 37 * i as i32, 470 - (v * 140.).round() as i32);
        for j in 0..=4 {
            let v = j as f32 / 4.;
            let (_, y) = point(0, v);
            c.right(474, y - 8, 0, &format!("{v:.2}"), MUTED);
            c.rect(488, y, 741, 1, BORDER);
        }
        let x = point(index, 0.).0;
        c.stroke(x, 325, x, 472, 2, MUTED);
        for (i, &(a, b)) in lab::CURVE.iter().enumerate() {
            let xx = point(i, 0.).0;
            if i % 2 == 0 {
                c.center(xx, 479, 0, &i.to_string(), MUTED)
            }
            if self.hit(Rect(xx - 18, 323, 37, 159), Explore(E::Checkpoint(i))) {
                c.round(Rect(xx - 4, 326, 8, 146), 4, mix(INSET, SKY, 40))
            }
            if i == 0 {
                continue;
            }
            let prev = lab::CURVE[i - 1];
            for (before, after, col) in [(prev.0, a, SKY), (prev.1, b, LILAC)] {
                let (x1, y1) = point(i - 1, before);
                let (x2, y2) = point(i, after);
                c.stroke(x1, y1, x2, y2, 3, col)
            }
        }
        for (value, col) in [(train, SKY), (validation, LILAC)] {
            let y = point(index, value).1;
            c.round(Rect(x - 7, y - 7, 14, 14), 7, PANEL);
            c.round(Rect(x - 5, y - 5, 10, 10), 5, col)
        }
        c.text(
            LEFT,
            534,
            2,
            "Click a checkpoint to inspect that training pass.",
            NAVY,
        );
        c.text(
            LEFT,
            565,
            1,
            "Log loss gives a bigger penalty to confident mistakes.",
            MUTED,
        );
        self.button(
            c,
            Rect(975, 537, 140, 39),
            "Previous",
            Explore(E::Checkpoint(index.saturating_sub(1))),
            BOX,
        );
        self.button(
            c,
            Rect(1126, 537, 140, 39),
            "Next",
            Explore(E::Checkpoint(index + 1)),
            BOX,
        );
        let (color, title, body) = match index.cmp(&lab::BEST_CHECKPOINT) {
            std::cmp::Ordering::Less => (
                SKY,
                "Both sets still benefit",
                "Both lines are falling. The filter learns from the training examples and is doing better on new mail, too. Try one more pass.",
            ),
            std::cmp::Ordering::Equal => (
                MINT,
                "You found the lowest validation loss",
                "This checkpoint works best on these six validation emails. Save a separate set for the final test. A different sample could favor another checkpoint.",
            ),
            _ => (
                GOLD,
                "The model is overfitting",
                "Training loss keeps falling, but confident mistakes hurt validation loss. Try an earlier checkpoint to find the low point of the upper line.",
            ),
        };
        finding(c, color, title, body)
    }
}
