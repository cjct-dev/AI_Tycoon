//! After ASI, each 60-day commission asks for a live service and a particular
//! operating policy. Derive the offer from the settled record so that saving,
//! opening a panel or resolving a random incident cannot reroll it.
use crate::{
    catalog::BRIEFS,
    reputation::Reason,
    serving::{COMPACTION_PENALTY, PRICE_NAMES, any_configuration},
    sim::{Api, Game, Plan},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Requirement {
    Standard,
    Budget,
    Student,
    CompactStudent,
    Design(usize),
    Partner(usize),
    SpareCapacity,
    LoadLimit(i32),
    /// Meet both live benchmark speeds, optionally within an endpoint CU cap.
    Performance(Option<i32>),
}

/// Share of list price paid before score and delivery adjustments.
/// The usual rate declines with lifetime sales. In the mature market
/// frequent editions compete with the previous approved release too.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LicenseDemand {
    pub percent: i32,
    pub usual: i32,
    pub recovers: Option<i32>,
}

/// Minimum release scores before any 8-bit conversion. A missing score
/// means no choice of pricing or switches can qualify that model. The lab
/// must still learn the methods, fit the GPU budget and run the service.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContractTargets {
    pub full: Option<i32>,
    pub student: Option<i32>,
}
impl ContractTargets {
    pub fn for_model(self, student: bool) -> Option<i32> {
        if student { self.student } else { self.full }
    }
}

struct Contract {
    name: &'static str,
    kind: usize,
    score: i32,
    days: i32,
    term: Requirement,
    award: i32,
}

#[derive(Debug)]
pub(crate) enum Settlement {
    Award(i32),
    Missed { cap: i32 },
}

impl Settlement {
    /// Cash needed just before settlement to leave `after` on hand.
    pub(crate) fn required_cash(&self, after: i64) -> i64 {
        match *self {
            Self::Award(award) => after - i64::from(award),
            // The lab keeps x - floor(x / 10). Nine dollars need no
            // buffer, ten need one extra dollar, and so on up to the cap.
            Self::Missed { cap } => after + ((after - 1) / 9).min(i64::from(cap)),
        }
    }
}

enum Shortfall {
    Missing(usize),
    Stale(usize),
    Quality(usize, i32),
    Policy,
    PerformanceMiss(crate::serving::InferenceStats),
    Capacity,
}

impl Contract {
    fn condition(&self) -> String {
        use Requirement::*;
        match self.term {
            Standard => "Any design or price is eligible".into(),
            Budget => "Use Budget pricing".into(),
            Student => "Host a distilled student".into(),
            CompactStudent => "Host a compact student".into(),
            Design(arch) => {
                let plan = Plan {
                    kind: self.kind,
                    arch,
                    ..Plan::default()
                };
                format!("Use {}", plan.design().name)
            }
            Partner(other) => format!(
                "Also host fresh {} at {}+",
                BRIEFS[other].title, BRIEFS[other].target
            ),
            SpareCapacity => "Keep capacity at 2x total load or more".into(),
            LoadLimit(limit) => format!("Use at most {limit} CU for this API"),
            Performance(limit) => {
                let b = crate::benchmarks::benchmark(self.kind);
                let cap = limit.map_or_else(String::new, |n| format!(" / {n} CU max"));
                format!("{}+ tokens/s / {} ms max{cap}", b.throughput, b.latency)
            }
        }
    }

    fn config_possible(&self, api: &Api) -> bool {
        use Requirement::*;
        if api.score < self.score {
            return false;
        }
        match self.term {
            Performance(limit) => {
                let target = crate::benchmarks::benchmark(api.kind);
                any_configuration(api, |s| {
                    target.fast_enough(s) && limit.is_none_or(|max| s.load <= max)
                })
            }
            LoadLimit(max) => any_configuration(api, |s| s.load <= max),
            Design(arch) => api.arch == arch,
            Student => api.student,
            CompactStudent => api.student && api.compact,
            Budget => api.price == 0,
            Standard | Partner(_) | SpareCapacity => true,
        }
    }

    fn release_target(&self, plan: Plan, student: bool) -> Option<i32> {
        if student && !BRIEFS[self.kind].phases.contains(&2) {
            return None;
        }
        for compact in [false, true] {
            let needed = self.score + i32::from(compact) * COMPACTION_PENALTY;
            if needed > 99 {
                break;
            }
            if (0..PRICE_NAMES.len()).any(|price| {
                self.config_possible(&Api {
                    kind: self.kind,
                    score: self.score,
                    arch: plan.arch,
                    student,
                    compact,
                    price,
                    age: 0,
                })
            }) {
                return Some(needed);
            }
        }
        None
    }

