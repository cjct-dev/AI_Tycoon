//! Replay a proposed schedule on a private lab copy. Use live work rates,
//! traffic, staffing and deadlines, without generating random incidents.
use super::approval::ReviewPath;
use crate::benchmarks::MAX_AGE;
use crate::memory::GpuPool;
use crate::sim::{Game, Plan, Run};
use crate::work::MAX_RUNS;

/// Budget for keeping the full model, paying for each review and running
/// an audit if needed to pass. Trials quote the client's target, since evidence
/// decisions can change both measures and even prevent a public release.
#[derive(Debug, Default)]
pub struct Forecast {
    pub setup: i32,
    pub days: i32,
    pub fitting_days: i32,
    /// Fitting days sharing more resident state than the installed VRAM.
    pub swapping_days: i32,
    /// First day at the greatest combined residency while this job fits.
    pub peak_pool: Option<(i32, GpuPool)>,
    pub checks: i32,
    /// A trial that would otherwise fail can pass using this optional audit.
    /// Its fee and time are already included in the quote.
    pub rescue: Option<AuditRoute>,
    pub bills: i32,
    pub offer: i32,
    pub score: i32,
    pub can_pass: bool,
    pub reserve: i64,
    pub short_days: i32,
    /// Sales lost to unfilled requests, at each day's demand and reputation.
    /// Excludes the longer-term effect of missed service on future pricing.
    pub missed_sales: i64,
    balance: i64,
    // Peak and closing expenditure for each completed contract period.
    settlements: Vec<(i64, i64, crate::contracts::Settlement)>,
}

#[derive(Clone, Copy, Debug)]
pub struct AuditRoute {
    pub fee: i32,
    pub review: &'static str,
}

/// First possible approval with this crew and configuration, before serving
/// settings and traffic. Funded review indices start at bit zero.
#[derive(Clone, Copy, Debug)]
pub struct ServiceEstimate {
    pub day: i32,
    pub student: bool,
    pub funded: usize,
    pub audit: bool,
    pub reserve: i64,
}

impl Forecast {
    fn finish(mut self, lab: &Game, run: &Run) -> Self {
        self.include_settlements();
        self.can_pass = run.passed();
        self.score = run.score();
        self.offer = lab.payout(run) + lab.grant(run);
        self
    }

    /// Walk the uncompleted stages of a draft or live checkpoint. Keep
    /// student and review choices already made. Assume a full model and
    /// funded proposals for outstanding choices unless a contract route
    /// specifies how the model will be reviewed.
    fn remaining(&mut self, lab: &mut Game, run: &mut Run, path: Option<ReviewPath>) -> i32 {
        run.post_review = false;
        let sales_at = lab.projected_sales();
        let b = run.brief();
        let first = run.stage;
        let mut phase_days = 0;
        let reviewed = run.phase() == 5 && !run.decision;
        for stage in run.stage..b.phases.len() - 1 {
            run.stage = stage;
            if run.phase() == 5 && !reviewed {
                let next = run.round;
                for round in next..run.rounds() {
                    run.round = round;
                    if round > next {
                        // A new trial proposal needs another alignment phase.
                        run.stage -= 1;
                        self.phase(lab, run, &sales_at);
                        run.stage += 1;
                    }
                    run.discount = lab.discount(run.plan.kind);
                    run.funded = path.is_none_or(|p| p.funded & (1 << round) != 0);
                    if run.funded {
                        self.check(run.review_cost());
                    }
                }
            }
            self.phase(lab, run, &sales_at);
            if stage == first {
                phase_days = self.days;
            }
            run.done = 0.;
        }
        if run.audit_required() || path.is_some_and(|p| p.audit) {
            run.discount = lab.discount(run.plan.kind);
            let fee = run.audit_cost();
            self.check(fee);
            if let Some(p) = path.filter(|_| !run.audit_required()) {
                let (_, paid, free) = run.review_text();
                let review = if p.funded & (1 << run.round) == 0 {
                    free
                } else {
                    paid
                };
                self.rescue = Some(AuditRoute { fee, review });
            }
            run.audit = true;
            run.stage = b.phases.len() - 2;
            run.done = 0.;
            self.phase(lab, run, &sales_at);
        }
        phase_days
    }

