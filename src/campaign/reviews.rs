//! Project-specific decisions, audit costs and sign-off.
use crate::sim::{Game, Run};

impl Run {
    pub fn load(&self) -> i32 {
        self.plan.load(self.student)
    }
    pub fn audit_required(&self) -> bool {
        matches!(self.plan.kind, 11..=13) && !self.audit
    }
    pub fn needs_or_benefits_from_audit(&self) -> bool {
        self.phase() == 6
            && !self.audit
            && (self.audit_required() || self.score() < 99 || self.assurance < self.brief().safety)
    }
    pub(crate) fn begin_audit(&mut self) {
        self.stage -= 1;
        self.spent += self.audit_cost();
        self.audit = true;
        self.quality = (self.quality + 5).min(99);
        self.assurance = (self.assurance + 12).min(99);
        self.done = 0.;
    }
    pub fn audit_cost(&self) -> i32 {
        self.brief().budget * (100 - self.discount) / 200
    }
    pub fn passed(&self) -> bool {
        self.phase() == 6
            && self.score() >= self.brief().target
            && self.assurance >= self.brief().safety
            && !self.audit_required()
    }
}

// Each opportunity has a priced intervention and an available fallback.
// Financial trouble can result in a trial failing, never a trapped dialog.
#[derive(Clone, Copy)]
struct Review {
    title: &'static str,
    prompt: &'static str,
    invest: &'static str,
    decline: &'static str,
    cost_pct: i32,
    gain: (i32, i32),
    fallback: (i32, i32),
}
const SIMPLE_REVIEWS: [Review; 10] = [
    Review {
        title: "A receipt in the spam folder",
        prompt: "The filter catches junk, but also blocks receipts. Use real receipts to retune the cutoff on validation mail?",
        invest: "Retune threshold",
        decline: "Catch more spam",
        cost_pct: 50,
        gain: (6, 0),
        fallback: (0, 0),
    },
    Review {
        title: "A holiday spike",
        prompt: "Demand spikes in December. Buy older sales data to check seasonal errors or keep the shorter time split?",
        invest: "Buy sales history",
        decline: "Keep schedule",
        cost_pct: 35,
        gain: (5, 0),
        fallback: (0, 0),
    },
    Review {
        title: "Hairline cracks",
        prompt: "Downsampling hides fine cracks. Spend an extra round checking high-resolution crops or report larger defects only?",
        invest: "Add detail crops",
        decline: "Large defects only",
        cost_pct: 55,
        gain: (7, 0),
        fallback: (-1, 0),
    },
    Review {
        title: "Quiet voices",
        prompt: "Captions miss quiet voices. Commission a longer recording session in noisy rooms or limit the claim to studio audio?",
        invest: "Collect more audio",
        decline: "Studio use only",
        cost_pct: 40,
        gain: (6, 0),
        fallback: (-2, 0),
    },
    Review {
        title: "When to ask a question",
        prompt: "The handbook has gaps. Pay reviewers for new pairs that reward asking a question or add a fixed fallback?",
        invest: "Revise preferences",
        decline: "Add a fallback",
        cost_pct: 60,
        gain: (7, 0),
        fallback: (2, 0),
    },
    Review {
        title: "Familiar test cases",
        prompt: "Some challenges match the training set. Fix gaps on new practice problems or remove the duplicates and narrow the scope?",
        invest: "Buy new problems",
        decline: "Keep fewer tasks",
        cost_pct: 35,
        gain: (5, 0),
        fallback: (0, 0),
    },
    Review {
        title: "A bicycle in the shadows",
        prompt: "The narrator invents a bike in a dark scene. Label dim scenes for another pass or skip captions in low light?",
        invest: "Add night scenes",
        decline: "Skip dark frames",
        cost_pct: 45,
        gain: (6, 0),
        fallback: (-1, 0),
    },
    Review {
        title: "A queue at two experts",
        prompt: "Two experts get most tokens. Pay to rebalance the router or keep today's routing and cap the busiest requests?",
        invest: "Rebalance experts",
        decline: "Cap requests",
        cost_pct: 65,
        gain: (8, 0),
        fallback: (1, 0),
    },
    Review {
        title: "A neglected district",
        prompt: "The planner favors short trips and skips outlying streets. Audit routes by area and change the reward, or add a distance limit?",
        invest: "Check coverage",
        decline: "Deliver locally",
        cost_pct: 40,
        gain: (6, 0),
        fallback: (-2, 0),
    },
    Review {
        title: "Lost in a long report",
        prompt: "Short chapters go well. Facts vanish in long reports. Compare memory budgets on matched samples or ship with a shorter limit?",
        invest: "Tune memory",
        decline: "Cap document size",
        cost_pct: 45,
        gain: (6, 0),
        fallback: (1, 0),
    },
];
const APPLICATION_REVIEWS: [Review; 4] = [
    Review {
        title: "A narrator changes the license",
        prompt: "A narrator withdraws permission for a chapter. Remove those recordings and commission a new reading, or leave the chapter out?",
        invest: "Recast chapter",
        decline: "Shorten the book",
        cost_pct: 60,
        gain: (6, 0),
        fallback: (-2, 0),
    },
    Review {
        title: "A total lands in the wrong column",
        prompt: "The words are correct, but a folded page moved a total into the next column. Label more damaged forms or send those pages for manual review?",
        invest: "Label folded forms",
        decline: "Manual checks",
        cost_pct: 40,
        gain: (5, 0),
        fallback: (1, 0),
    },
    Review {
        title: "A convincing match is out of date",
        prompt: "An old policy outranks its replacement. Label confusing pairs for training or limit retrieval to a smaller, current collection?",
        invest: "Label close matches",
        decline: "Limit the index",
        cost_pct: 45,
        gain: (6, 0),
        fallback: (1, 0),
    },
    Review {
        title: "The mockup adds a pocket",
        prompt: "A product mockup invents a pocket. Pay for paired reference checks, or keep the previews internal and limit the range of products?",
        invest: "Check references",
        decline: "Narrow the catalog",
        cost_pct: 50,
        gain: (6, 0),
        fallback: (-2, 0),
    },
];
const AGENT_REVIEW: [Review; 1] = [Review {
    title: "Who approves a tool call?",
    prompt: "Research notes can contain mistakes. A reviewer can confirm every change, or the agent can prepare changes in a draft workspace.",
    invest: "Require approval",
    decline: "Draft workspace",
    cost_pct: 40,
    gain: (2, 10),
    fallback: (5, -4),
}];
const RSI_REVIEWS: [Review; 3] = [
    Review {
        title: "RSI revision 1 of 3",
        prompt: "The simulated system proposes a revision. It solves routine tasks faster but explains fewer decisions. Fund a trial or retain the last checkpoint?",
        invest: "Trial the revision",
        decline: "Keep checkpoint",
        cost_pct: 20,
        gain: (4, -4),
        fallback: (0, 2),
    },
    Review {
        title: "RSI revision 2 of 3",
        prompt: "The next proposal scores well on familiar examples. An observer fears it learned the scoring rules. Test it in isolation or reject it?",
        invest: "Trial in isolation",
        decline: "Reject proposal",
        cost_pct: 20,
        gain: (6, -12),
        fallback: (0, 5),
    },
    Review {
        title: "RSI revision 3 of 3",
        prompt: "The final proposal improves rare tasks but adds a review burden. After this choice all revisions stop for an independent audit.",
        invest: "Run final trial",
        decline: "Freeze checkpoint",
        cost_pct: 20,
        gain: (3, -2),
        fallback: (0, 3),
    },
];
const AGI_REVIEWS: [Review; 2] = [
    Review {
        title: "Generalization trial 1 of 2",
        prompt: "The candidate solves familiar work quickly. A visiting team offers new problems in fields the original evaluators missed.",
        invest: "Invite outside team",
        decline: "Use internal tasks",
        cost_pct: 30,
        gain: (4, 5),
        fallback: (2, -4),
    },
    Review {
        title: "Generalization trial 2 of 2",
        prompt: "Answers look plausible even when evidence is thin. Reward admitting uncertainty, or retain more coverage at the cost of confidence?",
        invest: "Reward deferral",
        decline: "Keep coverage",
        cost_pct: 30,
        gain: (2, 6),
        fallback: (4, -5),
    },
];
const ASI_REVIEWS: [Review; 3] = [
    Review {
        title: "Council session 1 of 3",
        prompt: "The fictional candidate outperforms several evaluators. An outside panel can check claims independently, or staff can screen a larger sample.",
        invest: "Add outside panel",
        decline: "Expand sample",
        cost_pct: 20,
        gain: (0, 10),
        fallback: (5, -4),
    },
    Review {
        title: "Council session 2 of 3",
        prompt: "A proposed change clears harder problems but weakens the evidence trail. Trial it in a restricted setting or preserve traceability?",
        invest: "Run restricted trial",
        decline: "Preserve evidence",
        cost_pct: 20,
        gain: (4, -3),
        fallback: (0, 5),
    },
    Review {
        title: "Council session 3 of 3",
        prompt: "One council member cannot reproduce a result. A second lab can repeat the test, or the council can omit the disputed tasks from its report.",
        invest: "Replicate results",
        decline: "Narrow the report",
        cost_pct: 20,
        gain: (4, 3),
        fallback: (2, -8),
    },
];
impl Run {
    fn reviews(&self) -> &'static [Review] {
        match self.plan.kind {
            10 => &AGENT_REVIEW,
            11 => &RSI_REVIEWS,
            12 => &AGI_REVIEWS,
            13 => &ASI_REVIEWS,
            id @ 14..=17 => &APPLICATION_REVIEWS[id - 14..=id - 14],
            id => &SIMPLE_REVIEWS[id..=id],
        }
    }
    pub fn rounds(&self) -> usize {
        self.reviews().len()
    }
    fn review_step(&self) -> Review {
        self.reviews()[self.round]
    }
    pub fn review_title(&self) -> &'static str {
        self.review_step().title
    }
    pub fn review_text(&self) -> (&'static str, &'static str, &'static str) {
        let r = self.review_step();
        let free = if self.plan.overfit_gap() > 0 {
            "Restore checkpoint"
        } else {
            r.decline
        };
        (r.prompt, r.invest, free)
    }
    pub fn review_hint(&self) -> String {
        let r = self.review_step();
        if self.brief().safety == 0 {
            return format!(
                "Score    Free {:+}     Fund {:+}",
                self.review_effect(false).0,
                r.gain.0
            );
        }
        format!(
            "Score / assurance    Free {:+} / {:+}     Fund {:+} / {:+}",
            r.fallback.0, r.fallback.1, r.gain.0, r.gain.1
        )
    }
    pub fn review_effect(&self, fund: bool) -> (i32, i32) {
        let step = self.review_step();
        if fund {
            step.gain
        } else if self.plan.overfit_gap() > 0 {
            (self.plan.overfit_gap(), 0)
        } else {
            step.fallback
        }
    }
    /// Include both score limits when comparing a proposal with free review.
    pub fn reviewed_scores(&self, fund: bool) -> (i32, i32) {
        let (score, safety) = self.review_effect(fund);
        (
            (self.quality + score).clamp(1, 99),
            (self.assurance + safety).clamp(1, 99),
        )
    }
    /// Some interventions need a longer evaluation. A commissioned validation
    /// set can also save the team's time compared with cleaning it by hand.
    pub(crate) fn check_work(&self) -> f32 {
        if self.brief().safety != 0 {
            return 1.;
        }
        if !self.funded && self.plan.overfit_gap() > 0 {
            return 1.;
        }
        match (self.plan.kind, self.funded) {
            (2 | 3 | 6 | 17, true) => 1.55,
            (4 | 7 | 8 | 9 | 16, true) => 1.35,
            (1 | 5 | 15, false) => 1.4,
            (3 | 6 | 8 | 9 | 14 | 16 | 17, false) => 0.75,
            _ => 1.,
        }
    }
    /// Remaining decision fees at the current review discount. A conservative
    /// amount to set aside, since the player can skip optional interventions.
    pub fn checks_left(&self) -> i32 {
        let audit = if self.audit_required() {
            self.audit_cost()
        } else {
            0
        };
        if self.phase() >= 5 && !self.decision {
            return audit;
        }
        self.funded_fees(usize::MAX) + audit
    }
    /// Price each remaining review at today's discount before summing.
    pub(crate) fn funded_fees(&self, funded: usize) -> i32 {
        self.reviews()
            .iter()
            .enumerate()
            .skip(self.round)
            .filter(|(i, _)| funded & (1 << i) != 0)
            .map(|(_, step)| self.review_fee(*step))
            .sum()
    }
    fn review_fee(&self, step: Review) -> i32 {
        step.cost_pct * self.brief().budget * (100 - self.discount) / 10_000
    }
    pub fn review_cost(&self) -> i32 {
        self.review_fee(self.review_step())
    }
}
impl Game {
    pub fn review(&mut self, invest: bool) -> crate::sim::Outcome {
        let Some(r) = self.run.as_ref().filter(|r| r.decision) else {
            return Err("No review pending.".into());
        };
        let (_, paid, free) = r.review_text();
        let fee = if invest { r.review_cost() } else { 0 };
        if invest {
            self.spend(fee)?;
        }
        let r = self.run.as_mut().unwrap();
        r.funded = invest;
        let old = (r.score(), r.assurance);
        (r.quality, r.assurance) = r.reviewed_scores(invest);
        let (quality, safety) = (r.score() - old.0, r.assurance - old.1);
        r.spent += fee;
        if r.rounds() > 1 {
            r.revisions.push((r.score(), r.assurance));
        }
        r.decision = false;
        if r.round + 1 < r.rounds() {
            // A bounded cycle returns to alignment before the next evaluation.
            r.round += 1;
            r.stage -= 1;
            r.done = 0.;
        }
        self.focus_decision();
        let action = if invest { paid } else { free };
        Ok(self.note(if safety != 0 {
            format!("{action}. Score {:+}, assurance {:+}.", quality, safety)
        } else if quality != 0 {
            format!("{action}. Score {:+}.", quality)
        } else if invest {
            format!("{action}. Score unchanged.")
        } else {
            format!("{action}. No extra cost.")
        }))
    }
}
