//! Vision filters and speech transcription.
use super::*;
use crate::lesson::perception as lab;

impl App {
    pub(super) fn vision_lab(&mut self, c: &mut Canvas) {
        let edge = self.lesson.edge;
        let score = edge.contrast();
        c.text(LEFT, 270, 0, "CAMERA", MUTED);
        c.text(737, 270, 0, "EDGE TO LOOK FOR", MUTED);
        self.cases(
            c,
            Rect(LEFT, 295, 290, 38),
            &["Photo A", "Photo B"],
            edge.photo,
            E::Photo,
        );
        self.choices(
            c,
            Rect(737, 295, 529, 38),
            &["Vertical edge", "Horizontal edge"],
            edge.filter,
            E::Filter,
        );
        for pane in [
            Rect(LEFT, 350, 265, 252),
            Rect(702, 350, 244, 252),
            Rect(961, 350, 305, 252),
        ] {
            c.round(pane, 14, INSET)
        }
        c.text(444, 360, 0, "BRIGHTNESS   /   0 TO 100", MUTED);
        for y in 0..5 {
            for x in 0..5 {
                let value = edge.brightness(x, y);
                let left = 446 + 44 * x as i32;
                let top = 387 + 41 * y as i32;
                let available = (1..=3).contains(&x) && (1..=3).contains(&y);
                let hover =
                    available && self.hit(Rect(left - 1, top - 1, 44, 41), Explore(E::Focus(x, y)));
                let at_focus = x == edge.x && y == edge.y;
                if hover || at_focus {
                    c.round(
                        Rect(left - 2, top - 2, 44, 41),
                        8,
                        if hover { SKY } else { MINT },
                    );
                }
                c.round(
                    Rect(left, top, 40, 37),
                    6,
                    mix(NAVY, PANEL, value * 255 / 100),
                );
                c.center(
                    left + 20,
                    top + 8,
                    2,
                    &value.to_string(),
                    if value < 48 { PANEL } else { NAVY },
                );
            }
        }
        let x = 399 + 44 * edge.x as i32;
        let y = 343 + 41 * edge.y as i32;
        for yy in [y, y + 125] {
            c.stroke(x, yy, x + 134, yy, 3, MINT)
        }
        for xx in [x, x + 134] {
            c.stroke(xx, y, xx, y + 125, 3, MINT)
        }
        c.center(824, 360, 0, "FILTER WEIGHTS", MUTED);
        for row in 0..3 {
            for col in 0..3 {
                let weight = edge.weight(col, row);
                let color = match weight.cmp(&0) {
                    std::cmp::Ordering::Less => LILAC,
                    std::cmp::Ordering::Greater => SKY,
                    std::cmp::Ordering::Equal => MUTED,
                };
                let (x, y) = (736 + 60 * col as i32, 399 + 54 * row as i32);
                c.round(Rect(x, y, 54, 48), 8, mix(PANEL, color, 25));
                c.center(x + 27, y + 11, 4, &weight.to_string(), color);
            }
        }
        c.center(824, 566, 1, "Compare opposite sides", MUTED);
        c.text(983, 360, 0, "CONTRAST", MUTED);
        c.text(983, 400, 6, &format!("{score:.2} / 100"), NAVY);
        c.progress(Rect(984, 453, 255, 15), score / 100., SKY);
        let target = 984 + 255 * lab::Edge::TARGET as i32 / 100;
        c.stroke(target, 446, target, 475, 3, NAVY);
        c.right(1240, 481, 1, "Target 80", MUTED);
        c.wrap(
            983,
            526,
            260,
            1,
            "Stronger changes from dark to light produce a higher score.",
            MUTED,
        );
        let (color, title, body) = if score >= lab::Edge::TARGET
            && self.lesson.completed(Topic::Vision)
        {
            (
                MINT,
                "Both edges found!",
                "Turning the camera changes the direction of the edge. A vision model can learn many filters for different directions and patterns.",
            )
        } else if score >= lab::Edge::TARGET {
            (
                MINT,
                "That is a strong edge",
                "Try the other camera. The package is turned, so a different filter may work better.",
            )
        } else if edge.photo != edge.filter {
            (
                GOLD,
                "Try the other filter",
                "The vertical edge filter compares left and right. The horizontal edge filter compares top and bottom. Where is the strongest change?",
            )
        } else {
            (
                SKY,
                "Move the green square",
                "Find two sides with very different brightness. The middle pair counts twice as much. Click a neighboring square to compare its score.",
            )
        };
        finding(c, color, title, body);
    }

    pub(super) fn speech_lab(&mut self, c: &mut Canvas) {
        let i = self.lesson.clip;
        let case = &lab::CAPTIONS[i];
        let selected = self.lesson.captions[i];
        self.cases(
            c,
            Rect(LEFT, 270, SPAN, 40),
            &["Platform", "Lights", "Timetable"],
            i,
            E::Clip,
        );
        let length = case.reference.split_whitespace().count();
        c.text(
            LEFT,
            329,
            0,
            &format!("HUMAN TRANSCRIPT    /    {length} WORDS"),
            MUTED,
        );
        c.text(LEFT, 354, 4, case.reference, NAVY);
        for (j, candidate) in case.candidates.iter().enumerate() {
            let y = 396 + j as i32 * 106;
            c.round(Rect(LEFT, y, SPAN, 95), 14, INSET);
            let edits = &lab::EDITS[i][j];
            let n = edits.count();
            let rate = 100. * n as f32 / length as f32;
            c.text(444, y + 17, 2, candidate, NAVY);
            // Wait for a first pick before revealing the actual edit script.
            // Underline substitutions and insertions. Mark the gap for an omission.
            let breakdown = if selected.is_some() {
                let words = candidate.split_whitespace().collect::<Vec<_>>();
                let mut labels = Vec::new();
                for &(at, change) in &edits.details {
                    use lab::Change::*;
                    let x = 444
                        + words[..at]
                            .iter()
                            .map(|word| width(2, word) + width(2, " "))
                            .sum::<i32>();
                    let (description, ink) = match change {
                        Replace(a, b) => (format!("'{a}' became '{b}'"), RED),
                        Insert(b) => (format!("Added '{b}'"), GOLD),
                        Omit(a) => (format!("Dropped '{a}'"), RED),
                    };
                    if matches!(change, Omit(_)) {
                        c.oval(x - 2, y + 41, 4, 4, ink);
                    } else {
                        c.round(Rect(x, y + 40, width(2, words[at]), 3), 1, ink);
                    }
                    labels.push(description);
                }
                labels.join("    /    ")
            } else {
                format!(
                    "{} wrong     {} extra     {} missing",
                    edits.wrong, edits.extra, edits.missing
                )
            };
            c.fit(444, y + 54, 460, 1, &breakdown, MUTED);
            c.right(1056, y + 16, 4, &format!("{rate:.1}% error"), SKY);
            c.right(1056, y + 54, 1, &format!("{n} / {length} words"), MUTED);
            self.button(
                c,
                Rect(1080, y + 25, 165, 42),
                if j == 0 { "Pick A" } else { "Pick B" },
                Explore(E::Caption(j)),
                answer_color(selected, j, case.answer),
            );
        }
        match selected {
            Some(j) if j == case.answer => {
                self.solved_case(c, "Meaning preserved", "clips checked", case.explanation);
            }
            Some(_) => finding(c, GOLD, "Double-check the details", case.explanation),
            None => finding(
                c,
                SKY,
                "Which message would you trust?",
                "The word error rate counts wrong, extra and missing words equally. Read both choices carefully. A single word can change what someone will do.",
            ),
        }
    }
}
