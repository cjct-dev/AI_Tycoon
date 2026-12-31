//! Simultaneous training runs. A staff mask uses stable portrait IDs, so a
//! departure never transfers a job to the next row of the roster. The focus
//! only decides which report is shown. Every job consumes the same lab day.
use crate::{
    careers::MAX_PRACTICE_DAYS,
    catalog::{BRIEFS, NAMES, TECH},
    sim::{Game, Outcome, Plan, Run},
};

pub const MAX_RUNS: usize = 4;
/// The mask indexes the whole cast even though at most eight people are
/// employed. Never key a selection by a temporary index into the roster.
pub type Staff = u32;
pub const VALID_STAFF: Staff = (1 << NAMES.len()) - 1;

impl Run {
    pub fn awaiting_input(&self) -> bool {
        self.post_review || self.decision || self.phase() == 6
    }
    pub fn fitting(&self) -> bool {
        matches!(self.phase(), 1..=3) && !self.post_review
    }
    fn advance(&mut self, amount: f32) -> Option<String> {
        for (name, days) in self.practice_days.iter_mut().enumerate() {
            if self.staff & (1 << name) != 0 {
                *days = days.saturating_add(1).min(MAX_PRACTICE_DAYS);
            }
        }
        self.done += amount;
        if self.fitting() {
            let x = (self.done / self.work()).min(1.);
            let progress = match self.phase() {
                2 => 0.7 * x,
                3 if self.stage > 1 => 0.7 + 0.3 * x,
                _ => x,
            };
            // Uniform samples keep the teaching plot independent of GPU speed.
            // Training loss can keep falling after validation starts rising.
            let gap = self.plan.overfit_gap() as f32;
            let error = (100 - self.score()) as f32 * 0.006;
            for index in self.loss.len()..=(progress * 24.) as usize {
                let fraction = index as f32 / 24.;
                let train = (-3. * fraction).exp();
                let late = ((fraction - 0.57) / 0.43).max(0.);
                let validation = train + (1. - train) * error + gap * 0.075 * late * late;
                self.loss.push((train, validation));
            }
        }
        if self.done < self.work() {
            return None;
        }
        self.stage += 1;
        self.done = 0.;
        if self.phase() == 5 {
            self.decision = true
        }
        if self.phase() == 3 && self.stage > 1 {
            self.post_review = true
        }
        Some(format!(
            "{} entered {}.",
            self.brief().title,
            self.phase_name()
        ))
    }
}