    // Once a neighbouring model has finished fitting it can no longer
    // compete for CU. Its future review choices and proceeds are unknown.
    fn retain_competing_runs(lab: &mut Game, kind: usize) {
        let relevant = |r: &Run| r.plan.kind != kind && r.phase() <= 3;
        lab.parallel.retain(relevant);
        if lab.run.as_ref().is_some_and(|r| !relevant(r)) {
            lab.run = lab.parallel.pop();
        }
        for r in lab.run.iter_mut().chain(&mut lab.parallel) {
            // Keep the full checkpoint at post-training, as for the quote.
            r.post_review = false;
        }
    }

    fn competing_deltas(lab: &mut Game, run: &Run) -> [f32; MAX_RUNS] {
        // Include the draft in each neighbour's scheduling calculation,
        // then continue walking its own stages separately for the quote.
        let other = lab.jobs().count();
        lab.parallel.push(run.clone());
        let mut deltas = [0.; MAX_RUNS];
        for (slot, peer) in deltas.iter_mut().zip(lab.jobs().take(other)) {
            *slot = lab.pace(peer);
        }
        lab.parallel.pop();
        deltas
    }

    /// Existing services help with cash flow but are not license proceeds.
    pub fn net(&self) -> i32 {
        self.offer - self.setup - self.checks - self.bills
    }

    pub fn cash_gap(&self, lab: &Game) -> i32 {
        (self.reserve - i64::from(lab.cash)).clamp(0, i64::from(i32::MAX)) as i32
    }

    pub fn runway_warning(&self, lab: &Game) -> Option<String> {
        if lab.cash < self.setup {
            if lab.completed() == 0 {
                return Some(format!(
                    "Short ${} for setup. Try a cheaper plan or check bridge credit.",
                    self.setup - lab.cash
                ));
            }
            return Some(format!(
                "Short ${} for setup. Try an earlier job or bridge credit.",
                self.setup - lab.cash
            ));
        }
        let gap = self.cash_gap(lab);
        if gap > 0 {
            let expenses = if self.checks > 0 {
                "bills and reviews"
            } else {
                "bills"
            };
            Some(format!(
                "About ${gap} short for {expenses}. Check credit or API income."
            ))
        } else {
            None
        }
    }

    fn spend(&mut self, amount: i64) {
        self.balance += amount;
        self.reserve = self.reserve.max(self.balance);
    }

    fn check(&mut self, cost: i32) {
        self.checks += cost;
        self.spend(i64::from(cost));
    }

    // Work backwards because the fee depends on cash on hand at each
    // deadline. The minimum starting reserve must work even if the player
    // has more or less than that amount when they open the planner.
    fn include_settlements(&mut self) {
        while let Some((peak, spent, settlement)) = self.settlements.pop() {
            self.reserve = peak.max(spent + settlement.required_cash(self.reserve));
        }
    }

    fn bill(&mut self, lab: &mut Game, mut days: i32, sales: i32, met_demand: bool) {
        let expenses = lab.expenses();
        self.bills += expenses * days;
        let net_cost = i64::from(expenses - sales);
        while days > 0 {
            // Even an endpoint with no paying customers can still qualify
            // before its sixtieth day. Never batch over a settlement.
            let span = if !lab.won {
                days
            } else if days > 1 && lab.apis.iter().any(|api| api.age < MAX_AGE) {
                1
            } else {
                days.min((lab.deadline - lab.day).max(1))
            };
            if !met_demand {
                lab.rep = (lab.rep - span).max(0);
            }
            if let Some(settlement) = lab.advance_service_calendar(span, met_demand) {
                // The final bill and the settlement post together, before
                // the game checks whether the lab can continue.
                self.spend(net_cost * i64::from(span - 1));
                self.settlements
                    .push((self.reserve, self.balance + net_cost, settlement));
                self.reserve = 0;
                self.balance = 0;
            } else {
                self.spend(net_cost * i64::from(span));
            }
            days -= span;
        }
    }

