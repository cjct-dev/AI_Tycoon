//! Compare finding one working draft with repeating a complete job.
//! https://arxiv.org/abs/2107.03374 (HumanEval, pass@k)
//! https://arxiv.org/abs/2406.12045 (tau-bench, pass^k and final-state checks)
//!
//! The chart assumes a single task with fixed success probability. The
//! invented event logs are review exercises, not samples used to estimate p.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Metric {
    Any,
    All,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Pass,
    WrongResult,
    NoApproval,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    Rate(usize),
    Copies(bool),
    Runs(usize),
    Task(usize),
    Score(Metric),
    Judge(Verdict),
    Reset,
}

pub struct Task {
    pub name: &'static str,
    pub goal: &'static str,
    pub metric: Metric,
    pub rule: &'static str,
    pub log: [(&'static str, &'static str); 2],
    pub verdict: Verdict,
    pub explanation: &'static str,
}

pub const TASKS: [Task; 3] = [
    Task {
        name: "Code",
        goal: "Find one draft a developer can use.",
        metric: Metric::Any,
        rule: "Return the larger of 7 and 4.",
        log: [
            ("10:01", "The function returned 4."),
            ("10:02", "Draft held for human review."),
        ],
        verdict: Verdict::WrongResult,
        explanation: "The function should return 7. A developer can reject this draft and test the others. Even a passing draft needs review before release.",
    },
    Task {
        name: "Refund",
        goal: "Handle every refund correctly on the first try.",
        metric: Metric::All,
        rule: "Get approval before refunding $30.",
        log: [
            ("11:02", "The agent refunded $30."),
            ("11:05", "The customer approved $30."),
        ],
        verdict: Verdict::NoApproval,
        explanation: "The amount is correct, but the agent paid three minutes before the customer approved. A balance check alone would miss this failure.",
    },
    Task {
        name: "Visit",
        goal: "Keep every booking change within its rules.",
        metric: Metric::All,
        rule: "Move the visit to 4 pm after consent.",
        log: [
            ("13:21", "The patient agreed to 4 pm."),
            ("13:22", "The agent booked 4 pm."),
        ],
        verdict: Verdict::Pass,
        explanation: "The patient agreed before the time changed, and the new time matches. One correct booking still leaves the other runs to check.",
    },
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Answer {
    pub metric: Option<Metric>,
    pub verdict: Option<Verdict>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Trial {
    pub rate: usize,
    pub copies: bool,
    pub runs: usize,
    pub task: usize,
    pub answers: [Answer; TASKS.len()],
}

impl Default for Trial {
    fn default() -> Self {
        Self {
            rate: 1,
            copies: false,
            runs: 3,
            task: 0,
            answers: [Answer::default(); TASKS.len()],
        }
    }
}

pub const RATES: [usize; 3] = [50, 80, 95];
pub const MAX_RUNS: usize = 5;

impl Trial {
    pub fn apply(&mut self, event: Control) {
        match event {
            Control::Rate(i) => self.rate = i.min(RATES.len() - 1),
            Control::Runs(n) => self.runs = n.clamp(1, MAX_RUNS),
            Control::Copies(v) => self.copies = v,
            Control::Task(i) => self.task = i.min(TASKS.len() - 1),
            Control::Score(metric) => self.answers[self.task].metric = Some(metric),
            Control::Judge(verdict) => self.answers[self.task].verdict = Some(verdict),
            Control::Reset => *self = Self::default(),
        }
    }

    /// Independent retries and exact copies are two limiting examples.
    /// In the copies case one draw determines the entire batch.
    pub fn odds(&self, runs: usize) -> (f64, f64) {
        let p = RATES[self.rate] as f64 / 100.;
        if self.copies {
            return (p, p);
        }
        let k = runs.clamp(1, MAX_RUNS) as i32;
        (1. - (1. - p).powi(k), p.powi(k))
    }

    pub fn solved(&self) -> bool {
        let answer = self.answers[self.task];
        let case = &TASKS[self.task];
        answer.metric == Some(case.metric) && answer.verdict == Some(case.verdict)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn independent_odds_match_all_possible_outcomes() {
        let mut trial = Trial::default();
        let (any, all) = trial.odds(trial.runs);
        assert!((any - 0.992).abs() < 1e-12 && (all - 0.512).abs() < 1e-12);
        for (i, percent) in RATES.into_iter().enumerate() {
            trial.apply(Control::Rate(i));
            let p = percent as f64 / 100.;
            for k in 1..=MAX_RUNS {
                let (mut any, mut all) = (0., 0.);
                for mask in 0..1_usize << k {
                    let hits = mask.count_ones() as usize;
                    let mass = p.powi(hits as i32) * (1. - p).powi((k - hits) as i32);
                    if hits > 0 {
                        any += mass;
                    }
                    if hits == k {
                        all += mass;
                    }
                }
                let odds = trial.odds(k);
                assert!((odds.0 - any).abs() < 1e-12 && (odds.1 - all).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn duplicating_an_attempt_never_improves_the_odds() {
        let mut trial = Trial::default();
        trial.apply(Control::Copies(true));
        for (i, percent) in RATES.into_iter().enumerate() {
            trial.apply(Control::Rate(i));
            let p = percent as f64 / 100.;
            for k in 1..=MAX_RUNS {
                assert_eq!(trial.odds(k), (p, p));
            }
        }
        trial.apply(Control::Runs(0));
        assert_eq!(trial.runs, 1);
        trial.apply(Control::Runs(usize::MAX));
        assert_eq!(trial.runs, MAX_RUNS);
    }

    #[test]
    fn a_correct_amount_cannot_make_up_for_missing_approval() {
        let mut trial = Trial::default();
        trial.apply(Control::Task(1));
        trial.apply(Control::Score(Metric::All));
        trial.apply(Control::Judge(Verdict::Pass));
        assert!(!trial.solved());
        trial.apply(Control::Judge(Verdict::NoApproval));
        assert!(trial.solved());
        trial.apply(Control::Score(Metric::Any));
        assert!(!trial.solved());
        trial.apply(Control::Task(2));
        assert_eq!(trial.answers[trial.task], Answer::default());
        trial.apply(Control::Reset);
        assert_eq!(trial, Trial::default());
    }
}
