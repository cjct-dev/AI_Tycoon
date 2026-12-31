//! Explain the next useful change when a trial cannot clear review. Check
//! real review paths at today's staffing and hardware, without choosing how
//! the player responds to an individual review or buying anything.
use crate::{
    assignments::{LABEL_BONUS, PREFLIGHT_BONUS},
    catalog::BRIEFS,
    fitout::AUDIT_STATION_BONUS,
    sim::{Game, Plan, Run},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TrialAdvice {
    Draft(Plan),
    Labels,
    Preflight,
    Station,
    Skill(usize),
    Hardware,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ApprovalPaths {
    pub count: usize,
    pub total: usize,
    /// Cheapest successful branch, at current prices including the audit.
    pub fees: Option<i32>,
}

/// Apply only the changes relative to the actual draft. Previously earned
/// effects are already in the run, and label work needs a curated dataset.
fn prepared(mut run: Run, labels: bool, preflight: bool, station: bool) -> Run {
    if labels && run.plan.curated {
        run.quality = (run.quality + LABEL_BONUS).min(99);
    }
    run.assurance = (run.assurance
        + PREFLIGHT_BONUS * i32::from(preflight)
        + AUDIT_STATION_BONUS * i32::from(station))
    .min(99);
    run
}

#[derive(Clone, Copy)]
pub(super) struct ReviewPath {
    pub(super) funded: usize,
    pub(super) audit: bool,
}

impl Game {
    /// Evaluate at most eight paths. Use the live score caps, proposal
    /// effects and audit rules, assuming fees can be met and no incidents.
    /// Independent testing must already be available to promise an audit.
    pub(super) fn can_reach(
        &self,
        checkpoint: &Run,
        first: Option<bool>,
        optional_audit: bool,
        target: i32,
    ) -> bool {
        self.review_paths(checkpoint, first, optional_audit, target)
            .next()
            .is_some()
    }

    pub(super) fn review_paths<'a>(
        &'a self,
        checkpoint: &'a Run,
        first: Option<bool>,
        optional_audit: bool,
        target: i32,
    ) -> impl Iterator<Item = ReviewPath> + 'a {
        let release = checkpoint.brief().phases.len() - 1;
        let left = checkpoint.rounds() - checkpoint.round;
        (0..1 << left).filter_map(move |votes| {
            if first.is_some_and(|fund| fund != (votes & 1 != 0)) {
                return None;
            }
            let mut r = checkpoint.clone();
            for round in checkpoint.round..checkpoint.rounds() {
                r.round = round;
                let fund = votes & (1 << (round - checkpoint.round)) != 0;
                (r.quality, r.assurance) = r.reviewed_scores(fund);
            }
            let funded = votes << checkpoint.round;
            r.stage = release;
            if r.passed() && r.score() >= target {
                return Some(ReviewPath {
                    funded,
                    audit: false,
                });
            }
            if self.tech[7]
                && (r.audit_required() || optional_audit && r.needs_or_benefits_from_audit())
            {
                r.begin_audit();
                r.stage = release;
            }
            (r.passed() && r.score() >= target).then_some(ReviewPath {
                funded,
                audit: true,
            })
        })
    }

    /// Remaining paths for the full model and the student, respectively.
    pub fn distillation_outcomes(&self) -> Option<[bool; 2]> {
        self.checkpoint_outcomes(None)
    }

    /// Compare the same two choices against a service contract. Approval for
    /// a sale alone does not guarantee a model will meet a stricter target.
    pub fn checkpoint_outcomes(
        &self,
        targets: Option<crate::contracts::ContractTargets>,
    ) -> Option<[bool; 2]> {
        let r = self.run.as_ref().filter(|r| r.post_review)?;
        Some(self.model_options(r, targets))
    }

    /// Use the same paths and score caps before spending setup money.
    pub fn planned_service_options(
        &self,
        plan: Plan,
        targets: crate::contracts::ContractTargets,
    ) -> [bool; 2] {
        self.model_options(&self.draft(plan), Some(targets))
    }

    fn model_options(
        &self,
        r: &Run,
        targets: Option<crate::contracts::ContractTargets>,
    ) -> [bool; 2] {
        [false, true].map(|student| {
            let target = match targets {
                None => r.brief().target,
                Some(t) => match t.for_model(student) {
                    Some(n) => n,
                    None => return false,
                },
            };
            let mut candidate = r.clone();
            candidate.quality = r.checkpoint_score(student);
            candidate.student = student;
            self.can_reach(&candidate, None, true, target)
        })
    }

    /// Approval prospects if the current proposal is declined or funded.
    pub fn review_outcomes(&self) -> Option<[bool; 2]> {
        let r = self.run.as_ref().filter(|r| r.decision)?;
        self.review_for_score(r.brief().target)
    }

    /// Keep normal approval and a higher service score separate. A later
    /// optional audit only counts if the lab already has the capability.
    pub fn review_for_score(&self, release_score: i32) -> Option<[bool; 2]> {
        let r = self.run.as_ref().filter(|r| r.decision)?;
        Some([false, true].map(|fund| self.can_reach(r, Some(fund), true, release_score)))
    }

    fn approval_paths(
        &self,
        r: &Run,
        first: Option<bool>,
        optional_audit: bool,
        goal: i32,
    ) -> ApprovalPaths {
        let mut result = ApprovalPaths {
            total: 1 << (r.rounds() - r.round - usize::from(first.is_some())),
            ..ApprovalPaths::default()
        };
        for path in self.review_paths(r, first, optional_audit, goal) {
            let cost = r.funded_fees(path.funded) + if path.audit { r.audit_cost() } else { 0 };
            result.count += 1;
            result.fees = Some(result.fees.map_or(cost, |old| old.min(cost)));
        }
        result
    }

    /// Exclude today's choice, whose price is shown separately on the card.
    pub fn later_fees(&self, fund: bool, goal: i32) -> Option<i32> {
        let r = self.run.as_ref().filter(|r| r.decision)?;
        let paths = self.approval_paths(r, Some(fund), true, goal);
        paths
            .fees
            .map(|cost| cost - if fund { r.review_cost() } else { 0 })
    }

    /// Same choice tree as the launch check. Only the assumed preparations
    /// differ. A day spent on staffing could change deadlines and discounts.
    pub fn trial_paths(&self, draft: Plan, prepare: Option<usize>) -> ApprovalPaths {
        let active = |role| prepare == Some(role) && self.benefit_days(role) == 0;
        let r = prepared(self.draft(draft), active(1), active(3), false);
        let paths = self.approval_paths(&r, None, false, r.brief().target);
        // Advertise extra audit spending only when every ordinary path fails.
        if paths.count == 0 && self.tech[7] && !r.audit_required() && r.brief().safety > 0 {
            self.approval_paths(&r, None, true, r.brief().target)
        } else {
            paths
        }
    }

    /// Prefer a change to the draft over taking staff away or spending on
    /// facilities. Suggest the first missing preparation, then reassess once
    /// the team returns. At most 36 drafts, with eight possible review paths.
    pub fn trial_advice(&self, current: Plan) -> Option<TrialAdvice> {
        use TrialAdvice::*;
        let b = BRIEFS.get(current.kind)?;
        if b.safety == 0 || self.lock(current.kind).is_some() {
            return None;
        }
        let run = self.draft(current);
        if self.can_reach(&run, None, true, b.target) {
            return None;
        }
        let mut options = Vec::with_capacity(36);
        for arch in 0..current.architectures().len() {
            for recipe in 0..current.recipes().len() {
                for curated in [false, true] {
                    for deep in [false, true] {
                        let p = Plan {
                            arch,
                            recipe,
                            curated,
                            deep,
                            ..current
                        };
                        if self.training_fit(&p).fits() {
                            let edits = (arch != current.arch) as u8
                                + (recipe != current.recipe) as u8
                                + (curated != current.curated) as u8
                                + (deep != current.deep) as u8;
                            options.push(((edits, self.setup(p)), self.draft(p)));
                        }
                    }
                }
            }
        }
        options.sort_by_key(|(key, _)| *key);
        // Prefer temporary benefits. An audit station comes last because
        // it also requires a free room in the player's office.
        for station in [false, true] {
            if station && self.fitout[3] {
                break;
            }
            for (labels, safety) in [(false, false), (true, false), (false, true), (true, true)] {
                if (labels && self.benefit_days(1) > 0) || (safety && self.benefit_days(3) > 0) {
                    continue;
                }
                for (_, base) in &options {
                    if labels && !base.plan.curated {
                        continue;
                    }
                    let candidate = prepared(base.clone(), labels, safety, station);
                    if !self.can_reach(&candidate, None, true, b.target) {
                        continue;
                    }
                    return Some(if station {
                        Station
                    } else if labels {
                        Labels
                    } else if safety {
                        Preflight
                    } else {
                        Draft(base.plan)
                    });
                }
            }
        }
        // These caps match the greatest contribution each discipline can
        // make to either quality or assurance.
        for (role, cap) in [4, 5, 6, 6, 4].into_iter().enumerate() {
            if self.project_skill(role) < cap {
                return Some(Skill(role));
            }
        }
        Some(Hardware)
    }
}
