//! Hands-on examples for specialist briefs and serving or release decisions.
use super::*;
use crate::lesson::studio as lab;
use std::sync::OnceLock;

impl App {
    pub(super) fn scan_lab(&mut self, c: &mut Canvas) {
        let scan = self.lesson.scan;
        c.text(LEFT, 270, 0, "LABEL", MUTED);
        c.text(
            855,
            270,
            0,
            "KEEP MARKS BELOW THIS BRIGHTNESS    /    0 - 255",
            MUTED,
        );
        self.cases(
            c,
            Rect(LEFT, 295, 412, 38),
            &["Faint ink", "Ghost marks"],
            scan.sample,
            E::Label,
        );
        self.choices(
            c,
            Rect(855, 295, 411, 38),
            &["65", "130", "195"],
            scan.threshold,
            E::Threshold,
        );
        let original = lab::LABELS[scan.sample].map(|i| i.to_string()).join("");
        let read = scan
            .recognize()
            .map(|d| d.map_or("?".into(), |i| i.to_string()))
            .join("");
        for (x, processed) in [(LEFT, false), (855, true)] {
            c.round(Rect(x, 352, 411, 248), 14, INSET);
            c.text(
                x + 20,
                369,
                0,
                if processed {
                    "BINARY IMAGE"
                } else {
                    "SCANNED PARCEL LABEL"
                },
                MUTED,
            );
            c.panel(Rect(x + 20, 401, 371, 132), PAPER, BORDER);
            for i in 0..3 {
                let left = x + 123 + i as i32 * 63;
                let top = 425;
                for (j, (a, b, u, v)) in [
                    (5, 0, 33, 0),
                    (38, 6, 38, 36),
                    (38, 48, 38, 78),
                    (5, 84, 33, 84),
                    (0, 48, 0, 78),
                    (0, 6, 0, 36),
                    (5, 42, 33, 42),
                ]
                .into_iter()
                .enumerate()
                {
                    let color = if processed {
                        if scan.ink(i, j) { NAVY } else { PAPER }
                    } else {
                        mix(NAVY, PAPER, i32::from(scan.brightness(i, j)))
                    };
                    c.stroke(left + a, top + b, left + u, top + v, 8, color);
                }
            }
            c.text(
                x + 20,
                552,
                2,
                if processed {
                    "OCR result"
                } else {
                    "Expected code"
                },
                MUTED,
            );
            c.right(
                x + 386,
                547,
                5,
                if processed { &read } else { &original },
                if !processed {
                    NAVY
                } else if scan.correct() {
                    MINT
                } else {
                    GOLD
                },
            );
        }
        let (color, title, tip) = if scan.correct() {
            (
                MINT,
                "The code matches the packing slip",
                "A threshold turns shades of gray into marks and spaces. A cutoff that restores a pale stroke on one scan can pick up stains on another.",
            )
        } else if scan.sample == 0 {
            (
                GOLD,
                "Some printed strokes have disappeared",
                "Increase the brightness cutoff to include fainter marks. Look at the left side of the middle digit. A wrong code can still look perfectly plausible.",
            )
        } else {
            (
                GOLD,
                "The reader mistook stains for ink",
                "Lower the cutoff to keep only dark marks. This reader compares the resulting shapes with ten digit templates. A question mark means no exact match.",
            )
        };
        finding(c, color, title, tip);
    }

