mod incidents;
use crate::catalog::*;
use crate::reputation::Reason;
use serde::{Deserialize, Serialize};

pub type Outcome = Result<String, String>;
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Person {
    pub name: usize,
    pub role: usize,
    pub level: i32,
    pub course: i32,
    #[serde(default)]
    pub career: crate::careers::Career,
}
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Api {
    pub kind: usize,
    pub score: i32,
    pub student: bool,
    #[serde(default)]
    pub arch: usize,
    pub compact: bool,
    pub price: usize,
    pub age: i32,
}
impl Api {
    pub fn load(&self) -> i32 {
        let base = Plan {
            kind: self.kind,
            arch: self.arch,
            ..Default::default()
        }
        .load(self.student);
        let need = [base + (base + 1) / 2, base, (base * 2 + 2) / 3][self.price];
        if self.compact { (need + 1) / 2 } else { need }
    }
    pub fn value(&self, g: &Game) -> i32 {
        self.value_curve(g)(g, 0)
    }
    /// Prices, hardware and serving settings stay fixed during a quote.
    /// Daily market demand and reputation still follow the projected lab.
    pub(crate) fn value_curve(&self, g: &Game) -> impl Fn(&Game, i32) -> i32 + use<> {
        let api = self.clone();
        let b = &BRIEFS[self.kind];
        let quality = (100 + (self.score - b.target) * 2).clamp(45, 130);
        let price = [94, 100, 83][self.price];
        let speed = g.speed_value(self);
        let bonus = g.client_bonus(self);
        let public = g.library.public(self.kind).is_some();
        move |g, offset| {
            let market = 100 + ((g.day / 8 + api.kind as i32 * 3) % 5 - 2) * 6;
            let freshness = api.freshness_at(g, offset);
            let gross = g.customer_spending(
                b.daily as f32 * (freshness * quality) as f32 / 10000.0 * (market * price) as f32
                    / 10000.0,
            ) as i32;
            let market = gross * g.service_market() / 100 * speed / 100;
            let market = market * (100 + bonus) / 100;
            if public { market * 85 / 100 } else { market }
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    pub kind: usize,
    pub curated: bool,
    pub deep: bool,
    #[serde(default)]
    pub arch: usize,
    #[serde(default)]
    pub recipe: usize,
}
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Run {
    #[serde(default)]
    pub helper: crate::development::Assistant,
    /// Only the first build runs the expensive foundation-scale study.
    /// Later contracts can start from a reference checkpoint.
    #[serde(default)]
    pub first_build: bool,
    #[serde(default)]
    pub staff: crate::work::Staff,
    /// Old projects sometimes lost required staff while already underway.
    /// Keep their original staffing rules only through this one release.
    #[serde(default)]
    pub legacy_crew: bool,
    /// Days contributed by each person over the entire project.
    #[serde(default)]
    pub practice_days: [u16; NAMES.len()],
    #[serde(default)]
    pub credited_days: [u16; NAMES.len()],
    pub plan: Plan,
    pub stage: usize,
    pub done: f32,
    pub quality: i32,
    #[serde(default)]
    pub assurance: i32,
    #[serde(default)]
    pub round: usize,
    #[serde(default)]
    pub revisions: Vec<(i32, i32)>,
    #[serde(default)]
    pub spent: i32,
    #[serde(default)]
    pub discount: i32,
    pub decision: bool,
    /// The final check can include extra work, depending on the intervention.
    #[serde(default)]
    pub funded: bool,
    pub post_review: bool,
    pub student: bool,
    pub audit: bool,
    pub due: i32,
    pub loss: Vec<(f32, f32)>,
}
impl Run {
    pub fn brief(&self) -> &'static Brief {
        &BRIEFS[self.plan.kind]
    }
    pub fn phase(&self) -> usize {
        self.brief().phases[self.stage]
    }
    pub fn work(&self) -> f32 {
        let b = self.brief();
        let size = (b.units as f32).sqrt();
        let weight = match self.phase() {
            0 => (1.5 + size) * if self.plan.curated { 1.4 } else { 1.0 },
            1..=3 => {
                b.units as f32
                    * match self.phase() {
                        2 if self.first_build => self.plan.foundation_work(),
                        2 => 7.5,
                        3 if b.phases.len() > 4 => 2.5,
                        _ => 4.0,
                    }
                    * if self.plan.deep { 1.55 } else { 1.0 }
                    * self.plan.design().work as f32
                    / 100.
            }
            4 if self.round > 0 => size * 0.8,
            4 => size * if self.student { 3.2 } else { 2.2 },
            5 if !self.audit => (1.8 + size) * self.check_work(),
            _ => 1.8 + size,
        };
        if self.audit {
            weight * 1.8
        } else {
            self.helper.work(
                self.phase(),
                self.plan.training().work(self.phase(), weight),
            )
        }
    }
    pub fn score(&self) -> i32 {
        self.quality.clamp(1, 99)
    }
    pub fn checkpoint_score(&self, student: bool) -> i32 {
        (self.quality - 3 * i32::from(student)).clamp(1, 99)
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Game {
    pub version: u32,
    #[serde(default)]
    pub development: crate::development::Development,
    #[serde(default)]
    pub company: crate::company::Company,
    /// 0 new, 1 guided, 2 dismissed, 3 completed.
    #[serde(default)]
    pub tutorial: u8,
    pub day: i32,
    pub cash: i32,
    pub rep: i32,
    #[serde(default)]
    pub standing: crate::reputation::Standing,
    pub office: usize,
    #[serde(default)]
    pub fitout: [bool; 4],
    #[serde(default)]
    pub layout: crate::layout::Layout,
    pub team: Vec<Person>,
    #[serde(default)]
    pub alumni: Vec<crate::careers::Alumnus>,
    #[serde(default)]
    pub assignments: crate::assignments::Assignments,
    pub rigs: Vec<usize>,
    #[serde(default)]
    pub infra: crate::infrastructure::Infrastructure,
    #[serde(default)]
    pub market: crate::market::Market,
    pub tech: [bool; TECH.len()],
    pub science: i32,
    pub run: Option<Run>,
    #[serde(default)]
    pub parallel: Vec<Run>,
    #[serde(default)]
    pub papers: crate::papers::Papers,
    /// Uncommitted staff draft is local to the project board.
    #[serde(skip)]
    pub selection: Option<crate::work::Staff>,
    pub apis: Vec<Api>,
    /// Deployment age accrued before Monitoring. Zero preserves the revenue
    /// of already monitored services in older saves.
    #[serde(default)]
    pub unmonitored_age: [i32; BRIEFS.len()],
    #[serde(default)]
    pub library: crate::community::Library,
    #[serde(default)]
    pub inference: [u8; BRIEFS.len()],
    #[serde(default)]
    pub streaks: [u8; BRIEFS.len()],
    pub shipped: [i32; BRIEFS.len()],
    pub best: [i32; BRIEFS.len()],
    /// Records a safety-qualified result independently from the raw best score.
    #[serde(default)]
    pub cleared: [bool; BRIEFS.len()],
    pub event: Option<usize>,
    pub next_event: i32,
    #[serde(default)]
    pub pending_event: Option<usize>,
    pub throttle: i32,
    pub tired: i32,
    pub seed: u32,
    pub debt: i32,
    pub log: Vec<String>,
    pub history: Vec<i32>,
    pub won: bool,
    pub priority: bool,
    pub records: Vec<(usize, i32, bool, i32)>,
    /// Channel flags in the same order as the compact release history.
    #[serde(default)]
    pub publications: Vec<bool>,
    #[serde(default)]
    pub reports: Vec<bool>,
    #[serde(default)]
    pub published: [bool; BRIEFS.len()],
    #[serde(default)]
    pub first: [bool; BRIEFS.len()],
    pub cycle: i32,
    pub deadline: i32,
    pub reliable_days: i32,
    pub wins: i32,
}
impl Default for Game {
    fn default() -> Self {
        Self {
            version: 4,
            development: Default::default(),
            company: Default::default(),
            tutorial: 0,
            day: 1,
            cash: 4200,
            rep: 20,
            standing: Default::default(),
            office: 0,
            fitout: [false; 4],
            layout: Default::default(),
            assignments: Default::default(),
            alumni: Vec::new(),
            team: vec![Person {
                name: 0,
                role: 0,
                level: 1,
                course: 0,
                career: Default::default(),
            }],
            rigs: vec![0],
            infra: Default::default(),
            market: Default::default(),
            tech: [false; TECH.len()],
            science: 0,
            run: None,
            parallel: Vec::new(),
            papers: Default::default(),
            selection: None,
            apis: vec![],
            unmonitored_age: [0; BRIEFS.len()],
            library: Default::default(),
            inference: [0; BRIEFS.len()],
            streaks: [0; BRIEFS.len()],
            shipped: [0; BRIEFS.len()],
            best: [0; BRIEFS.len()],
            cleared: [false; BRIEFS.len()],
            event: None,
            next_event: 16,
            pending_event: None,
            throttle: 0,
            tired: 0,
            seed: 1234,
            debt: 0,
            log: vec!["Day 1   Moved into the loft with one PC.".into()],
            history: vec![4200],
            won: false,
            priority: false,
            records: vec![],
            publications: vec![],
            reports: vec![],
            published: [false; BRIEFS.len()],
            first: [false; BRIEFS.len()],
            cycle: 0,
            deadline: 0,
            reliable_days: 0,
            wins: 0,
        }
    }
}
impl Game {
    pub fn note(&mut self, s: impl Into<String>) -> String {
        let s = s.into();
        self.log.insert(0, format!("Day {}   {}", self.day, s));
        self.log.truncate(50);
        s
    }
    pub fn count(&self) -> i32 {
        self.shipped.iter().sum()
    }
    pub fn skill(&self, role: usize) -> i32 {
        self.team_skill(crate::work::VALID_STAFF, role)
    }
    pub fn raw(&self) -> i32 {
        (0..self.rigs.len()).map(|s| self.machine_cu(s)).sum()
    }
    pub fn capacity(&self) -> i32 {
        self.capacity_with(self.skill(4), self.pilot_cu())
    }
    pub(crate) fn capacity_with(&self, systems: i32, bench: i32) -> i32 {
        let mut local = self.raw() * (100 + 8 * systems.min(8));
        if self.benefit_days(4) > 0 {
            local = local * 6 / 5;
        }
        (local / if self.throttle > 0 { 200 } else { 100 } - bench).max(1) + self.cloud()
    }
    pub fn load(&self) -> i32 {
        self.apis.iter().map(|a| self.api_load(a)).sum()
    }
    pub fn fitting(&self) -> bool {
        self.jobs().any(Run::fitting)
    }
    fn reserved_for_fit(&self) -> i32 {
        self.fit_reserve_with(None)
    }
    /// CU left for serving while the next model is fitting, assuming today's
    /// fleet, lease and training reservation. Capacity outside fitting differs.
    pub fn available_while_fitting(&self) -> i32 {
        self.capacity() - self.reserved_for_fit()
    }
    pub fn reserved(&self) -> i32 {
        if self.fitting() {
            self.reserved_for_fit()
        } else {
            0
        }
    }
    pub fn served(&self) -> i32 {
        (self.capacity() - self.reserved()).min(self.load())
    }
    pub fn training(&self) -> i32 {
        self.capacity() - self.served()
    }
    pub fn income(&self) -> i32 {
        let potential = self
            .apis
            .iter()
            .map(|a| i64::from(a.value(self)))
            .sum::<i64>();
        Self::collected(potential, self.capacity() - self.reserved(), self.load())
    }
    pub(crate) fn collected(potential: i64, available: i32, load: i32) -> i32 {
        (potential * i64::from(available.min(load)) / i64::from(load.max(1))) as i32
    }
    pub fn payroll(&self) -> i32 {
        self.team.iter().map(Person::salary).sum()
    }
    pub fn power_rate(&self, bill: i32) -> i32 {
        if self.fitout[1] { bill * 4 / 5 } else { bill }
    }
    pub fn power(&self) -> i32 {
        self.power_rate((0..self.rigs.len()).map(|s| self.machine_bill(s)).sum())
            + self.feed_service()
    }
    /// Daily cost of the outstanding loan or of drawing the current offer.
    pub fn bridge_interest(&self) -> i32 {
        self.credit_limit() / 100
    }
    pub fn interest_due(&self) -> i32 {
        if self.debt > 0 {
            self.bridge_interest()
        } else {
            0
        }
    }

    /// Five days is the usual review cushion. Long independent audits can
    /// consume more than this, even when the lab can pay the upfront fee.
    pub fn offer_bridge(&self) -> bool {
        let Some(r) = self.run.as_ref().filter(|_| self.debt == 0) else {
            return false;
        };
        let cushion = self.cash - 5 * self.expenses();
        if r.decision {
            cushion < r.review_cost()
                || self
                    .review_projection(true)
                    .is_some_and(|q| q.reserve > i64::from(self.cash))
        } else if let Some((q, _)) = self.audit_projection() {
            cushion < q.checks || q.reserve > i64::from(self.cash)
        } else {
            cushion < 0
        }
    }

    pub fn expenses(&self) -> i32 {
        self.payroll() + self.power() + RENT[self.office] + self.interest_due() + self.cloud_cost()
    }
    pub fn net(&self) -> i32 {
        self.income() - self.expenses()
    }
    pub fn pace(&self, r: &Run) -> f32 {
        self.pace_and_pressure(r).0
    }
    pub(crate) fn pace_and_pressure(&self, r: &Run) -> (f32, Option<crate::memory::GpuPool>) {
        let skill = |role| {
            if r.staff == 0 {
                self.skill(role)
            } else {
                self.team_skill(r.staff, role)
            }
        };
        let founder = skill(0) as f32;
        let base = 0.85 + 0.15 * founder;
        let mut pressure = None;
        let pace = match r.phase() {
            0 => base + 0.65 * skill(1).min(7) as f32,
            1..=3 => {
                let (speed, pool) = self.memory_timing(&r.plan, r.phase());
                pressure = Some(pool);
                self.fit_share(r).powf(0.92)
                    * (base + 0.16 * skill(2).min(8) as f32)
                    * (1.0 + self.library.fitting_bonus(r.plan.kind) as f32 / 100.)
                    * speed
                    * if self.tech[5] { 1.35 } else { 1.0 }
            }
            _ => base + 0.55 * skill(3).min(6) as f32 + 0.12 * skill(1).min(5) as f32,
        };
        let active_bonus = match r.phase() {
            1..=3 => self.benefit_days(2) > 0,
            5 => self.benefit_days(3) > 0,
            _ => false,
        };
        let pace =
            pace * if self.tired > 0 { 0.65 } else { 1.0 } * if active_bonus { 1.25 } else { 1.0 };
        (pace, pressure)
    }
    pub fn paused(&self) -> bool {
        self.cash < 0
            || self.pay_due().is_some()
            || self.event.is_some()
            || self
                .run
                .as_ref()
                .is_some_and(|r| r.decision || r.post_review || r.phase() == 6)
    }
    pub(crate) fn spend(&mut self, c: i32) -> Result<(), String> {
        if c > self.cash {
            return Err(format!("Need another ${} in cash.", c - self.cash));
        }
        self.cash -= c;
        Ok(())
    }
    pub(crate) fn draft(&self, p: Plan) -> Run {
        let quality = self.quality(p);
        Run {
            helper: self.development.helper,
            first_build: !self.won && !self.passed(p.kind),
            staff: self.planning_team(),
            legacy_crew: false,
            practice_days: [0; NAMES.len()],
            credited_days: [0; NAMES.len()],
            plan: p,
            stage: 0,
            done: 0.,
            quality,
            assurance: self.assurance(p),
            round: 0,
            revisions: vec![],
            spent: self.setup(p),
            discount: self.discount(p.kind),
            decision: false,
            funded: false,
            post_review: false,
            student: false,
            audit: false,
            due: self.due(p),
            loss: vec![(1., 1.)],
        }
    }
    /// The full model with all scheduled review cycles and mandatory audits.
    pub fn estimate(&self, p: Plan) -> i32 {
        self.forecast(p).days
    }
    /// Advisory only. Budget for paid reviews and any required audit.
    pub fn runway_warning(&self, p: Plan) -> Option<String> {
        self.forecast(p).runway_warning(self)
    }
    pub fn start(&mut self, p: Plan) -> Outcome {
        if self.paused() {
            return Err("Resolve the current decision first.".into());
        }
        if let Some(s) = self.lock(p.kind) {
            return Err(s);
        }
        if p.arch >= p.architectures().len() {
            return Err("Unknown architecture.".into());
        }
        if p.recipe >= p.recipes().len() {
            return Err("Choose a training method offered for this project.".into());
        }
        if !self.training_fit(&p).fits() {
            return Err(
                "Model exceeds GPU and staging memory. Open Model size to compare upgrades.".into(),
            );
        }
        let b = &BRIEFS[p.kind];
        self.spend(self.setup(p))?;
        let draft = self.draft(p);
        if let Some(prior) = self.run.replace(draft) {
            self.parallel.push(prior)
        }
        self.selection = None;
        Ok(self.note(format!("Started {} for {}.", b.title, b.client)))
    }
    pub fn post_train(&mut self, student: bool) -> Outcome {
        let Some(r) = &mut self.run else {
            return Err("No run.".into());
        };
        if !r.post_review {
            return Err("No checkpoint pending.".into());
        }
        r.post_review = false;
        r.student = student;
        r.quality = r.checkpoint_score(student);
        self.focus_decision();
        Ok(self.note(if student {
            "Distilling a smaller student model."
        } else {
            "Keeping the full model."
        }))
    }
    pub fn audit(&mut self) -> Outcome {
        let Some(r) = &self.run else {
            return Err("No run.".into());
        };
        if !self.tech[7] || !r.needs_or_benefits_from_audit() {
            return Err("Audit unavailable.".into());
        }
        self.spend(r.audit_cost())?;
        let r = self.run.as_mut().unwrap();
        r.begin_audit();
        self.focus_decision();
        Ok(self.note("Independent testing and fixes started."))
    }
    pub fn payout(&self, r: &Run) -> i32 {
        let b = r.brief();
        if b.safety > 0 && !r.passed() {
            // An unapproved study files a private report. No license revenue.
            return r.spent * 9 / 10;
        }
        let demand = self.license_demand(r.plan.kind, self.day).percent;
        let quality = if r.passed() {
            100 + (r.score() - b.target).min(15)
        } else {
            55
        };
        let deadline = if self.day <= r.due { 110 } else { 85 };
        let base = (b.fee as i64 * demand as i64 * quality as i64 * deadline / 1_000_000) as i32;
        if r.passed() {
            base + base * self.paper_bonus(r.plan.kind) / 100
        } else {
            base
        }
    }
    pub fn dismiss(&mut self, i: usize) -> Outcome {
        if i == 0 {
            return Err("The founder must stay.".into());
        }
        let name = self.team.get(i).ok_or("Choose a staff member.")?.name;
        if self.on_project(name) {
            return Err("Assigned to a project. Change the team or finish the work first.".into());
        }
        if self.assignment_days(i) > 0 {
            return Err("Finish or cancel the side project first.".into());
        }
        if self.team[i].course > 0 {
            return Err("Wait for them to return to the lab.".into());
        }
        let p = self.part_ways(i);
        self.assignments.courses[p.name] = 0;
        let prior = self.rep;
        self.change_reputation(Reason::Dismissed(p.name));
        Ok(self.note(format!(
            "{} left the team. Reputation {:+}.",
            NAMES[p.name],
            self.rep - prior
        )))
    }
    pub fn expand(&mut self) -> Outcome {
        if self.office == 2 {
            return Err("At maximum size.".into());
        }
        self.spend(MOVE[self.office])?;
        self.office += 1;
        Ok(self.note(format!("Moved into the {}.", OFFICES[self.office])))
    }
    pub fn finance(&mut self) -> Outcome {
        if self.debt > 0 {
            self.spend(self.debt)?;
            self.debt = 0;
            self.check_challenges(false);
            Ok(self.note("Repaid the bridge loan."))
        } else {
            self.debt = self.credit_limit();
            self.cash = self.cash.saturating_add(self.debt);
            Ok(self.note(format!(
                "Borrowed ${}. Interest costs ${} per day.",
                self.debt,
                self.interest_due()
            )))
        }
    }
    /// While these effects are active, staffing, speed or available CU
    /// can change before a project finishes or an API pays for itself.
    pub(crate) fn work_timers_active(&self) -> bool {
        self.tired > 0
            || self.throttle > 0
            || self.market.lease_days > 0
            || self.team.iter().any(|p| p.course > 0)
            || !self.papers.active.is_empty()
            || self.development.active.is_some()
            || self.assignments.active.is_some()
            || (1..=4).any(|role| self.benefit_days(role) > 0)
    }

    /// Update the next day's staffing and capacity after billing today's
    /// work. The project planner uses the same schedule on a private copy.
    pub(crate) fn advance_work_timers(&mut self) {
        self.throttle = (self.throttle - 1).max(0);
        self.tired = (self.tired - 1).max(0);
        self.advance_careers();
        self.advance_assignments();
        self.advance_papers();
        self.advance_pilot();
        if self.market.lease_days == 1 {
            self.note("Cloud rental expired.");
        }
        self.market.advance();
    }
    pub fn tick(&mut self) {
        if self.paused() {
            return;
        }
        self.advance_scheduled_day();
        self.contributions();
        self.history.push(self.cash);
        if self.history.len() > 60 {
            self.history.remove(0);
        }
        self.incidents();
    }

    /// Bill existing commitments and complete scheduled work. Forecasts
    /// can replay this part of the day without drawing a random event.
    pub(crate) fn advance_scheduled_day(&mut self) {
        self.development.cohort.get_or_insert(self.seed);
        let deltas = self.work_deltas();
        let net = self.net();
        self.cash = self.cash.saturating_add(net);
        let met_demand = self.served() == self.load();
        self.benchmark_day(met_demand);
        self.company.service_day(met_demand && self.apis.len() >= 4);
        if !met_demand {
            self.change_reputation(Reason::Unserved)
        }
        self.advance_service_calendar(1, met_demand);
        self.advance_runs(deltas);
        self.advance_work_timers();
    }
}
