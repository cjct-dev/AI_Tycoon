//! Small experiments on separate development data precede an expensive run.
//! Points measure evidence for a fictional brief, not a real benchmark. The
//! final evaluation and independent audit never use the development split.
mod programs;
mod tools;

pub use programs::program;
pub use tools::Assistant;

use crate::{
    catalog::{BRIEFS, NAMES},
    sim::{Game, Outcome, Plan},
    work::Staff,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Task {
    Data,
    Architecture,
    Engineering,
    Evaluation,
    Replication,
}

#[derive(Clone, Copy, Debug)]
pub struct Method {
    pub name: &'static str,
    pub test: &'static str,
    /// Indicative contributions on the two axes of this particular contract.
    pub gains: [i32; 2],
    /// Percent of the nominal study size, shared by time and cloud cost.
    pub scale: i32,
    /// An experiment in the next study that tests a specific claim here.
    pub follow_up: Option<FollowUp>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FollowUp {
    pub method: usize,
    pub axis: usize,
    pub reason: &'static str,
}

impl FollowUp {
    pub const BONUS: i32 = 3;
}

#[derive(Debug)]
pub struct Study {
    pub question: &'static str,
    pub task: Task,
    pub role: usize,
    pub methods: [Method; 3],
    pub lesson: &'static str,
}

#[derive(Debug)]
pub struct Program {
    pub axes: [&'static str; 2],
    pub days: i32,
    pub studies: &'static [Study],
    /// Existing products can supply an extra test set. Never mandatory.
    pub transfer: usize,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Observation {
    pub kind: usize,
    pub step: usize,
    pub method: usize,
    pub gains: [i32; 2],
    pub days: i32,
    pub fee: i32,
    pub helper: Assistant,
    pub saved: i32,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Pilot {
    pub staff: Staff,
    pub left: i32,
    pub cu: i32,
    /// Holds the estimate until the experiment completes.
    pub result: Observation,
}

/// What the rest of the lab can use at today's staffing and power levels.
/// The bench can consume less than its nominal CU during a power incident.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PilotCapacity {
    pub systems_loss: i32,
    pub bench_loss: i32,
    pub remaining: i32,
}

/// A short-term budget up to the result or the next scheduled decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PilotProjection {
    pub days: i32,
    pub low_cash: i32,
    /// Today's CU served and income lost, if launching cuts into API sales.
    pub shortfall: Option<(i32, i32)>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Development {
    pub active: Option<Pilot>,
    pub helper: Assistant,
    pub rent: bool,
    pub notebook: Vec<Observation>,
    // A stable mix of customer priorities. Advancing time never rerolls a
    // difficult target. Keep this separate from the incident generator.
    pub cohort: Option<u32>,
}

#[derive(Clone, Copy, Debug)]
pub struct Progress {
    pub step: usize,
    pub achieved: [i32; 2],
    pub target: [i32; 2],
    pub design: Option<usize>,
    pub last: Option<Observation>,
}

impl Progress {
    fn record(&mut self, trial: Observation) {
        self.step += 1;
        self.achieved[0] += trial.gains[0];
        self.achieved[1] += trial.gains[1];
        if trial.study().task == Task::Architecture {
            self.design = Some(trial.method);
        }
        self.last = Some(trial);
    }

    pub fn follow_up(&self) -> Option<FollowUp> {
        let last = self.last?;
        last.study().methods[last.method].follow_up
    }

    // Quotes and save validation must agree even after the original team leaves.
    fn gains(&self, study: &Study, method: usize) -> [i32; 2] {
        let mut gains = study.methods[method].gains;
        if let Some(test) = self.follow_up().filter(|t| t.method == method) {
            gains[test.axis] += FollowUp::BONUS;
        }
        gains
    }

    fn retest_gains(&self, mut gains: [i32; 2]) -> [i32; 2] {
        // Re-test only the shortfall. Prevent farming excess points.
        for (i, gain) in gains.iter_mut().enumerate() {
            *gain = (*gain).min((self.target[i] - self.achieved[i]).max(0));
        }
        gains
    }

    pub fn passed(&self, p: &Program) -> bool {
        self.step >= p.studies.len() && (0..2).all(|i| self.achieved[i] >= self.target[i])
    }
    pub fn study(&self, p: &'static Program) -> &'static Study {
        p.studies.get(self.step).unwrap_or(&programs::RETEST)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Quote {
    pub gains: [i32; 2],
    pub days: i32,
    pub cost: i32,
    pub saved: i32,
    pub tool_cost: i32,
    pub cu: i32,
    pub specialist: bool,
    pub transfer: bool,
}

impl Game {
    pub fn pilot_assignment(&self, name: usize) -> Option<usize> {
        if name >= NAMES.len() {
            return None;
        }
        self.development
            .active
            .filter(|p| p.staff & (1 << name) != 0)
            .map(|p| p.result.kind)
    }

    fn customer_seed(&self, kind: usize) -> u32 {
        let x =
            self.development.cohort.unwrap_or(self.seed) ^ (kind as u32).wrapping_mul(0x85ebca6b);
        x.wrapping_mul(0x9e3779b9).rotate_left(11)
    }

    fn initial_progress(&self, kind: usize, p: &Program) -> Progress {
        let seed = self.customer_seed(kind);
        let n = p.studies.len() as i32;
        let stretch = (n + 1) / 2 + (seed % 3) as i32;
        let offset = if seed & 0x100 == 0 { -stretch } else { stretch };
        let base = n * 5
            + match kind {
                10 => 1,
                11 => 2,
                12 | 13 => 3,
                _ => 0,
            };
        Progress {
            step: 0,
            achieved: [0; 2],
            target: [base + offset, base - offset],
            design: None,
            last: None,
        }
    }

    pub fn progress(&self, kind: usize) -> Option<Progress> {
        let p = program(kind)?;
        let mut result = self.initial_progress(kind, p);
        for &trial in self.development.notebook.iter().filter(|r| r.kind == kind) {
            result.record(trial);
        }
        Some(result)
    }

    /// Repeat clients and post-campaign rotating contracts have reference
    /// procedures available. Earlier saves retain all signed-off designs.
    pub fn needs_program(&self, kind: usize) -> bool {
        !self.won
            && !self.passed(kind)
            && program(kind).is_some_and(|p| !self.progress(kind).unwrap().passed(p))
    }

    pub fn validated_design(&self, kind: usize) -> Option<usize> {
        let p = program(kind)?;
        let progress = self.progress(kind)?;
        progress.design.filter(|_| progress.passed(p))
    }

    pub fn program_ready(&self, kind: usize) -> bool {
        self.needs_program(kind)
            && self.missing_domain(kind).is_none()
            && self.requires(kind).is_none()
            && !self.jobs().any(|r| r.plan.kind == kind)
    }

    /// Put the best available specialist first, with a second seat for a
    /// colleague or an apprentice. Neither is borrowed from another job.
    pub fn pilot_team(&self, kind: usize) -> Staff {
        let Some(state) = self.progress(kind) else {
            return 0;
        };
        let role = state.study(program(kind).unwrap()).role;
        let free = self.idle_staff();
        let mut staff = 0;
        for _ in 0..2 {
            if let Some(p) = self
                .team
                .iter()
                .filter(|p| free & !staff & (1 << p.name) != 0)
                .max_by_key(|p| (p.rank(role), p.level, std::cmp::Reverse(p.name)))
            {
                staff |= 1 << p.name;
            }
        }
        staff
    }

    pub fn pilot_quote(&self, kind: usize, staff: Staff, method: usize) -> Option<Quote> {
        let p = program(kind)?;
        let state = self.progress(kind)?;
        let study = state.study(p);
        let trial = study.methods.get(method)?;
        let rank = self.team_skill(staff, study.role);
        let specialist = rank >= p.specialist_rank();
        let transfer = state.step == 0 && self.passed(p.transfer);
        let correcting = state.step >= p.studies.len();
        let gains = if correcting {
            state.retest_gains(trial.gains)
        } else {
            state
                .gains(study, method)
                .map(|g| g + i32::from(specialist) + i32::from(transfer))
        };
        let fraction = if correcting { 145 } else { 100 };
        let speed = 100 + 14 * i32::from(staff.count_ones() > 1) + rank.min(5) * 4;
        let base = ((p.days * trial.scale * fraction + speed * 100 - 1) / (speed * 100)).max(2);
        let helper = self.development.helper;
        let saved = helper.savings(study.task, base);
        let cu = if self.development.rent {
            0
        } else {
            pilot_units(kind)
        };
        let budget = i64::from(BRIEFS[kind].budget);
        let pct = if self.development.rent { 21 } else { 13 };
        let price = (budget * i64::from(trial.scale * fraction * pct) / 1_000_000) as i32;
        let tool_cost = helper.fee(price);
        Some(Quote {
            gains,
            days: base - saved,
            cost: price + tool_cost,
            saved,
            tool_cost,
            cu,
            specialist,
            transfer,
        })
    }

    pub fn pilot_lock(&self, kind: usize, staff: Staff, method: usize) -> Option<String> {
        if self.paused() {
            return Some("Resolve the current decision first.".into());
        }
        if let Some(active) = self.development.active {
            return Some(format!(
                "{} is using the test bench.",
                BRIEFS[active.result.kind].title
            ));
        }
        if !self.program_ready(kind) {
            return Some("Check the prerequisites on the project board.".into());
        }
        if !(1..=2).contains(&staff.count_ones()) || staff & !self.idle_staff() != 0 {
            return Some("Choose one or two available staff.".into());
        }
        let Some(quote) = self.pilot_quote(kind, staff, method) else {
            return Some("Choose an experiment.".into());
        };
        if quote.gains == [0, 0] {
            return Some("Re-test the metric that is below target.".into());
        }
        if quote.cu >= self.raw() {
            return Some(format!("Install {} CU or rent a bench.", quote.cu + 1));
        }
        if self.cash < quote.cost {
            return Some(format!("Need another ${} in cash.", quote.cost - self.cash));
        }
        None
    }

    /// Compare a proposed (idle) or running crew to the same lab without
    /// their pilot. Ignore neither the skill cap nor concurrent absences.
    pub fn pilot_capacity(&self, staff: Staff, cu: i32) -> PilotCapacity {
        let systems = self.team_skill(!staff, 4);
        let away: i32 = self
            .team
            .iter()
            .filter(|p| staff & (1 << p.name) != 0)
            .map(|p| p.rank(4))
            .sum();
        let staffed = self.capacity_with(systems + away, 0);
        let available = self.capacity_with(systems, 0);
        let remaining = self.capacity_with(systems, cu);
        PilotCapacity {
            systems_loss: staffed - available,
            bench_loss: available - remaining,
            remaining,
        }
    }

    /// Rented GPUs still borrow people from the lab. Price the new
    /// commitment after assigning those people, including lease expiry,
    /// parallel jobs and paydays. No unknown events or release fees.
    pub fn pilot_projection(
        &self,
        kind: usize,
        staff: Staff,
        method: usize,
    ) -> Option<PilotProjection> {
        let mut preview = self.clone();
        preview.start_pilot(kind, staff, method).ok()?;
        let served = preview.served();
        let shortfall =
            (served < self.served()).then(|| (served, self.income() - preview.income()));
        let mut low_cash = preview.cash;
        while preview.development.active.is_some() && !preview.paused() {
            preview.advance_scheduled_day();
            low_cash = low_cash.min(preview.cash);
        }
        Some(PilotProjection {
            days: preview.day - self.day,
            low_cash,
            shortfall,
        })
    }

    pub fn start_pilot(&mut self, kind: usize, staff: Staff, method: usize) -> Outcome {
        if let Some(reason) = self.pilot_lock(kind, staff, method) {
            return Err(reason);
        }
        let q = self.pilot_quote(kind, staff, method).unwrap();
        self.spend(q.cost)?;
        self.development.cohort.get_or_insert(self.seed);
        let step = self.progress(kind).unwrap().step;
        let result = Observation {
            kind,
            step,
            method,
            gains: q.gains,
            days: q.days,
            fee: q.cost,
            helper: self.development.helper,
            saved: q.saved,
        };
        self.development.active = Some(Pilot {
            staff,
            left: q.days,
            cu: q.cu,
            result,
        });
        Ok(self.note(format!(
            "{} pilot underway. Results in {} days.",
            BRIEFS[kind].title, q.days
        )))
    }

    fn measured_gains(&self, kind: usize, step: usize, expected: [i32; 2]) -> [i32; 2] {
        // Same held-out sample for each proposal. Only reveal it at the end.
        let noise = self.customer_seed(kind).rotate_left(5 * step as u32);
        [
            expected[0] + (noise % 3) as i32 - 1,
            expected[1] + (noise / 3 % 3) as i32 - 1,
        ]
    }

    pub(crate) fn advance_pilot(&mut self) {
        let Some(pilot) = self.development.active.as_mut() else {
            return;
        };
        pilot.left -= 1;
        if pilot.left > 0 {
            return;
        }
        let Pilot {
            staff, mut result, ..
        } = self.development.active.take().unwrap();
        let kind = result.kind;
        if result.step < program(kind).unwrap().studies.len() {
            result.gains = self.measured_gains(kind, result.step, result.gains);
        }
        self.development.notebook.push(result);
        let study = result.study();
        self.practice(staff, study.role, result.days as u16);
        let status = if self.needs_program(kind) {
            "Results ready"
        } else {
            "Cleared for training"
        };
        self.note(format!("{}   {status}.", BRIEFS[kind].title));
    }

    pub fn pilot_cu(&self) -> i32 {
        self.development.active.map_or(0, |p| p.cu)
    }

    /// Replay each notebook against its own target. Numeric bounds alone
    /// would permit endless re-tests, or another trial after sign-off.
    pub fn valid_development(&self) -> bool {
        let dev = &self.development;
        if !dev.helper.available(self)
            || dev.notebook.len() > 20 * BRIEFS.len()
            || (dev.cohort.is_none() && (!dev.notebook.is_empty() || dev.active.is_some()))
        {
            return false;
        }
        let mut history = [None; BRIEFS.len()];
        let trials = dev
            .notebook
            .iter()
            .map(|o| (o, false))
            .chain(dev.active.iter().map(|a| (&a.result, true)));
        for (&obs, active) in trials {
            let Some(p) = program(obs.kind) else {
                return false;
            };
            let state = history[obs.kind].get_or_insert_with(|| self.initial_progress(obs.kind, p));
            if state.passed(p)
                || obs.step != state.step
                || obs.method >= 3
                || !obs.helper.available(self)
                || !(1..=64).contains(&obs.days)
                || !(1..=140_000).contains(&obs.fee)
                || obs.gains == [0, 0]
            {
                return false;
            }
            let study = state.study(p);
            let proposal = state.gains(study, obs.method);
            let base_days = obs.days.saturating_add(obs.saved);
            if !(2..=64).contains(&base_days)
                || obs.saved != obs.helper.savings(study.task, base_days)
            {
                return false;
            }
            if obs.step >= p.studies.len() {
                if obs.gains != state.retest_gains(proposal) {
                    return false;
                }
            } else {
                // Team members can move on after a study. Only the possible
                // range of specialist and cross-project bonuses is durable.
                let max_bonus = 1 + i32::from(obs.step == 0 && self.passed(p.transfer));
                if !(0..=max_bonus).any(|bonus| {
                    let predicted = proposal.map(|v| v + bonus);
                    obs.gains
                        == if active {
                            predicted
                        } else {
                            self.measured_gains(obs.kind, obs.step, predicted)
                        }
                }) {
                    return false;
                }
            }
            state.record(obs);
        }
        if let Some(a) = dev.active {
            let kind = a.result.kind;
            let free = self
                .team
                .iter()
                .filter(|p| {
                    p.course == 0
                        && self.paper_assignment(p.name).is_none()
                        && self
                            .assignments
                            .active
                            .is_none_or(|job| job.person != p.name)
                        && self.model_job(p.name).is_none()
                })
                .fold(0, |mask, p| mask | 1 << p.name);
            if !(1..=a.result.days).contains(&a.left)
                || self.day <= a.result.days - a.left
                || !(1..=2).contains(&a.staff.count_ones())
                || a.staff & !free != 0
                || !self.program_ready(kind)
                || (a.cu != 0 && a.cu != pilot_units(kind))
                || a.cu >= self.raw()
            {
                return false;
            }
        }
        self.jobs().all(|run| {
            run.helper.available(self)
                && (!run.first_build
                    || program(run.plan.kind).is_none()
                    || self.validated_design(run.plan.kind).is_some())
        })
    }
}

impl Program {
    pub fn specialist_rank(&self) -> i32 {
        if self.days < 14 {
            2
        } else if self.days < 21 {
            3
        } else {
            4
        }
    }
}

pub fn pilot_units(kind: usize) -> i32 {
    BRIEFS.get(kind).map_or(0, |b| (b.units + 7) / 8)
}

impl Observation {
    pub fn study(&self) -> &'static Study {
        program(self.kind)
            .unwrap()
            .studies
            .get(self.step)
            .unwrap_or(&programs::RETEST)
    }
}

impl Study {
    pub fn method_name(&self, kind: usize, method: usize) -> &'static str {
        if self.task == Task::Architecture {
            Plan {
                kind,
                arch: method,
                ..Plan::default()
            }
            .design()
            .name
        } else {
            self.methods[method].name
        }
    }
}