    /// Account for work before expiries. When no temporary effects remain,
    /// even a distant, locked project can be priced a whole stage at a time.
    fn phase(&mut self, lab: &mut Game, run: &Run, sales_at: &impl Fn(&Game, i32) -> i64) {
        let fitting = matches!(run.phase(), 1..=3);
        let mut done = run.done;
        let work = run.work();
        let load = lab.load();
        while done < work {
            let (pace, pool) = lab.pace_and_pressure(run);
            let peers = lab.run.is_some();
            let changing = lab.work_timers_active();
            // Once traffic ages out, the deployment still consumes CU.
            let live = lab.apis.iter().any(|api| api.paying_days(lab) > 0);
            let days = if changing || live || peers {
                1
            } else {
                ((work - done) / pace).ceil() as i32
            };
            let deltas = peers.then(|| Self::competing_deltas(lab, run));
            if let Some(pool) = pool {
                self.fitting_days += days;
                if self
                    .peak_pool
                    .is_none_or(|(_, prior)| pool.requested() > prior.requested())
                {
                    self.peak_pool = Some((lab.day, pool));
                }
                if pool.fitting_percent() < 100 {
                    self.swapping_days += days;
                }
            }
            let available = if fitting || lab.fitting() {
                lab.capacity() - lab.fit_reserve_with(Some(run))
            } else {
                lab.capacity()
            };
            let potential = if live { sales_at(lab, self.days) } else { 0 };
            let sales = Game::collected(potential, available, load);
            self.bill(lab, days, sales, available >= load);
            if available < load {
                self.short_days += days;
                self.missed_sales += (potential - i64::from(sales)) * i64::from(days);
            }
            self.days += days;
            if !changing && !live && !peers {
                break;
            }
            done += pace;
            if let Some(deltas) = deltas {
                lab.advance_runs(deltas);
                Self::retain_competing_runs(lab, run.plan.kind);
            }
            if changing {
                lab.advance_work_timers();
                // Keep the current team. A course or study can trigger a
                // raise as soon as its author returns, after today's bill.
                if lab.pay_due().is_some() {
                    lab.match_all_offers()
                        .expect("the projected team has a pay request");
                }
            }
        }
    }
}

impl Game {
    /// Project every successful review path with the same staffing, GPU
    /// contention, changing prices and lease expiries as the license quote.
    /// A client may need distillation or an audit to reach its higher score.
    pub fn earliest_service(
        &self,
        plan: Plan,
        targets: crate::contracts::ContractTargets,
    ) -> Option<ServiceEstimate> {
        let mut fastest: Option<ServiceEstimate> = None;
        for student in [false, true] {
            let Some(required) = targets.for_model(student) else {
                continue;
            };
            let mut candidate = self.draft(plan);
            candidate.quality = candidate.checkpoint_score(student);
            candidate.student = student;
            for path in self.review_paths(&candidate, None, true, required) {
                let mut lab = self.clone();
                Forecast::retain_competing_runs(&mut lab, plan.kind);
                let mut quote = Forecast::default();
                quote.spend(i64::from(self.setup(plan)));
                quote.remaining(&mut lab, &mut candidate.clone(), Some(path));
                quote.include_settlements();
                if fastest.is_none_or(|old| (lab.day, quote.reserve) < (old.day, old.reserve)) {
                    fastest = Some(ServiceEstimate {
                        day: lab.day,
                        student,
                        funded: path.funded,
                        audit: path.audit,
                        reserve: quote.reserve,
                    });
                }
            }
        }
        fastest
    }

    // Both a funded review and a late audit still need the final test.
    fn final_check(&self, mut run: Run, mut quote: Forecast) -> Forecast {
        let mut lab = self.clone();
        Forecast::retain_competing_runs(&mut lab, run.plan.kind);
        quote.phase(&mut lab, &run, &self.projected_sales());
        run.stage += 1;
        quote.finish(&lab, &run)
    }

    /// Compare the remaining cash and time on the ordinary client's license.
    /// Use the selected checkpoint, not a new run. Exclude sunk spending,
    /// existing API income and unknown incidents from both net figures.
    pub fn review_projection(&self, fund: bool) -> Option<Forecast> {
        let mut run = self.run.as_ref()?.clone();
        if !run.decision || run.brief().safety > 0 {
            return None;
        }
        let mut quote = Forecast::default();
        if fund {
            quote.check(run.review_cost());
        }
        (run.quality, run.assurance) = run.reviewed_scores(fund);
        run.spent += quote.checks;
        run.funded = fund;
        run.decision = false;
        Some(self.final_check(run, quote))
    }

