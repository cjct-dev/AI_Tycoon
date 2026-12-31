//! Next-token prediction, training stages, architecture, agents and evidence.
use super::*;
use crate::lesson::models as lab;

// Show the first four positions of one layer. The top row holds the input
// positions. Each attention output can use its own and all earlier inputs.
fn connections(c: &mut Canvas, x: i32, y: i32, attention: bool) {
    let node = |i| x + i * 35;
    if attention {
        for out in 0..4 {
            for input in 0..=out {
                c.stroke(
                    node(input),
                    y - 9,
                    node(out),
                    y + 9,
                    1,
                    mix(INSET, SKY, 155),
                );
            }
        }
        for i in 0..4 {
            for top in [y - 9, y + 9] {
                c.round(Rect(node(i) - 3, top - 3, 7, 7), 3, SKY);
            }
        }
    } else {
        for i in 0..4 {
            c.round(Rect(node(i) - 4, y - 4, 9, 9), 4, LILAC);
            if i < 3 {
                let end = node(i + 1) - 9;
                c.stroke(node(i) + 8, y, end, y, 2, LILAC);
                c.stroke(end - 4, y - 4, end, y, 2, LILAC);
                c.stroke(end - 4, y + 4, end, y, 2, LILAC);
            }
        }
    }
}