    fn check(&self, g: &Game) -> Result<(), Shortfall> {
        use Requirement::*;
        use Shortfall::*;
        // The measurement is for the day about to be billed. A new deployment
        // starts at age 0 and contributes at most sixty complete service days.
        let endpoint = |kind: usize, target: i32| {
            let api = g
                .apis
                .iter()
                .find(|a| a.kind == kind)
                .ok_or(Missing(kind))?;
            if api.age >= crate::benchmarks::MAX_AGE {
                return Err(Stale(kind));
            }
            if api.score < target {
                return Err(Quality(kind, target));
            }
            Ok(api)
        };
        let api = endpoint(self.kind, self.score)?;
        let complies = match self.term {
            Standard => true,
            Budget => api.price == 0,
            Student => api.student,
            CompactStudent => api.student && api.compact,
            Design(id) => api.arch == id,
            Partner(other) => {
                endpoint(other, BRIEFS[other].target)?;
                true
            }
            SpareCapacity => g.capacity() >= 2 * g.load(),
            LoadLimit(limit) => g.api_load(api) <= limit,
            Performance(limit) => {
                // Use today's deployed settings and memory placement. A badge
                // earned by an older deployment cannot qualify this one.
                let stats = g.measure_for(api, g.inference[self.kind]);
                if limit.is_some_and(|max| stats.load > max)
                    || !crate::benchmarks::benchmark(self.kind).fast_enough(stats)
                {
                    return Err(PerformanceMiss(stats));
                }
                true
            }
        };
        if !complies {
            return Err(Policy);
        }
        if g.served() < g.load() {
            return Err(Capacity);
        }
        Ok(())
    }
}

impl Game {
    /// Price the delivery date shown on the board, including if training
    /// will finish after a quiet market has already recovered.
    pub fn license_demand(&self, kind: usize, day: i32) -> LicenseDemand {
        let delivered = self.shipped[kind];
        let usual = 100 - 8 * delivered.min(7);
        let mut quote = LicenseDemand {
            percent: usual,
            usual,
            recovers: None,
        };
        // Frontier clients already buy these editions before ASI. Waiting
        // to launch the final project should not preserve unlimited demand.
        let frontier = crate::community::family(kind) == 3;
        if (frontier || self.won)
            && delivered >= 3
            && let Some(previous) = self.library.latest(kind)
        {
            let elapsed = day - previous.day;
            if elapsed < 60 {
                quote.percent = usual * elapsed.max(6) / 60;
                quote.recovers = Some(previous.day + 60);
            }
        }
        quote
    }