    pub(super) fn voice_lab(&mut self, c: &mut Canvas) {
        let voice = self.lesson.voice;
        self.cases(
            c,
            Rect(LEFT, 269, SPAN, 38),
            &["Taxi call", "Shuttle stop"],
            voice.script,
            E::Script,
        );
        let script = [
            "Dr. Lee, your taxi is here.",
            "Pine Dr., change here for campus.",
        ][voice.script];
        c.text(LEFT, 324, 4, script, NAVY);
        c.right(1021, 329, 0, "SILENT PREVIEW", MUTED);
        self.button(
            c,
            Rect(1034, 318, 232, 37),
            if self.voice_ms.is_some() {
                "Stop timing"
            } else {
                "Play timing"
            },
            PreviewTiming,
            if self.voice_ms.is_some() { NAVY } else { SKY },
        );
        for (x, label) in [
            (422, "READ 'DR.' AS"),
            (707, "SPEAKING RATE"),
            (992, "PAUSE AT COMMA"),
        ] {
            c.text(x, 366, 0, label, MUTED)
        }
        self.choices(
            c,
            Rect(LEFT, 389, 270, 36),
            &["Doctor", "Drive"],
            voice.expansion,
            E::Expansion,
        );
        self.choices(
            c,
            Rect(707, 389, 270, 36),
            &["85%", "100%", "125%"],
            voice.rate,
            E::Rate,
        );
        self.choices(
            c,
            Rect(992, 389, 274, 36),
            &["0 ms", "200 ms", "500 ms"],
            voice.pause,
            E::Pause,
        );
        c.round(Rect(LEFT, 444, SPAN, 154), 14, INSET);
        let total = voice.duration();
        let playing = self.voice_ms.map(|ms| ms as i32);
        let (info, ink) = if let Some(ms) = playing {
            if ms >= lab::Voice::LIMIT {
                (format!("Over time by {} ms", ms - lab::Voice::LIMIT), RED)
            } else {
                (
                    format!(
                        "{} ms left in slot",
                        grouped((lab::Voice::LIMIT - ms) as u64)
                    ),
                    SKY,
                )
            }
        } else if total > lab::Voice::LIMIT {
            (
                format!("{} ms over the limit", total - lab::Voice::LIMIT),
                RED,
            )
        } else {
            ("Estimated word timings".to_string(), MUTED)
        };
        c.text(444, 458, 2, &info, ink);
        c.right(
            1241,
            456,
            4,
            &format!("{} ms    /    2,400 ms limit", grouped(total as u64)),
            if total <= lab::Voice::LIMIT {
                MINT
            } else {
                GOLD
            },
        );
        let at = |ms| 446 + ms * 794 / 3600;
        c.round(Rect(446, 496, 794, 42), 9, BORDER);
        let mut time = 0;
        for (i, (word, ms)) in voice.segments().into_iter().enumerate() {
            if ms == 0 {
                continue;
            }
            let x = at(time);
            let current = playing.is_some_and(|p| p >= time && p < time + ms);
            time += ms;
            let w = at(time) - x - 2;
            let color = if current {
                if playing.unwrap() >= lab::Voice::LIMIT {
                    RED
                } else {
                    NAVY
                }
            } else if word.is_empty() {
                GOLD
            } else if i % 2 == 0 {
                SKY
            } else {
                LILAC
            };
            c.round(Rect(x, 496, w, 42), 7, color);
            if word.is_empty() {
                for dx in [-4, 2] {
                    c.round(Rect(x + w / 2 + dx, 510, 3, 14), 1, PAPER);
                }
            } else {
                let f = if width(1, word) <= w - 4 { 1 } else { 0 };
                c.center(x + w / 2, 507, f, word, PAPER);
            }
        }
        let end = at(lab::Voice::LIMIT);
        if total > lab::Voice::LIMIT {
            c.round(Rect(end, 541, at(total) - end, 5), 2, RED);
        }
        c.stroke(end, 487, end, 494, 2, NAVY);
        c.stroke(end, 540, end, 552, 2, NAVY);
        if let Some(ms) = playing {
            let x = at(ms);
            let head = if ms >= lab::Voice::LIMIT { RED } else { MINT };
            c.stroke(x, 486, x, 547, 4, PAPER);
            c.stroke(x, 486, x, 547, 2, head);
            c.oval(x, 488, 5, 5, head);
        }
        c.center(end, 556, 0, "2,400 ms", MUTED);
        c.text(446, 556, 0, "0 ms", MUTED);
        c.right(1240, 556, 0, "3,600 ms", MUTED);
        let (color, title, tip) = if voice.expansion != voice.script {
            (
                GOLD,
                "That abbreviation needs context",
                "A person's title and a street name can both use 'Dr.' Read the whole announcement before choosing the spoken words.",
            )
        } else if voice.pause == 0 {
            (
                SKY,
                "Leave a moment between phrases",
                "The words are right. Give the listener at least 200 milliseconds at the comma so the two parts sound separate.",
            )
        } else if total > lab::Voice::LIMIT {
            (
                GOLD,
                "The announcement runs over the slot",
                "Speed up the delivery or shorten the pause. In this timing model the rate affects spoken words while the pause stays fixed.",
            )
        } else {
            (
                MINT,
                "Pronunciation and timing fit the brief",
                "A usable schedule still needs a listening test. Review natural pauses and stress with the speaker, and check that the intended use is approved.",
            )
        };
        finding(c, color, title, tip);
    }