impl App {
    pub(super) fn token_lab(&mut self, c: &mut Canvas) {
        let prompt = self.lesson.completion;
        let (weights, candidates) = prompt.probabilities();
        c.text(LEFT, 270, 0, "JOB IN THE SENTENCE", MUTED);
        c.text(707, 270, 0, "CAN THE MODEL SEE IT?", MUTED);
        c.text(991, 270, 0, "SAMPLING TEMPERATURE", MUTED);
        self.choices(
            c,
            Rect(LEFT, 295, 270, 38),
            &["Baker", "Tailor"],
            prompt.prompt,
            E::Prompt,
        );
        self.choices(
            c,
            Rect(707, 295, 270, 38),
            &["Visible", "Hidden"],
            prompt.mask,
            E::Mask,
        );
        self.choices(
            c,
            Rect(991, 295, 275, 38),
            &["0.5", "1.0", "2.0"],
            prompt.temperature,
            E::Temperature,
        );
        for x in [LEFT, 853] {
            c.round(Rect(x, 354, 413, 247), 14, INSET)
        }
        c.text(445, 374, 0, "INPUT TOKENS", MUTED);
        c.right(812, 374, 0, "ATTENTION WEIGHT", SKY);
        c.text(876, 374, 0, "NEXT TOKEN", MUTED);
        c.right(1243, 374, 0, "CHANCE", LILAC);
        for (i, word) in ["A", ["baker", "tailor"][prompt.prompt], "cut", "the"]
            .iter()
            .enumerate()
        {
            let y = 414 + i as i32 * 43;
            let hidden = prompt.mask == 1 && i == 1;
            c.text(
                445,
                y,
                4,
                if hidden { "[hidden]" } else { word },
                if hidden { MUTED } else { NAVY },
            );
            c.progress(Rect(551, y + 8, 187, 11), weights[i], SKY);
            c.right(811, y + 1, 2, &format!("{:.0}%", weights[i] * 100.), SKY)
        }
        for (i, word) in ["bread", "cloth", "paper"].iter().enumerate() {
            let y = 414 + i as i32 * 43;
            c.text(876, y, 4, word, NAVY);
            c.progress(Rect(966, y + 8, 202, 11), candidates[i], LILAC);
            c.right(
                1243,
                y + 1,
                2,
                &format!("{:.0}%", candidates[i] * 100.),
                LILAC,
            )
        }
        c.text(876, 550, 1, "Illustration with hand-set weights", MUTED);
        let (color, title, body) = if prompt.mask != 0 {
            (
                LILAC,
                "Missing context changes the guess",
                "With the job hidden, the model cannot tell a baker from a tailor. The word 'cut' now carries the most weight. Both sentences give the same probabilities.",
            )
        } else if candidates[1] >= lab::Completion::CLOTH_TARGET {
            (
                MINT,
                "Cloth is the clear favorite!",
                "Lower temperature concentrates the next-word chances on cloth. It leaves attention unchanged. Hide the job to see how much this guess depends on a single word.",
            )
        } else if prompt.temperature != 1 {
            (
                LILAC,
                "Temperature changes the odds",
                "Higher temperature spreads the chances across several words. A lower setting favors the most likely answer. Which job would make cloth a better guess?",
            )
        } else {
            (
                LILAC,
                "What matters for the next word?",
                "The left side shows how this example mixes clues from the sentence. The right side shows possible next words. Try a tailor, then lower the temperature.",
            )
        };
        finding(c, color, title, body)
    }
    pub(super) fn phases_lab(&mut self, c: &mut Canvas) {
        let stage = self.lesson.stage;
        let answer = self.lesson.answers[stage];
        self.cases(
            c,
            Rect(LEFT, 270, SPAN, 40),
            &["Case 1", "Case 2", "Case 3", "Case 4"],
            stage,
            E::Stage,
        );
        let case = &lab::PHASES[stage];
        let correct = case.answer;
        c.round(Rect(LEFT, 334, SPAN, 145), 14, INSET);
        c.text(446, 351, 4, case.headline, NAVY);
        c.wrap(446, 392, 795, 3, case.request, MUTED);
        let labels = [
            "Pretraining",
            "Supervised fine-tuning",
            "Preference training",
            "Held-out evaluation",
        ];
        for (i, label) in labels.iter().enumerate() {
            self.button(
                c,
                Rect(
                    LEFT + 429 * (i as i32 % 2),
                    498 + 54 * (i as i32 / 2),
                    415,
                    41,
                ),
                label,
                Explore(E::Answer(i)),
                answer_color(answer, i, correct),
            );
        }
        if answer == Some(correct) {
            self.solved_case(c, "Good match", "cases solved", case.explanation)
        } else if let Some(i) = answer {
            let tip = [
                "This stage learns broad patterns by predicting pieces of text in a large collection.",
                "This stage learns from examples of the desired answer for a particular question.",
                "This stage learns which of several replies people prefer.",
                "This stage checks the finished model against fresh examples reserved for testing.",
            ][i];
            finding(c, GOLD, "Try another phase", tip)
        } else {
            finding(
                c,
                SKY,
                "Look at the evidence the team has",
                "The right choice depends on whether you have broad text, examples of a desired answer, ranked alternatives or fresh test cases.",
            )
        }
    }
    pub(super) fn architecture_lab(&mut self, c: &mut Canvas) {
        let (architecture, length) = (self.lesson.architecture, self.lesson.length);
        let (pairs, updates) = lab::layer_counts(architecture, length);
        c.text(LEFT, 270, 0, "LAYER MIX", MUTED);
        c.text(894, 270, 0, "PROMPT TOKENS", MUTED);
        self.choices(
            c,
            Rect(LEFT, 295, 455, 38),
            &["Attention", "Hybrid", "Recurrent"],
            architecture,
            E::Architecture,
        );
        self.choices(
            c,
            Rect(894, 295, 372, 38),
            &["128", "512", "2,048", "8,192"],
            length,
            E::Length,
        );
        c.round(Rect(LEFT, 355, SPAN, 245), 14, INSET);
        c.text(445, 373, 0, "LAYERS    /    FIRST FOUR POSITIONS", MUTED);
        for i in 0..4 {
            let attention = i >= 4 - lab::ATTENTION_LAYERS[architecture] as i32;
            let color = if attention { SKY } else { LILAC };
            let y = 403 + i * 45;
            c.round(Rect(445, y, 344, 37), 9, mix(PANEL, color, 27));
            c.text(
                458,
                y + 7,
                2,
                &format!(
                    "{}    {}",
                    i + 1,
                    if attention {
                        "Causal attention"
                    } else {
                        "Recurrent state"
                    }
                ),
                color,
            );
            connections(c, 658, y + 18, attention);
        }
        c.text(820, 373, 0, "ATTENTION PAIRS   /   ONE HEAD PER LAYER", SKY);
        c.text(820, 406, 5, &grouped(pairs), NAVY);
        c.text(
            820,
            446,
            1,
            "Each token looks at itself and earlier tokens.",
            MUTED,
        );
        c.text(820, 491, 0, "RECURRENT STATE UPDATES", LILAC);
        c.text(820, 519, 5, &grouped(updates), NAVY);
        c.text(
            820,
            555,
            1,
            "Each token updates a running state once per layer.",
            MUTED,
        );
        let (color, title, body) = match (architecture, length) {
            (1, 3) => (
                MINT,
                "One attention layer fits the limit!",
                "This hybrid keeps direct access to earlier tokens in one layer. Real performance also depends on memory, hardware, software and the quality of the results.",
            ),
            (_, 0..=2) => (
                LILAC,
                "How much work does a longer prompt add?",
                "Make the prompt four times longer. Each attention layer now scores about 16 times as many pairs. Each recurrent layer does four times as many updates.",
            ),
            (0, _) => (
                GOLD,
                "Four attention layers exceed the limit",
                "Each layer scores over 33 million pairs for 8,192 tokens. Try replacing some of the attention layers with recurrent layers.",
            ),
            _ => (
                GOLD,
                "Where did the attention pairs go?",
                "Each recurrent layer carries a running summary forward. Try a hybrid to give one layer direct access to earlier tokens.",
            ),
        };
        finding(c, color, title, body)
    }
    pub(super) fn agent_lab(&mut self, c: &mut Canvas) {
        let chain = self.lesson.chain;
        let survival = chain.survival();
        let steps = chain.length();
        let p = survival[steps];
        c.text(LEFT, 270, 0, "STEP SUCCESS", MUTED);
        c.text(685, 270, 0, "STEPS IN TASK", MUTED);
        c.text(933, 270, 0, "REVIEWED STEPS", MUTED);
        self.choices(
            c,
            Rect(LEFT, 295, 250, 38),
            &["85%", "95%", "99%"],
            chain.success,
            E::Success,
        );
        self.choices(
            c,
            Rect(685, 295, 234, 38),
            &["2", "5", "10"],
            chain.steps,
            E::Steps,
        );
        self.choices(
            c,
            Rect(933, 295, 333, 38),
            &["None", "Last", "Each"],
            chain.review,
            E::Review,
        );
        c.round(Rect(LEFT, 354, SPAN, 246), 14, INSET);
        c.text(
            445,
            373,
            0,
            "CHANCE THAT ALL STEPS SO FAR ARE CORRECT",
            MUTED,
        );
        let slot = 789 / (steps + 1) as i32;
        for (i, &rate) in survival.iter().take(steps + 1).enumerate() {
            let x = 451 + i as i32 * slot + slot / 2;
            let h = (rate * 118.).round() as i32;
            let color = if i == steps { MINT } else { SKY };
            c.round(Rect(x - 19, 430, 38, 118), 8, BORDER);
            c.round(Rect(x - 19, 548 - h, 38, h), 8, color);
            c.center(x, 522 - h, 1, &format!("{:.1}%", rate * 100.), color);
            c.center(
                x,
                559,
                0,
                &if i == 0 {
                    "Start".into()
                } else {
                    format!("Step {i}")
                },
                MUTED,
            )
        }
        let (color, body) = if chain.meets_goal() {
            (
                MINT,
                "You beat the target! Each review corrects 75% of errors at that step here. Real reviews take time, and reviewers can repeat the same mistakes as the model.",
            )
        } else if chain.success != 1 || chain.steps != 2 {
            (
                SKY,
                "Shorter tasks and more reliable steps both improve the odds. For this challenge, set the step rate to 95% and the length to 10. Which review policy works?",
            )
        } else if chain.review == 0 {
            (
                SKY,
                "A 95% chance sounds good, but all ten steps must work. Compare a final check with reviewing each step. Each review can fix 75% of errors at that step.",
            )
        } else {
            (
                GOLD,
                "The last check can only fix errors at step ten. Earlier mistakes still spoil the job. Try reviewing each step as it happens.",
            )
        };
        finding(
            c,
            color,
            &format!("{:.1}% chance of completing the entire job", p * 100.),
            body,
        )
    }
    pub(super) fn claims_lab(&mut self, c: &mut Canvas) {
        let claim = self.lesson.claim;
        let case = &lab::CLAIMS[claim];
        let verdict = self.lesson.verdicts[claim];
        self.cases(
            c,
            Rect(LEFT, 269, SPAN, 40),
            &["RSI trial", "AGI candidate", "ASI candidate"],
            claim,
            E::Claim,
        );
        c.round(Rect(LEFT, 330, SPAN, 205), 14, INSET);
        c.text(444, 345, 0, "FICTIONAL CLAIM", LILAC);
        c.text(444, 374, 4, case.claim, NAVY);
        for (i, (label, score)) in case.scores.iter().enumerate() {
            let y = 413 + i as i32 * 35;
            c.text(444, y, 2, label, MUTED);
            c.progress(Rect(698, y + 6, 426, 12), *score as f32 / 100., LILAC);
            c.right(1235, y, 2, &format!("{score} / 100"), NAVY)
        }
        for (i, option) in case.verdicts.iter().enumerate() {
            self.button(
                c,
                Rect(LEFT + 429 * i as i32, 551, 415, 41),
                option,
                Explore(E::Verdict(i)),
                answer_color(verdict, i, case.answer),
            );
        }
        if verdict == Some(case.answer) {
            self.solved_case(c, "Evidence checked", "claims reviewed", case.explanation);
        } else if verdict.is_some() {
            finding(
                c,
                GOLD,
                "Take a closer look at the scores",
                case.explanation,
            );
        } else {
            finding(
                c,
                SKY,
                "Which finding would you report?",
                "Look for missing comparisons and weak spots in the scores. These scenarios are invented. Field notes explain what the three terms mean.",
            )
        }
    }
}