    /// Project the extra check from today's checkpoint, including payroll
    /// and any late penalty. Return the resulting assurance alongside the quote.
    pub fn audit_projection(&self) -> Option<(Forecast, i32)> {
        let mut run = self.run.as_ref()?.clone();
        if !self.tech[7] || !run.needs_or_benefits_from_audit() {
            return None;
        }
        let mut quote = Forecast::default();
        quote.check(run.audit_cost());
        run.begin_audit();
        let assurance = run.assurance;
        Some((self.final_check(run, quote), assurance))
    }

    /// Compare plans without spending cash, advancing the event generator
    /// or collecting future rewards. Prices use the actual review and payout
    /// rules on the projected date, including rival discounts and late fees.
    pub fn forecast(&self, plan: Plan) -> Forecast {
        let mut lab = self.clone();
        Forecast::retain_competing_runs(&mut lab, plan.kind);
        let mut run = self.draft(plan);
        let mut quote = Forecast {
            setup: self.setup(plan),
            ..Default::default()
        };
        quote.spend(i64::from(quote.setup));
        let b = run.brief();
        let can_approve = b.safety > 0 && self.can_reach(&run, None, false, b.target);
        // Use the normal full-review budget whenever possible. If only
        // an optional audit makes approval possible, quote an actual
        // passing route, including the chosen review fees and audit time.
        let rescue = if b.safety > 0 && !can_approve && !run.audit_required() && self.tech[7] {
            self.review_paths(&run, None, true, b.target)
                .min_by_key(|p| run.funded_fees(p.funded))
        } else {
            None
        };
        quote.remaining(&mut lab, &mut run, rescue);
        if b.safety == 0 {
            run.quality += run.review_effect(true).0;
        } else if can_approve || rescue.is_some() {
            run.quality = b.target;
            run.assurance = b.safety;
        } else {
            // No combination reaches both thresholds. The client pays only
            // for the private report, even on an otherwise perfect schedule.
            run.spent += quote.checks;
            run.assurance = 0;
        }
        run.stage = b.phases.len() - 1;
        quote.finish(&lab, &run)
    }
}

/// Effect on another client of starting a new project today. No new
/// incidents, retirements, discretionary audits or launches are assumed.
#[derive(Clone, Copy, Debug)]
pub struct Delay {
    pub kind: usize,
    pub before: i32,
    pub after: i32,
    pub due: i32,
}

impl Delay {
    pub fn misses_deadline(self) -> bool {
        self.before <= self.due && self.after > self.due
    }
}

/// Expected dates and peak GPU occupancy for a project already underway.
#[derive(Clone, Copy, Debug)]
pub struct Timing {
    pub finish: i32,
    pub phase_days: i32,
    pub swapping_days: i32,
    pub peak_pool: Option<(i32, GpuPool)>,
}

impl Game {
    /// Include changes to staff availability, leases and peer training.
    /// Starting new work or changing the release plan can move the date.
    pub fn timing(&self, run: &Run) -> Timing {
        self.schedule(run, None)
    }

    fn schedule(&self, run: &Run, extra: Option<Plan>) -> Timing {
        let mut lab = self.clone();
        // A paid forecast assumes the new team is reserved as proposed.
        if let Some(plan) = extra {
            lab.parallel.push(self.draft(plan));
        }
        Forecast::retain_competing_runs(&mut lab, run.plan.kind);
        let mut forecast = Forecast::default();
        let phase_days = forecast.remaining(&mut lab, &mut run.clone(), None);
        Timing {
            finish: lab.day,
            phase_days,
            swapping_days: forecast.swapping_days,
            peak_pool: forecast.peak_pool,
        }
    }

    /// The most consequential delay, prioritizing a newly missed deadline.
    /// Once a peer is done fitting, the two crews no longer compete for GPUs.
    pub fn project_delay(&self, plan: Plan) -> Option<Delay> {
        if self.run.is_none()
            || self.jobs().count() >= MAX_RUNS
            || self.jobs().any(|r| r.plan.kind == plan.kind)
        {
            return None;
        }
        self.jobs()
            .filter(|r| r.phase() <= 3)
            .filter_map(|r| {
                let before = self.timing(r).finish;
                let after = self.schedule(r, Some(plan)).finish;
                (after > before).then_some(Delay {
                    kind: r.plan.kind,
                    before,
                    after,
                    due: r.due,
                })
            })
            .max_by_key(|d| {
                (
                    d.misses_deadline(),
                    d.after - d.before,
                    std::cmp::Reverse(d.kind),
                )
            })
    }
}