    pub(super) fn retrieval_lab(&mut self, c: &mut Canvas) {
        let search = self.lesson.search;
        let question = &lab::QUESTIONS[search.query];
        let picked = search.citations[search.query];
        self.cases(
            c,
            Rect(LEFT, 268, SPAN, 39),
            &["Returns", "Shipping", "Pickup"],
            search.query,
            E::Query,
        );
        c.text(LEFT, 332, 4, question.text, NAVY);
        let choose = |item| answer_color(picked, item, question.answer);
        self.button(
            c,
            Rect(1060, 323, 206, 39),
            "No evidence",
            Explore(E::Cite(lab::NO_EVIDENCE)),
            choose(lab::NO_EVIDENCE),
        );
        for (row, (i, score)) in search.ranking().into_iter().enumerate() {
            let y = 378 + row as i32 * 76;
            c.round(Rect(LEFT, y, SPAN, 68), 14, INSET);
            let (status, passage, _) = lab::SOURCES[i];
            c.text(445, y + 9, 0, status, if i == 0 { GOLD } else { MINT });
            c.text(445, y + 33, 2, passage, NAVY);
            c.text(840, y + 10, 0, "SIMILARITY", MUTED);
            c.progress(Rect(840, y + 38, 132, 10), score, SKY);
            c.right(1046, y + 31, 2, &format!("{score:.2}"), SKY);
            self.button(
                c,
                Rect(1070, y + 14, 176, 38),
                "Cite passage",
                Explore(E::Cite(i)),
                choose(i),
            );
        }
        if search.supported() {
            self.solved_case(
                c,
                "Source checked",
                "questions resolved",
                question.explanation,
            );
        } else if picked.is_some() {
            finding(
                c,
                GOLD,
                "Does that passage answer the question?",
                question.explanation,
            );
        } else {
            finding(
                c,
                SKY,
                "Check the wording and the date",
                "Similarity measures how close the two text representations are. It cannot tell you whether a policy is current or whether it contains the answer.",
            )
        }
    }

    pub(super) fn image_lab(&mut self, c: &mut Canvas) {
        let d = self.lesson.denoise;
        c.text(LEFT, 269, 0, "PRODUCT PHOTO", MUTED);
        c.text(855, 269, 0, "NOISE TO SUBTRACT", MUTED);
        self.cases(
            c,
            Rect(LEFT, 295, 411, 38),
            &["Cup", "Flask"],
            d.shot,
            E::Object,
        );
        self.choices(
            c,
            Rect(855, 295, 411, 38),
            &["0.2", "0.4", "0.6", "0.8"],
            d.estimate,
            E::Subtract,
        );
        let residual = d.residual();
        for (x, restored) in [(LEFT, false), (855, true)] {
            c.round(Rect(x, 352, 411, 248), 14, INSET);
            c.text(
                x + 21,
                367,
                0,
                if restored {
                    "RECONSTRUCTION"
                } else {
                    "NOISY INPUT"
                },
                MUTED,
            );
            let tile = product(d, restored);
            for (j, row) in tile.buf.chunks_exact(tile.w as usize).enumerate() {
                let start = (392 + j) * c.w as usize + (x + 21) as usize;
                c.buf[start..start + row.len()].copy_from_slice(row);
            }
        }
        c.text(443, 563, 1, "A known design with added noise", MUTED);
        c.text(
            876,
            563,
            2,
            &format!("Residual noise    {:.2}", residual.abs()),
            if residual == 0. { MINT } else { GOLD },
        );
        let (color, title, tip) = if residual == 0. {
            (
                MINT,
                "The original design is back!",
                "Here we know the exact noise added to the picture. In one common diffusion recipe a trained model estimates the noise as it refines a new image over many steps.",
            )
        } else if residual > 0. {
            (
                SKY,
                "Some noise remains",
                "Increase the amount you subtract. The right image uses the same noise pattern and reverses the original scaling. Can you get the residual down to zero?",
            )
        } else {
            (
                GOLD,
                "You removed too much",
                "Subtracting too much reverses the grain instead of clearing it. Try a smaller amount and watch the residual, which measures the size of the remaining noise.",
            )
        };
        finding(c, color, title, tip);
    }