impl Game {
    pub fn jobs(&self) -> impl Iterator<Item = &Run> {
        self.run.iter().chain(&self.parallel)
    }
    pub fn model_job(&self, name: usize) -> Option<usize> {
        self.jobs()
            .find(|r| r.staff == 0 || r.staff & (1 << name) != 0)
            .map(|r| r.plan.kind)
    }
    pub fn busy_label(&self, name: usize) -> Option<String> {
        let p = self.team.iter().find(|p| p.name == name)?;
        if p.course > 0 {
            return Some(p.away_label());
        }
        if p.requested_raise().is_some() {
            return Some("Pay review".into());
        }
        if let Some(k) = self.pilot_assignment(name) {
            return Some(format!("{} pilot", BRIEFS[k].title));
        }
        if let Some(k) = self.paper_assignment(name) {
            return Some(TECH[k].name.into());
        }
        if let Some(a) = self.assignments.active
            && a.person == name
        {
            return Some(crate::assignments::project(a.role)?.name.into());
        }
        self.model_job(name).map(|k| BRIEFS[k].title.into())
    }
    pub fn staff_busy(&self, name: usize) -> bool {
        self.committed(name)
            || self
                .team
                .iter()
                .any(|p| p.name == name && p.requested_raise().is_some())
    }
    pub(crate) fn on_project(&self, name: usize) -> bool {
        self.model_job(name).is_some()
            || self.pilot_assignment(name).is_some()
            || self.paper_assignment(name).is_some()
    }
    pub(crate) fn committed(&self, name: usize) -> bool {
        self.on_project(name)
            || self.assignments.active.is_some_and(|a| a.person == name)
            || self
                .team
                .iter()
                .find(|p| p.name == name)
                .is_none_or(|p| p.course > 0)
    }
    pub fn idle_staff(&self) -> Staff {
        self.team
            .iter()
            .filter(|p| !self.staff_busy(p.name))
            .fold(0, |mask, p| mask | (1 << p.name))
    }
    pub fn planning_team(&self) -> Staff {
        let idle = self.idle_staff();
        self.selection.map_or(idle, |mask| mask & idle)
    }
    pub fn team_skill(&self, staff: Staff, role: usize) -> i32 {
        self.team
            .iter()
            .filter(|p| {
                staff & (1 << p.name) != 0
                    && p.course == 0
                    && self.pilot_assignment(p.name).is_none()
                    && self.paper_assignment(p.name).is_none()
                    && self.assignments.active.is_none_or(|a| a.person != p.name)
            })
            .map(|p| p.rank(role))
            .sum()
    }
    pub fn project_skill(&self, role: usize) -> i32 {
        self.team_skill(self.planning_team(), role)
    }
    pub fn team_lock(&self, kind: usize, staff: Staff) -> Option<String> {
        let Some(b) = BRIEFS.get(kind) else {
            return Some("Unknown brief.".into());
        };
        let n = staff.count_ones() as usize;
        if n < b.people {
            return Some(format!("Assign {} staff", b.people));
        }
        for (s, need) in crate::careers::requirements(kind).into_iter().enumerate() {
            if need > 0 && self.team_skill(staff, s + 1) < need {
                return Some(format!(
                    "Need {} rank {} on team",
                    crate::careers::SKILLS[s + 1],
                    need
                ));
            }
        }
        None
    }

