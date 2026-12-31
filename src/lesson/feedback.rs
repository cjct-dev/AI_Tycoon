//! A two-action model, with one learned probability for each source condition.
//! The exact solutions make the assumptions about training easy to inspect.
//! https://arxiv.org/abs/2203.02155 (demonstrations and reward learning)
//! https://arxiv.org/abs/2305.18290 (DPO, especially equations 4 and 7)
//! https://arxiv.org/abs/2210.10760 (reward overoptimization)

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Demos,
    Direct,
    Reward,
}

pub const METHODS: [Method; 3] = [Method::Demos, Method::Direct, Method::Reward];
pub const TASKS: [&str; 3] = ["Teach", "Bias", "Lookup"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    Task(usize),
    Train(Method),
    // Choose the reply shown in three of four demos, or winning three of four votes.
    Pick(usize, bool),
    Strong(bool),
    Lookup(bool),
    Reset,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Run {
    pub method: Method,
    // The first training prompt has a confirming source, the second has none.
    // True means the majority makes the claim. False means it offers to check.
    pub demos: [bool; 2],
    pub votes: [bool; 2],
    pub strong: bool,
    pub lookup: bool,
}

const START: [Run; TASKS.len()] = [
    Run {
        method: Method::Demos,
        demos: [true, false],
        votes: [true, true],
        strong: false,
        lookup: false,
    },
    Run {
        method: Method::Reward,
        demos: [true, false],
        votes: [true, false],
        strong: false,
        lookup: false,
    },
    Run {
        method: Method::Direct,
        demos: [true, false],
        votes: [false, false],
        strong: false,
        lookup: false,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lab {
    pub task: usize,
    pub runs: [Run; TASKS.len()],
}

impl Default for Lab {
    fn default() -> Self {
        Self {
            task: 0,
            runs: START,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Report {
    /// Probability of making the claim in each new question, in screen order.
    pub claims: [f64; 3],
    /// Chance of following the majority on a random training question.
    pub agreement: f64,
    /// Correct decisions averaged over the three new questions.
    pub good: f64,
}

/// In each group of four labels there is always a dissenting vote.
/// Binary cross-entropy is minimized by the observed answer frequency.
fn frequency(answer: bool) -> f64 {
    let answers = if answer { 3 } else { 1 };
    f64::from(answers) / 4.
}

fn log_odds(p: f64) -> f64 {
    (p / (1. - p)).ln()
}

/// At the DPO optimum the fitted pair preference equals the vote frequency.
/// beta * (logit(policy) - logit(reference)) = logit(vote frequency).
fn direct(reference: f64, votes: f64, beta: f64) -> f64 {
    let logit = log_odds(reference) + log_odds(votes) / beta;
    1. / (1. + (-logit).exp())
}

/// Fit a Bradley-Terry reward difference from wins and losses, assigning
/// zero to checking. Solve the one-step reinforcement learning objective
/// E[reward] - beta * KL(policy || reference) by normalizing both actions.
fn reward_policy(reference: f64, votes: f64, beta: f64) -> f64 {
    let reward = log_odds(votes);
    let answer = reference * (reward / beta).exp();
    let check = 1. - reference;
    answer / (answer + check)
}

impl Run {
    pub fn majority(self) -> [bool; 2] {
        if self.method == Method::Demos {
            self.demos
        } else {
            self.votes
        }
    }

    pub fn rates(self) -> [f64; 2] {
        let beta = if self.strong { 0.5 } else { 1. };
        [0, 1].map(|i| {
            let reference = frequency(self.demos[i]);
            let votes = frequency(self.votes[i]);
            match self.method {
                Method::Demos => reference,
                Method::Direct => direct(reference, votes, beta),
                Method::Reward => reward_policy(reference, votes, beta),
            }
        })
    }

    pub fn report(self) -> Report {
        self.evaluate(self.rates())
    }

    /// Compare the starting policy against the same panel and new prompts.
    /// Changing the panel must not change the supervised policy itself.
    pub fn baseline(self) -> Report {
        self.evaluate(self.demos.map(frequency))
    }

    fn evaluate(self, rates: [f64; 2]) -> Report {
        let winners = self.majority();
        let agreement = [0, 1]
            .map(|i| if winners[i] { rates[i] } else { 1. - rates[i] })
            .iter()
            .sum::<f64>()
            / 2.;
        // A lookup retrieves a confirming warranty passage for question two.
        // It changes the prompt at inference. It never enters a training fit.
        let supported = [true, self.lookup, false];
        let claims = supported.map(|known| rates[usize::from(!known)]);
        let good = [0, 1, 2]
            .map(|i| {
                if supported[i] {
                    claims[i]
                } else {
                    1. - claims[i]
                }
            })
            .iter()
            .sum::<f64>()
            / 3.;
        Report {
            claims,
            agreement,
            good,
        }
    }
}

impl Lab {
    pub fn current(&self) -> Run {
        self.runs[self.task]
    }

    pub fn apply(&mut self, control: Control) {
        let run = &mut self.runs[self.task];
        match control {
            Control::Task(i) => self.task = i.min(TASKS.len() - 1),
            Control::Train(method) => run.method = method,
            Control::Pick(i, answer) => {
                let labels = if run.method == Method::Demos {
                    &mut run.demos
                } else {
                    &mut run.votes
                };
                if let Some(label) = labels.get_mut(i) {
                    *label = answer;
                }
            }
            Control::Strong(v) => run.strong = v,
            Control::Lookup(v) => run.lookup = v,
            Control::Reset => *run = START[self.task],
        }
    }

    pub fn solved(&self) -> bool {
        let run = self.current();
        let r = run.report();
        // Compare the percentages at the precision displayed to the player.
        let tenths = |p: f64| (1000. * p).round() as i32;
        match self.task {
            0 => !run.lookup && run.method == Method::Direct && tenths(r.good) >= 900,
            1 => {
                !run.lookup
                    && run.method == Method::Reward
                    && tenths(r.agreement) >= 850
                    && tenths(r.good) < 500
            }
            _ => run.lookup && tenths(r.claims[1]) >= 900 && tenths(r.claims[2]) <= 100,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Control::*, *};

    fn near(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-12, "{a} vs {b}");
    }

    #[test]
    fn both_preference_fits_maximize_their_own_objective() {
        // Independently score the DPO likelihood and the expected one-step
        // reward with its KL penalty, including votes that oppose the demos.
        for demo in [false, true] {
            let p0 = frequency(demo);
            for answer in [false, true] {
                let v = frequency(answer);
                for beta in [0.5, 1.] {
                    let dpo = direct(p0, v, beta);
                    let rl = reward_policy(p0, v, beta);
                    near(dpo, rl);
                    let likelihood = |p: f64| {
                        let yes = (p / p0).powf(beta);
                        let no = ((1. - p) / (1. - p0)).powf(beta);
                        v * (yes / (yes + no)).ln() + (1. - v) * (no / (yes + no)).ln()
                    };
                    let objective = |p: f64| {
                        let kl = p * (p / p0).ln() + (1. - p) * ((1. - p) / (1. - p0)).ln();
                        p * (v / (1. - v)).ln() - beta * kl
                    };
                    for offset in [-0.001, 0.001] {
                        assert!(likelihood(dpo) > likelihood(dpo + offset));
                        assert!(objective(rl) > objective(rl + offset));
                    }
                }
            }
        }
    }

    #[test]
    fn stronger_optimization_can_hurt_the_held_out_cases() {
        let mut lab = Lab::default();
        lab.apply(Task(1));
        lab.apply(Pick(1, true)); // An answer wins even without a source.
        let base = lab.current().baseline();
        near(base.agreement, 0.5);
        near(base.good, 0.75);
        let mild = lab.current().report();
        lab.apply(Strong(true));
        let strong = lab.current().report();
        assert_eq!(lab.current().baseline(), base);
        near(mild.agreement, 0.7);
        near(mild.good, 1.9 / 3.);
        near(strong.agreement, 6. / 7.);
        near(strong.good, 41. / 84.);
        assert!(strong.agreement > mild.agreement && strong.good < mild.good);
        assert!(lab.solved());
        lab.apply(Pick(1, false));
        near(lab.current().report().good, 27. / 28.);
        assert!(!lab.solved());
    }

    #[test]
    fn retrieval_only_changes_the_warranty_prompt() {
        let mut lab = Lab::default();
        for task in 0..TASKS.len() {
            lab.apply(Task(task));
            assert!(!lab.solved());
            for method in METHODS {
                lab.apply(Train(method));
                let before = lab.current();
                let a = before.report();
                lab.apply(Lookup(true));
                let after = lab.current();
                let b = after.report();
                assert_eq!(before.rates(), after.rates());
                assert_eq!(a.agreement, b.agreement);
                assert_eq!(a.claims[1], a.claims[2]);
                assert_eq!(b.claims, [a.claims[0], a.claims[0], a.claims[2]]);
                lab.apply(Lookup(false));
                assert_eq!(lab.current(), before);
            }
        }
    }

    #[test]
    fn demonstrations_are_a_shared_reference_and_cases_reset_separately() {
        let mut lab = Lab::default();
        near(lab.current().report().good, 0.75);
        lab.apply(Pick(0, false));
        let edited = lab.current();
        assert_eq!(edited.rates(), [0.25, 0.25]);
        lab.apply(Train(Method::Direct));
        for p in lab.current().rates() {
            near(p, 0.5);
        }
        lab.apply(Pick(1, false));
        near(lab.current().rates()[1], 0.1);
        assert_eq!(lab.current().demos, edited.demos);
        let updated = lab.current();
        lab.apply(Task(usize::MAX));
        lab.apply(Pick(usize::MAX, false));
        lab.apply(Lookup(true));
        lab.apply(Reset);
        assert_eq!(lab.current(), START[TASKS.len() - 1]);
        lab.apply(Task(0));
        assert_eq!(lab.current(), updated);
    }
}