    pub(super) fn decoding_lab(&mut self, c: &mut Canvas) {
        let d = self.lesson.decoder;
        let result = d.decode();
        c.text(LEFT, 269, 0, "DRAFT MODEL", MUTED);
        c.text(855, 269, 0, "TOKENS PROPOSED PER ROUND", MUTED);
        self.cases(
            c,
            Rect(LEFT, 295, 411, 38),
            &["Strong", "Patchy", "Poor"],
            d.model,
            E::Drafter,
        );
        self.choices(
            c,
            Rect(855, 295, 411, 38),
            &["Off", "1", "2", "4"],
            d.lookahead,
            E::Ahead,
        );
        c.round(Rect(LEFT, 352, SPAN, 250), 14, INSET);
        c.text(
            444,
            368,
            0,
            "FINAL ANSWER    /    WHERE EACH TOKEN CAME FROM",
            MUTED,
        );
        for (j, (token, source)) in result.tokens.iter().enumerate() {
            use lab::Origin::*;
            let (caption, color) = match source {
                Direct => ("Direct", SKY),
                Accepted => ("Accepted", MINT),
                Corrected => ("Corrected", GOLD),
                Bonus => ("Bonus", LILAC),
            };
            let x = 445 + 100 * j as i32;
            c.round(Rect(x, 396, 93, 64), 10, mix(PAPER, color, 22));
            c.center(x + 46, 404, 3, token, NAVY);
            c.center(x + 46, 434, 0, caption, color);
        }
        c.text(445, 480, 0, "TOTAL TIME", MUTED);
        c.text(
            626,
            480,
            0,
            &format!(
                "Main model calls    {}",
                result.target_ms / lab::Decoded::VERIFY_MS
            ),
            SKY,
        );
        c.text(
            819,
            480,
            0,
            &format!(
                "Draft guesses    {}",
                result.draft_ms / lab::Decoded::GUESS_MS
            ),
            LILAC,
        );
        for (i, (label, target, extra)) in [
            ("No draft", lab::Decoded::BASELINE_MS, 0),
            ("Your plan", result.target_ms, result.draft_ms),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 511 + i as i32 * 39;
            c.text(445, y, 2, label, NAVY);
            let w = target as i32 * 3;
            let call_width = lab::Decoded::VERIFY_MS as i32 * 3;
            for call in 0..w / call_width {
                c.round(
                    Rect(626 + call * call_width, y + 3, call_width - 2, 16),
                    4,
                    SKY,
                );
            }
            if extra != 0 {
                c.round(Rect(626 + w, y + 3, extra as i32 * 3 - 2, 16), 4, LILAC);
            }
            c.right(1244, y - 3, 4, &format!("{} ms", target + extra), NAVY);
        }
        let (color, title, tip) = if d.fastest() {
            (
                MINT,
                "Fastest option for this draft model",
                [
                    "Every guess matched. A full batch can also earn one bonus token from the main model. Fewer calls can outweigh the cost of drafting.",
                    "A two-token draft wins. Longer drafts often waste work after the first wrong guess. The main model supplies the correction before the next round.",
                    "Checking bad guesses wastes time. Running the main model alone wins here. Real gains depend on workload, hardware and how often the models agree.",
                ][d.model],
            )
        } else if d.model == 1 && d.lookahead == 3 {
            (
                GOLD,
                "The first mistake ends the group",
                "The draft says 'was' where the main model says 'is'. The next guess in that group goes to waste. Try shortening the draft and compare the number of guesses.",
            )
        } else if d.model == 2 {
            (
                GOLD,
                "Every group starts with a mistake",
                "Even the first guess, 'Our', needs correcting to 'The'. The main model still makes eight calls, plus the cost of the draft. Is it worth drafting at all?",
            )
        } else {
            (
                SKY,
                "Same answer, different time",
                "A draft token costs 2 ms. The main model checks a whole group in 12 ms and corrects the first mistake. Compare all four settings, including Off.",
            )
        };
        finding(c, color, title, tip);
    }

    pub(super) fn release_lab(&mut self, c: &mut Canvas) {
        let kit = self.lesson.package;
        let (_, brief, explanation) = lab::REQUESTS[kit.client];
        self.cases(
            c,
            Rect(LEFT, 269, SPAN, 39),
            &lab::REQUESTS.map(|r| r.0),
            kit.client,
            E::Request,
        );
        c.text(LEFT, 337, 3, brief, NAVY);
        #[cfg(test)]
        assert!(width(3, brief) <= SPAN);
        for (i, (name, detail)) in lab::COMPONENTS.iter().enumerate() {
            let x = LEFT + i as i32 % 3 * 284;
            let y = 391 + i as i32 / 3 * 108;
            let r = Rect(x, y, 275, 97);
            let active = kit.has(i);
            let over = self.hit(r, Explore(E::Include(i)));
            let color = if active {
                MINT
            } else if over {
                SKY
            } else {
                BORDER
            };
            c.panel(r, if active { mix(PANEL, MINT, 19) } else { INSET }, color);
            c.round(
                Rect(x + 15, y + 15, 23, 23),
                7,
                if active { MINT } else { MUTED },
            );
            if active {
                checkmark(c, x + 26, y + 27, PAPER)
            } else {
                c.round(Rect(x + 17, y + 17, 19, 19), 5, PAPER);
            }
            c.text(x + 50, y + 14, 4, name, if active { MINT } else { NAVY });
            c.wrap(x + 15, y + 52, 246, 1, detail, MUTED);
        }
        if kit.matches() {
            self.solved_case(c, "Package fits", "requests met", explanation);
        } else if kit.extras() {
            finding(
                c,
                GOLD,
                "Your package includes something extra",
                "Review the request and take out any optional items. An open release can stand on its own without a paper or access to a server.",
            )
        } else if kit.client == 3 && kit.has(2) && !kit.has(5) {
            finding(
                c,
                SKY,
                "Can the recipient pass the model on?",
                "Sharing parameters puts the weights in someone else's hands. Check that they have permission to study, change and redistribute the system too.",
            )
        } else if kit.client == 3 {
            finding(
                c,
                SKY,
                "What would another team need?",
                "Include the means to run, understand and change the model, plus permission to do so. This example uses a simplified open-source checklist.",
            )
        } else {
            finding(
                c,
                SKY,
                "Select only what this partner needs",
                "A paper, an online service and a copy of the model all give different kinds of access. Select a card to include it and click again to remove it.",
            )
        }
    }
}