    /// New competitors gradually lower API prices after the final milestone.
    /// The fixed floor leaves productive deployments worth maintaining.
    pub fn service_market(&self) -> i32 {
        if self.won {
            100 - 5 * self.cycle.clamp(0, 12)
        } else {
            100
        }
    }
    pub fn service_market_next(&self) -> i32 {
        if self.won {
            (self.service_market() - 5).max(40)
        } else {
            100
        }
    }
    pub fn service_medal(&self) -> &'static str {
        match self.wins {
            36.. => "Gold",
            24.. => "Silver",
            12.. => "Bronze",
            _ => "",
        }
    }
    pub fn service_goal(&self) -> i32 {
        match self.wins {
            0..12 => 12,
            12..24 => 24,
            _ => 36,
        }
    }
    fn endowment(&self) -> i32 {
        match self.wins {
            11 => 100_000,
            23 => 250_000,
            35 => 500_000,
            _ => 0,
        }
    }
    fn contract(&self) -> Contract {
        use Requirement::*;
        // Each block visits every client once. Strides coprime to 12 shuffle
        // their order. Returning clients also bring a different model brief.
        let cycle = self.cycle.max(0) as usize;
        let season = cycle / 12;
        let variant = season % 3;
        let stride = [1, 5, 7, 11][season % 4];
        let client = (cycle % 12 * stride + 3 * season) % 12;
        let (name, kind, term, score, days, fund) = match client {
            0 => ("Open tools fund", [5, 4, 6][variant], Standard, 90, 12, 50),
            1 => ("Rural access", [8, 15, 3][variant], Budget, 91, 14, 50),
            2 => ("Pocket assistant", [4, 5, 17][variant], Student, 92, 15, 55),
            3 => ("Lean computing", [9, 7, 16][variant], Design(1), 92, 15, 45),
            4 => (
                "Accessible media",
                [6, 14, 9][variant],
                Partner(3),
                93,
                14,
                70,
            ),
            5 => (
                "Peak season",
                [10, 9, 7][variant],
                SpareCapacity,
                94,
                16,
                55,
            ),
            6 => (
                "Offline classroom",
                [7, 5, 6][variant],
                CompactStudent,
                91,
                16,
                60,
            ),
            7 => ("Wider context", [3, 9, 4][variant], Design(2), 95, 17, 55),
            8 => ("Supply network", [2, 8, 5][variant], Partner(1), 94, 14, 70),
            9 => {
                let kind = [6, 9, 5][variant];
                // An endpoint load limit remains attainable even in a lab
                // with no small machines left. Several designs can qualify.
                (
                    "Small devices",
                    kind,
                    LoadLimit((BRIEFS[kind].load + 3) / 4),
                    91,
                    16,
                    65,
                )
            }
            10 => (
                "Independent checks",
                [10, 11, 10][variant],
                Design(1),
                94,
                16,
                70,
            ),
            _ => (
                "Evaluation prize",
                [11, 12, 11][variant],
                Standard,
                96,
                13,
                80,
            ),
        };
        let level = (self.wins / 3).clamp(0, 4);
        // Compact deployments lose four points from a maximum score of 99.
        let ceiling = if matches!(term, CompactStudent | LoadLimit(_)) {
            95
        } else {
            98
        };
        let score = (score + level).max(BRIEFS[kind].target).min(ceiling);
        // After bronze, reuse the familiar latency and throughput targets.
        // Small devices keeps its original CU cap and compact score ceiling.
        let term = match (term, self.wins) {
            (SpareCapacity, 12..) => Performance(None),
            (LoadLimit(limit), 12..) => Performance(Some(limit)),
            _ => term,
        };
        // A captioner can be deployed in days. Clients can reasonably expect
        // more uptime than for a multi-round, independently audited trial.
        let extra = match (kind, term) {
            (11..=13, _) => 1,
            (_, Partner(_)) => 3,
            (1..=5 | 8 | 14..=16, _) => 6,
            _ => 4,
        };
        let days = days + extra * level;
        // Price against the project's standard budget. Buying excess hardware
        // or taking on debt just before settlement cannot inflate the award.
        let budget = (BRIEFS[kind].budget + 999) / 1_000;
        let award = (fund + 2 * budget + 5 * level) * 1_000;
        Contract {
            name,
            kind,
            score,
            days,
            term,
            award,
        }
    }

    pub fn challenge(&self) -> (usize, i32, i32) {
        let c = self.contract();
        (c.kind, c.score, c.days)
    }
    /// Only show contract-specific guidance when planning the active brief.
    pub fn contract_targets(&self, plan: Plan) -> Option<ContractTargets> {
        if !self.pursuing_contract() {
            return None;
        }
        let contract = self.contract();
        (plan.kind == contract.kind).then(|| ContractTargets {
            full: contract.release_target(plan, false),
            student: contract.release_target(plan, true),
        })
    }
    pub fn contract_name(&self) -> &'static str {
        self.contract().name
    }
    pub fn contract_requirement(&self) -> Requirement {
        self.contract().term
    }
    pub fn contract_condition(&self) -> String {
        self.contract().condition()
    }
    /// Only rule out a design if it misses even with every applicable
    /// switch and enough memory. Real hardware, papers and traffic can
    /// make additional setups unreachable in the current lab.
    pub fn performance_barrier(&self, api: &crate::sim::Api) -> Option<String> {
        let contract = self.contract();
        let Requirement::Performance(cap) = contract.term else {
            return None;
        };
        if !self.pursuing_contract() || contract.kind != api.kind {
            return None;
        }
        let possible = |api: &Api| contract.config_possible(api);
        if possible(api) {
            return None;
        }
        // Preserve the customer's tier when changing precision is enough.
        // Budget pricing adds traffic and can overwhelm a smaller server.
        let price = |api: &Api| {
            (0..PRICE_NAMES.len()).rev().find(|&price| {
                price != api.price
                    && possible(&Api {
                        price,
                        ..api.clone()
                    })
            })
        };
        if let Some(n) = price(api) {
            return Some(format!(
                "Switches alone fall short. Try {} pricing and tune again.",
                PRICE_NAMES[n]
            ));
        }
        let mut other = api.clone();
        other.compact = !api.compact;
        other.score += if other.compact {
            -COMPACTION_PENALTY
        } else {
            COMPACTION_PENALTY
        };
        let format = if other.compact {
            "8-bit"
        } else {
            "full precision"
        };
        if possible(&other) {
            return Some(format!(
                "Try {format} at the current price, then tune for speed."
            ));
        }
        if let Some(n) = price(&other) {
            return Some(format!(
                "Try {format} at {} pricing, then tune for speed.",
                PRICE_NAMES[n]
            ));
        }
        if api.score < contract.score {
            return None;
        }
        let base = Plan {
            kind: api.kind,
            ..Default::default()
        }
        .design()
        .name;
        if cap.is_some() {
            Some(format!(
                "Retrain a {base} student. Aim for 99 before going 8-bit."
            ))
        } else {
            Some(format!(
                "This design misses the speed targets. Retrain with {base} or distill."
            ))
        }
    }

    pub fn contract_award(&self) -> i32 {
        self.contract().award + self.endowment()
    }

    /// The quoted maximum. Never collect more than a tenth of cash on hand.
    pub fn contract_penalty(&self) -> i32 {
        self.contract().award / 4
    }
    pub fn contract_ready(&self) -> bool {
        self.contract().check(self).is_ok()
    }
    pub fn contract_secured(&self) -> bool {
        self.won && self.reliable_days >= self.contract().days
    }
    /// The final day before settlement can still add one qualifying day.
    pub fn contract_out_of_time(&self) -> bool {
        self.won && self.deadline - self.day < self.contract().days - self.reliable_days
    }
    pub fn pursuing_contract(&self) -> bool {
        self.won && !self.contract_secured() && !self.contract_out_of_time()
    }
    /// A paired order can require a second service. Send the player to the
    /// failing endpoint while keeping the main brief as the contract identity.
    pub fn contract_project(&self) -> usize {
        let c = self.contract();
        match c.check(self) {
            Err(Shortfall::Missing(id) | Shortfall::Stale(id) | Shortfall::Quality(id, _)) => id,
            _ => c.kind,
        }
    }
    pub fn contract_status(&self) -> String {
        let c = self.contract();
        if self.contract_secured() {
            return "Target secured".into();
        }
        if self.contract_out_of_time() {
            return "Too few days left".into();
        }
        match c.check(self) {
            Ok(()) => "Qualifying today".into(),
            Err(Shortfall::Missing(id)) => format!("Host {}", BRIEFS[id].title),
            Err(Shortfall::Stale(id)) => format!("Refresh {}", BRIEFS[id].title),
            Err(Shortfall::Quality(id, q)) => format!("Raise {} to {q}+", BRIEFS[id].title),
            Err(Shortfall::Policy) => c.condition(),
            Err(Shortfall::PerformanceMiss(stats)) => format!(
                "Now {} tokens/s / {} ms / {} CU",
                stats.rate, stats.first_ms, stats.load
            ),
            Err(Shortfall::Capacity) => "Serve all API traffic".into(),
        }
    }

    /// Measure the service delivered before aging endpoints or expiring
    /// leases. The planner may batch days with no fresh endpoints, stopping
    /// at every deadline. Its draft also competes for serving capacity.
    pub(crate) fn advance_service_calendar(
        &mut self,
        days: i32,
        met_demand: bool,
    ) -> Option<Settlement> {
        if self.won && met_demand && self.contract_ready() {
            self.reliable_days += days;
        }
        self.day += days;
        for api in &mut self.apis {
            api.age += days;
        }
        (self.won && self.day >= self.deadline).then(|| self.settle_contract())
    }

    fn settle_contract(&mut self) -> Settlement {
        let c = self.contract();
        let prior = self.rep;
        let settlement = if self.reliable_days >= c.days {
            let endowment = self.endowment();
            let award = c.award + endowment;
            self.cash = self.cash.saturating_add(award);
            self.change_reputation(Reason::ContractMet(c.kind));
            let gain = self.rep - prior;
            self.wins += 1;
            if endowment > 0 {
                self.note(format!(
                    "{} service medal! +${award} and +{gain} reputation.",
                    self.service_medal()
                ));
            } else {
                self.note(format!("{} met. +${award} and +{gain} reputation.", c.name));
            }
            Settlement::Award(award)
        } else {
            let cap = self.contract_penalty();
            let loss = cap.min(self.cash.max(0) / 10);
            self.cash -= loss;
            self.change_reputation(Reason::ContractMissed(c.kind));
            self.note(format!(
                "{} missed. -${loss}. Reputation {:+}.",
                c.name,
                self.rep - prior
            ));
            Settlement::Missed { cap }
        };
        self.cycle += 1;
        self.deadline += 60;
        self.reliable_days = 0;
        settlement
    }
}