    pub fn roster(&self, staff: Staff) -> String {
        self.team
            .iter()
            .filter(|p| staff == 0 || staff & (1 << p.name) != 0)
            .map(|p| NAMES[p.name])
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Enumerate the at most 255 subsets. Check the actual mix of skill
    /// ranks, including secondaries. Never offer a smaller invalid squad.
    pub fn smallest_team(&self, plan: Plan, available: Staff) -> Option<Staff> {
        let b = BRIEFS.get(plan.kind)?;
        let mut best = None;
        let available = available & self.team.iter().fold(0, |mask, p| mask | 1 << p.name);
        let mut mask = available;
        while mask != 0 {
            if mask.count_ones() as usize >= b.people && self.team_lock(plan.kind, mask).is_none() {
                let quality = self.quality_with(plan, mask);
                let safety = if b.safety > 0 {
                    self.assurance_with(plan, mask)
                } else {
                    0
                };
                let speed = 2 * self.team_skill(mask, 0)
                    + 3 * self.team_skill(mask, 1)
                    + if b.units > 6 { 4 } else { 1 } * self.team_skill(mask, 2)
                    + 2 * self.team_skill(mask, 3);
                let key = (
                    std::cmp::Reverse(mask.count_ones()),
                    quality + safety,
                    quality,
                    speed,
                    mask,
                );
                best = Some(best.map_or(key, |prior| key.max(prior)));
            }
            mask = (mask - 1) & available;
        }
        best.map(|v| v.4)
    }
    /// Staff changes affect the unfinished share of the initial pass.
    /// Round each team's absolute contribution, so cycling between teams
    /// on a paused day cannot manufacture points. Review evidence is final.
    pub fn reassigned_scores(&self, run: &Run, new_staff: Staff) -> (i32, i32) {
        if run.round > 0 || run.audit || run.phase() >= 5 {
            return (run.quality, run.assurance);
        }
        let start = run.staff;
        let plan = run.plan;
        let stages = run
            .brief()
            .phases
            .iter()
            .position(|&p| p == 5)
            .unwrap_or(run.brief().phases.len() - 1)
            .max(1) as f32;
        let part = (1. - (run.stage as f32 + run.done / run.work()) / stages).clamp(0., 1.);
        let share = |value: i32| (value as f32 * part).round() as i32;
        let quality = run.quality + share(self.quality_with(plan, new_staff))
            - share(self.quality_with(plan, start));
        let assurance = run.assurance + share(self.assurance_with(plan, new_staff))
            - share(self.assurance_with(plan, start));
        (quality.clamp(1, 99), assurance.clamp(1, 99))
    }
    /// Retain the required team and oversight through evaluation.
    pub fn reassign(&mut self, kind: usize, staff: Staff) -> Outcome {
        let Some(r) = self.jobs().find(|j| j.plan.kind == kind) else {
            return Err("Select a running model.".into());
        };
        if r.awaiting_input() {
            return Err("Resolve this project's decision first.".into());
        }
        if staff & !(self.idle_staff() | r.staff) != 0 {
            return Err("This person is already assigned.".into());
        }
        if let Some(why) = self.team_lock(kind, staff) {
            return Err(why);
        }
        let changes = self.reassigned_scores(r, staff);
        let r = self
            .run
            .iter_mut()
            .chain(&mut self.parallel)
            .find(|r| r.plan.kind == kind)
            .unwrap();
        (r.quality, r.assurance) = changes;
        let earned = r.practice_days;
        let prior = r.credited_days;
        let removed = r.staff & !staff;
        for (name, &days) in earned.iter().enumerate() {
            if removed & (1 << name) != 0 {
                r.credited_days[name] = days;
            }
        }
        r.staff = staff;
        r.legacy_crew = false;
        self.credit_model(kind, removed, earned, prior);
        Ok(self.note(format!(
            "{} now has {} staff.",
            BRIEFS[kind].title,
            staff.count_ones()
        )))
    }
    pub(crate) fn credit_model(
        &mut self,
        kind: usize,
        staff: Staff,
        earned: [u16; NAMES.len()],
        prior: [u16; NAMES.len()],
    ) {
        for (name, days) in earned.into_iter().enumerate() {
            if days > 0 && staff & (1 << name) != 0 {
                self.practice_since(
                    1 << name,
                    crate::careers::practice_field(kind),
                    days,
                    prior[name],
                );
            }
        }
    }
    pub fn focus_run(&mut self, kind: usize) -> Outcome {
        if self.run.as_ref().is_some_and(|r| r.plan.kind == kind) {
            return Ok(BRIEFS[kind].title.into());
        }
        if self.run.as_ref().is_some_and(Run::awaiting_input) {
            return Err("Resolve the current decision first.".into());
        }
        let i = self
            .parallel
            .iter()
            .position(|job| job.plan.kind == kind)
            .ok_or("Choose an active project.")?;
        std::mem::swap(self.run.as_mut().unwrap(), &mut self.parallel[i]);
        Ok(format!("Inspecting {}.", BRIEFS[kind].title))
    }
    pub(crate) fn focus_decision(&mut self) {
        if self.run.is_none() && !self.parallel.is_empty() {
            self.run = Some(self.parallel.remove(0));
        }
        if self.run.as_ref().is_some_and(Run::awaiting_input) {
            return;
        }
        if let Some(i) = self.parallel.iter().position(Run::awaiting_input) {
            std::mem::swap(self.run.as_mut().unwrap(), &mut self.parallel[i]);
        }
    }

    /// Reserve service capacity as a lab, then share the remaining CU in
    /// proportion to each fitting job's baseline. No run gets the full
    /// capacity twice. Data preparation and evaluation need the staff only.
    pub fn fit_share(&self, run: &Run) -> f32 {
        if !run.fitting() {
            return 0.;
        }
        let own = run.brief().units as f32;
        let other = self
            .jobs()
            .filter(|r| r.plan.kind != run.plan.kind && r.fitting())
            .map(|r| r.brief().units)
            .sum::<i32>() as f32;
        let available = (self.capacity() - self.load()).max(self.fit_reserve_with(Some(run)));
        available as f32 * own / (own + other)
    }
    pub(crate) fn fit_reserve_with(&self, extra: Option<&Run>) -> i32 {
        let n = self
            .jobs()
            .filter(|r| r.fitting() && extra.is_none_or(|x| x.plan.kind != r.plan.kind))
            .count() as i32
            + i32::from(extra.is_some_and(|r| r.fitting()));
        let cap = self.capacity();
        let floor = if self.priority { (cap + 1) / 2 } else { 1 };
        n.max(floor).min(cap)
    }
    pub(crate) fn work_deltas(&self) -> [f32; MAX_RUNS] {
        let mut deltas = [0.; MAX_RUNS];
        for (j, r) in self.jobs().enumerate() {
            deltas[j] = self.pace(r)
        }
        deltas
    }
    /// A rival can publish on a new day, or a teammate can publish while
    /// another job is already waiting for a review or audit.
    pub fn refresh_review_discounts(&mut self) {
        let mut discounts = [0; MAX_RUNS];
        for (j, r) in self.jobs().enumerate() {
            discounts[j] = self.discount(r.plan.kind)
        }
        for (run, discount) in self.run.iter_mut().chain(&mut self.parallel).zip(discounts) {
            run.discount = discount;
        }
    }
    pub(crate) fn advance_runs(&mut self, deltas: [f32; MAX_RUNS]) {
        self.refresh_review_discounts();
        let mut messages = vec![];
        for (j, run) in self.run.iter_mut().chain(&mut self.parallel).enumerate() {
            if let Some(msg) = run.advance(deltas[j]) {
                messages.push(msg)
            }
        }
        for msg in messages {
            self.note(msg);
        }
        self.focus_decision();
    }
    /// Call only after validating the older save's roster and model IDs.
    /// V1–2 allowed a last-minute dismissal or training course mid-project.
    pub fn migrate_crew(&mut self) {
        let Some(r) = self.run.as_ref() else { return };
        if r.staff != 0 || !self.parallel.is_empty() {
            return;
        }
        let active = self
            .team
            .iter()
            .enumerate()
            .filter(|(i, p)| p.course == 0 && self.assignment_days(*i) == 0)
            .fold(0, |all, (_, p)| all | 1 << p.name);
        let legacy = self.team_lock(r.plan.kind, active).is_some();
        let r = self.run.as_mut().unwrap();
        if legacy {
            r.legacy_crew = true;
        } else {
            r.staff = active;
        }
    }
    pub fn valid_rosters(&self) -> bool {
        if self.parallel.len() >= MAX_RUNS || (!self.parallel.is_empty() && self.run.is_none()) {
            return false;
        }
        let mut names = 0;
        let mut seen = [false; BRIEFS.len()];
        let available = self
            .team
            .iter()
            .filter(|p| {
                p.name < NAMES.len()
                    && p.course == 0
                    && self.assignments.active.is_none_or(|a| a.person != p.name)
                    && self.pilot_assignment(p.name).is_none()
                    && self.paper_assignment(p.name).is_none()
            })
            .fold(0u32, |n, p| n | 1 << p.name);
        for r in self.jobs() {
            let k = r.plan.kind;
            if k >= BRIEFS.len() || seen[k] || names & r.staff != 0 || r.staff & !available != 0 {
                return false;
            }
            // Old single-run saves have no explicit staff assignment.
            if r.legacy_crew {
                if r.staff != 0 || !self.parallel.is_empty() {
                    return false;
                }
            } else if r.staff == 0 || self.team_lock(k, r.staff).is_some() {
                return false;
            }
            if r.practice_days.iter().enumerate().any(|(name, &days)| {
                days > MAX_PRACTICE_DAYS
                    || r.credited_days[name] > days
                    || days > r.credited_days[name] && r.staff & (1 << name) == 0
            }) {
                return false;
            }
            seen[k] = true;
            names |= r.staff;
        }
        self.parallel.iter().all(|r| !r.awaiting_input())
            || self.run.as_ref().is_some_and(Run::awaiting_input)
    }
}