// A tiny original product sketch. Drawing it with the game palette keeps
// this educational illustration self-contained and independent of asset IO.
fn sketch(flask: bool) -> Canvas {
    let mut c = Canvas::new(369, 156);
    let tint = if flask { LILAC } else { MINT };
    for y in 0..156 {
        c.rect(
            0,
            y,
            369,
            1,
            mix(
                PAPER,
                tint,
                if y < 115 { 18 + y / 3 } else { 69 - (y - 115) },
            ),
        );
    }
    c.oval(189, 133, 85, 11, mix(PANEL, tint, 85));
    c.oval(184, 131, 64, 8, mix(PANEL, tint, 135));
    let (left, top, w) = if flask { (152, 34, 66) } else { (124, 46, 105) };
    if flask {
        c.round(Rect(162, 12, 46, 28), 8, NAVY);
        c.rect(162, 25, 46, 3, GOLD);
        for x in (169..205).step_by(5) {
            c.stroke(x, 15, x, 22, 2, MUTED);
        }
    } else {
        c.oval(230, 82, 36, 33, mix(tint, NAVY, 65));
        c.oval(230, 82, 25, 22, mix(PAPER, tint, 46));
    }
    c.round(Rect(left, top, w, 135 - top), 18, mix(tint, NAVY, 80));
    c.round(Rect(left, top, w - 8, 131 - top), 15, tint);
    c.glass(Rect(left + 6, top + 5, w / 3, 118 - top), 13, PAPER, 30);
    c.glass(Rect(left + 11, top + 9, 5, 98 - top), 3, PAPER, 55);
    if !flask {
        c.oval(176, 50, 52, 11, mix(tint, PAPER, 105));
        c.oval(176, 50, 47, 8, mix(tint, NAVY, 165));
        c.oval(176, 52, 43, 5, NAVY);
    }
    let x = left + w / 2;
    c.oval(x, 88, 16, 16, PAPER);
    c.oval(x, 88, 12, 12, GOLD);
    c.stroke(x - 11, 89, x + 11, 89, 4, PAPER);
    c.stroke(x - 8, 96, x + 8, 96, 3, PAPER);
    c
}

fn product(d: lab::Denoise, restored: bool) -> &'static Canvas {
    // Two inputs and four estimates per input. Cache each preview on demand.
    static TILES: [OnceLock<Canvas>; 10] = [const { OnceLock::new() }; 10];
    let index = d.shot * 5 + if restored { 1 + d.estimate } else { 0 };
    TILES[index].get_or_init(|| {
        let mut c = sketch(d.shot == 1);
        let mut seed = 7729u32 + d.shot as u32;
        for pixel in &mut c.buf {
            let mut rgb = pixel.to_be_bytes();
            for channel in &mut rgb[1..] {
                // A sum of centered uniforms approximates unit Gaussian noise.
                let mut noise = -6.;
                for _ in 0..12 {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    noise += ((seed >> 8) as f32) / 16_777_216.;
                }
                let value = *channel as f32 / 127.5 - 1.;
                let sample = d.sample(value, noise);
                let out = if restored {
                    d.recover(sample, noise)
                } else {
                    sample
                };
                *channel = ((out + 1.) * 127.5).round().clamp(0., 255.) as u8;
            }
            *pixel = u32::from_be_bytes(rgb);
        }
        c
    })
}
