//! Each brief has a different mix of label noise, coverage and fitting work.
//! These are game parameters. The real value of training longer is something
//! to measure on held-out examples.
use super::Forecast;
use crate::sim::{Game, Plan};

impl Plan {
    /// Corpus size and the number of controlled trials grow with capability.
    /// A connector or specialist can reuse its predecessor's representations.
    pub(crate) fn foundation_work(self) -> f32 {
        match self.kind {
            4 => 17.,
            5 | 6 => 9.,
            17 => 14.,
            7 => 27.,
            9 => 31.,
            10 => 22.,
            11 => 30.,
            12 => 36.,
            13 => 44.,
            _ => 7.5,
        }
    }

    /// Extra setup as a percentage of the client's base budget. Recorded
    /// outcomes are cheap to replay. Going back through raw media is costly.
    pub(crate) fn extended_cost(self) -> i32 {
        match self.kind {
            5 | 8 | 15 => 25,
            2 | 3 | 14 | 16 => 50,
            _ => 40,
        }
    }

    /// Added score for each of the four plans, before staff, architecture,
    /// recipe and review effects. In particular, running more epochs on
    /// noisy labels can make a model worse on unseen cases.
    pub(crate) fn example_score(self) -> i32 {
        let [basic, curated, longer, both] = match self.kind {
            // The small introductory datasets quickly run out of new signals.
            0 | 1 => [0, 6, 2, 7],
            // Tests, trip times and recorded totals already check many labels.
            5 | 8 | 15 => [2, 5, 9, 10],
            // Noise and ambiguous labels reward careful sampling.
            2 | 3 | 14 | 16 => [0, 6, -2, 8],
            // An adapter limits changes to the base model. Fresh feedback
            // broadens the examples. Either can mitigate overfitting.
            4 | 17 if !matches!(self.recipe, 1 | 2) => [0, 6, -3, 4],
            4 | 17 => [0, 6, 2, 10],
            // Long traces benefit from additional fitting even on basic data.
            7 | 9 | 11 | 12 => [0, 4, 7, 11],
            // Broader tasks benefit from both coverage and enough compute.
            _ => [0, 6, 4, 11],
        };
        match (self.curated, self.deep) {
            (false, false) => basic,
            (true, false) => curated,
            (false, true) => longer,
            (true, true) => both,
        }
    }

    /// A positive gap means the earlier checkpoint generalizes better.
    pub fn overfit_gap(self) -> i32 {
        if !self.deep {
            return 0;
        }
        ((Self {
            deep: false,
            ..self
        })
        .example_score()
            - self.example_score())
        .max(0)
    }

    pub fn training_hint(self) -> &'static str {
        match self.kind {
            0 => {
                "Remove duplicate messages first. More passes through this small inbox add little."
            }
            1 => "Checking the seasonal labels helps more than repeating the same year of sales.",
            2 => {
                "The model may rely on the inspection lamp. Check photos from different shifts first."
            }
            3 => {
                "Check transcripts before training longer. Repeating misheard words reinforces errors."
            }
            5 => {
                "Tests already check many labels. Extra fitting helps the model handle more code paths."
            }
            8 => {
                "Delivery times are recorded. Replay more routes before paying to check every trip."
            }
            14 => {
                "Repeated mispronunciations can stick. Check the script against each recording first."
            }
            15 => {
                "Recorded totals help check the forms. More fitting helps the reader handle unusual layouts."
            }
            16 => {
                "Reusing the wrong search matches can hurt retrieval. Check the labels before extending."
            }
            4 | 17 if !matches!(self.recipe, 1 | 2) => {
                "Full tuning can overfit this small sample. Try LoRA or fresh feedback for a longer run."
            }
            4 | 17 if self.recipe == 1 => {
                "LoRA freezes most weights, so extra fitting can help even with a small sample."
            }
            4 | 17 => "Fresh rankings help the model benefit from more time on a small sample.",
            7 | 9 => {
                "Long examples reward extra fitting. Check whether the extra time will cost the deadline bonus."
            }
            11 | 12 => {
                "Long examples reward extra fitting. Curating them also strengthens the review evidence."
            }
            6 => {
                "Curate captions for dark scenes. A longer run can then learn from those rare examples."
            }
            _ => {
                "Curated traces add evidence for reviewers. Extra fitting can help on longer tasks."
            }
        }
    }
}

impl Forecast {
    /// Cheap data can lose enough points in a single labelling incident
    /// to cost the whole license. Keep that risk out of beginner advice.
    fn recommendable(&self, p: Plan) -> bool {
        self.can_pass
            && self.short_days == 0
            && (p.curated
                || self.score - Game::LABEL_PENALTY >= crate::catalog::BRIEFS[p.kind].target)
    }
}

impl Game {
    /// A teaching suggestion, never a charge or a gate on starting work.
    /// Use the public cost of one setback and two extra days of bills.
    pub fn cash_buffer(&self) -> i32 {
        self.event_cost() + 2 * self.expenses()
    }

    /// Offer a new draft when a planned job leaves little room for a
    /// setback. Prefer the same project if it can still meet its target.
    pub fn budget_alternative(&self, current: Plan) -> Option<(Plan, Forecast)> {
        let limit = i64::from(self.cash) - i64::from(self.cash_buffer());
        if self.lock(current.kind).is_some() {
            return None;
        }
        // Budget choices carry over between briefs. A cheap repeat may
        // have been safe even when the next client needs better labels.
        let quote = self.forecast(current);
        if quote.reserve <= limit && quote.recommendable(current) {
            return None;
        }
        for curated in [true, false] {
            let p = Plan {
                curated,
                deep: false,
                ..current
            };
            if p == current || !self.training_fit(&p).fits() {
                continue;
            }
            let q = self.forecast(p);
            if q.recommendable(p) && q.reserve <= limit {
                return Some((p, q));
            }
        }
        self.repeat_for_cash().filter(|(_, q)| q.reserve <= limit)
    }

    /// Find a short license job the lab already knows how to do. Cover
    /// its payroll, full review and setup costs before counting the fee.
    /// Avoid trials and shared-load losses, even when the gross fee is high.
    pub fn repeat_for_cash(&self) -> Option<(Plan, Forecast)> {
        if self.run.is_some() || self.paused() || self.idle_staff() == 0 {
            return None;
        }
        crate::catalog::ORDER
            .into_iter()
            .filter(|&kind| {
                let brief = &crate::catalog::BRIEFS[kind];
                brief.safety == 0
                    && brief.budget <= self.cash
                    && self.passed(kind)
                    && self.lock(kind).is_none()
            })
            .flat_map(|kind| {
                [true, false].map(|curated| Plan {
                    kind,
                    curated,
                    ..Default::default()
                })
            })
            .filter(|p| self.setup(*p) <= self.cash && self.training_fit(p).fits())
            .map(|p| (p, self.forecast(p)))
            .filter(|(p, q)| {
                q.recommendable(*p) && q.reserve <= i64::from(self.cash) && q.net() > 0
            })
            .max_by_key(|(_, q)| {
                (
                    q.reserve + i64::from(self.cash_buffer()) <= i64::from(self.cash),
                    q.net() / q.days.max(1),
                    q.net(),
                    -q.reserve,
                )
            })
    }
}
