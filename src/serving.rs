//! Settlement and previews for live deployments. A preview never advances
//! the clock, changes reputation or commits a choice to the real lab.
use crate::{
    catalog::{BRIEFS, TECH},
    infrastructure::worsens_memory,
    sim::{Api, Game, Outcome, Plan},
};

pub const PRICE_NAMES: [&str; 3] = ["Budget", "Standard", "Premium"];
pub const API_LIMIT: usize = 8;
pub const COMPACTION_PENALTY: i32 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HostProjection {
    /// Both upfront payments include any grant awarded on either path.
    pub upfront: i32,
    pub license: i32,
    /// Total daily API income after hosting, and its change vs licensing.
    pub income: i32,
    pub daily: i32,
    /// Whole-lab daily cash flow including wages, power, rent and debt.
    pub net: i32,
    /// Both portfolios age until the new deployment stops earning.
    /// Scheduled capacity changes apply. Prices, ongoing training
    /// reservations, reputation and competition otherwise stay fixed.
    pub break_even_days: Option<i32>,
    pub term_days: i32,
    pub term_delta: i64,
    /// First day demand exceeds the scheduled capacity, with CU served.
    pub first_shortfall: Option<(i32, i32)>,
    pub demand: i32,
    pub served: i32,
    pub capacity: i32,
    /// Only the new endpoint's load, before rationing.
    pub load: i32,
    pub replacing: bool,
    /// Bonus included in the projected endpoint revenue at standard pricing.
    pub client_bonus: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ApiBill {
    /// Today's actual revenue after rationing compute.
    pub earned: i32,
    /// Revenue at today's age and price with enough compute for every call.
    pub potential: i32,
    /// Full-service revenue for an otherwise identical brand-new deployment.
    pub fresh: i32,
}

impl Game {
    /// Measure serving speed once per active endpoint, before projecting
    /// changes in age, market and reputation. Capacity is settled separately.
    pub(crate) fn projected_sales(&self) -> impl Fn(&Game, i32) -> i64 + use<> {
        let rates = self
            .apis
            .iter()
            .filter(|api| api.paying_days(self) > 0)
            .map(|api| api.value_curve(self))
            .collect::<Vec<_>>();
        move |g, offset| rates.iter().map(|rate| i64::from(rate(g, offset))).sum()
    }

    fn sales_curve(&self) -> impl Fn(i32, i32) -> i32 {
        let sales = self.projected_sales();
        let load = self.load();
        move |offset, available| Self::collected(sales(self, offset), available, load)
    }

    /// Compare real release paths. Both outcomes include the same reputation
    /// change. Hosting can replace an older deployment and reduce the fraction
    /// of requests that *other* APIs can serve.
    pub fn host_projection(&self) -> Option<HostProjection> {
        let run = self.run.as_ref()?;
        if run.phase() != 6 || !self.can_host(run) {
            return None;
        }
        let mut hosted = self.clone();
        let mut licensed = self.clone();
        hosted.release(true).ok()?;
        licensed.release(false).ok()?;
        let upfront = hosted.records.first()?.3;
        let license = licensed.records.first()?.3;
        let api = hosted.apis.iter().find(|a| a.kind == run.plan.kind)?;
        let term_days = api.paying_days(&hosted);
        let host_sales = hosted.sales_curve();
        let license_sales = licensed.sales_curve();
        // Both outcomes use the same fleet. Bill today before returning
        // borrowed GPUs and staff or applying a completed staff project.
        let mut available = hosted.capacity() - hosted.reserved();
        let mut schedule = hosted.work_timers_active().then(|| hosted.clone());
        let income = host_sales(0, available);
        let daily = income - license_sales(0, available);
        let mut term_delta = i64::from(upfront) - i64::from(license);
        let mut break_even_days = (term_delta >= 0).then_some(0);
        let demand = hosted.load();
        let mut first_shortfall = None;
        for offset in 0..term_days {
            if available < demand && first_shortfall.is_none() {
                first_shortfall = Some((self.day + offset, available));
            }
            term_delta +=
                i64::from(host_sales(offset, available) - license_sales(offset, available));
            if term_delta >= 0 && break_even_days.is_none() {
                break_even_days = Some(offset + 1);
            }
            if let Some(lab) = &mut schedule {
                lab.day += 1;
                lab.advance_work_timers();
                available = lab.capacity() - lab.reserved();
                if !lab.work_timers_active() {
                    schedule = None;
                }
            }
        }
        Some(HostProjection {
            upfront,
            license,
            income,
            daily,
            net: hosted.net(),
            break_even_days,
            term_days,
            term_delta,
            first_shortfall,
            demand,
            served: hosted.served(),
            capacity: hosted.capacity(),
            load: hosted.api_load(api),
            client_bonus: hosted.client_bonus(api),
            replacing: self.apis.iter().any(|a| a.kind == run.plan.kind),
        })
    }

    /// All APIs share the same fulfilled fraction. Round cumulative amounts
    /// so the displayed dollars sum exactly to the amount collected by tick.
    pub fn api_bills(&self) -> Vec<ApiBill> {
        let served = i64::from(self.served());
        let demand = i64::from(self.load().max(1));
        let mut cumulative = 0;
        let mut settled = 0;
        self.apis
            .iter()
            .map(|api| {
                let potential = api.value(self);
                cumulative += i64::from(potential);
                let total = cumulative * served / demand;
                let earned = (total - settled) as i32;
                settled = total;
                let mut new = api.clone();
                new.age = 0;
                ApiBill {
                    earned,
                    potential,
                    fresh: new.value(self),
                }
            })
            .collect()
    }

    /// A controlled comparison. Advance only the age of every deployment,
    /// holding prices, reputation, capacity and all other factors fixed.
    pub fn aging_curve(&self) -> [i32; 5] {
        let sales = self.sales_curve();
        let served = self.served();
        std::array::from_fn(|i| sales(30 * i as i32, served))
    }

    pub fn cycle_price(&mut self, slot: usize) -> Outcome {
        let api = self.apis.get_mut(slot).ok_or("Select a live API.")?;
        api.price = (api.price + 1) % PRICE_NAMES.len();
        Ok(format!("{} pricing applied.", PRICE_NAMES[api.price]))
    }

    pub fn toggle_compact(&mut self, slot: usize) -> Outcome {
        let api = self.apis.get(slot).ok_or("Select a live API.")?;
        if api.compact {
            let full = self.serve_fit(&api.plan(), api.student, false, self.inference[api.kind]);
            if worsens_memory(self.inference_fit(api), full) {
                return Err("Full precision exceeds memory. Add GPU memory or reduce the serving settings first.".into());
            }
            let api = &mut self.apis[slot];
            api.compact = false;
            api.score += COMPACTION_PENALTY;
            return Ok("Restored full precision and original quality.".into());
        }
        if !self.tech[6] {
            return Err("Research Quantization first.".into());
        }
        let brief = &BRIEFS[api.kind];
        let minimum = if brief.safety > 0 { brief.target } else { 1 };
        if api.score - COMPACTION_PENALTY < minimum {
            return Err(format!(
                "Quantization would drop quality below the required {minimum}. Keep this version at full precision."
            ));
        }
        let api = &mut self.apis[slot];
        api.compact = true;
        api.score -= COMPACTION_PENALTY;
        Ok(format!(
            "Quantized this API. Quality -{COMPACTION_PENALTY}."
        ))
    }

    pub fn retire(&mut self, slot: usize) -> Outcome {
        if slot >= self.apis.len() {
            return Err("Select a live API.".into());
        }
        let api = self.apis.remove(slot);
        self.inference[api.kind] = 0;
        self.unmonitored_age[api.kind] = 0;
        Ok(self.note(format!("Retired {} API.", BRIEFS[api.kind].title)))
    }
}

/// All ratios and benchmark workloads below are fictional game balance.
/// Each switch changes the deployed service, never the saved model weights.
#[derive(Clone, Copy, Debug)]
pub struct Optimization {
    pub tech: usize,
    pub effect: &'static str,
    pub description: &'static str,
}

pub const OPTIMIZATIONS: [Optimization; 8] = [
    Optimization {
        tech: 15,
        effect: "Less work per request",
        description: "Combine adjacent GPU operations so intermediate results stay close to the processor. Fewer memory transfers save time and compute.",
    },
    Optimization {
        tech: 16,
        effect: "Higher throughput, longer wait",
        description: "Group incoming requests into batches. The GPU processes more work per second, but waiting to fill a batch can frustrate premium customers.",
    },
    Optimization {
        tech: 17,
        effect: "Faster decoding, more memory",
        description: "Keep previous attention keys and values in memory. Generating the next token gets faster, at the cost of extra capacity per conversation.",
    },
    Optimization {
        tech: 18,
        effect: "Use cache memory efficiently",
        description: "Allocate cache space in small blocks as conversations grow. Fewer blocks sit empty. Turning off the KV cache also disables paging.",
    },
    Optimization {
        tech: 19,
        effect: "A draft model proposes tokens",
        description: "A larger model checks several proposed tokens at once. Predictable completions like code work best. Low acceptance can waste compute.",
    },
    Optimization {
        tech: 20,
        effect: "Split layers across GPUs",
        description: "Split matrix operations across at least two GPUs. Replies can arrive sooner, but each GPU needs its own workspace and coordination costs compute.",
    },
    Optimization {
        tech: 21,
        effect: "Less network delay, more CU",
        description: "Serve customers from nearby replicas. A shorter network trip helps interactive requests. Keeping copies ready takes extra capacity.",
    },
    Optimization {
        tech: 22,
        effect: "Optimize fixed input shapes",
        description: "Compile a specialized execution plan for repeated shapes such as pages or image tiles. This lab uses it for fixed-format workloads.",
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InferenceStats {
    pub load: i32,
    /// Delay until the first result, or first token for a generated reply.
    pub first_ms: i32,
    /// Aggregate steady-state throughput on a fully provisioned service.
    pub rate: i32,
    pub unit: &'static str,
    /// Customer spending relative to a deployment with default settings.
    pub value_percent: i32,
}

// Bit positions in the persistent per-brief tuning mask. They correspond to
// OPTIMIZATIONS, not the positions of the APIs in the live roster.
const FUSION: usize = 0;
const BATCH: usize = 1;
const CACHE: usize = 2;
const PAGING: usize = 3;
const DRAFT: usize = 4;
const PARALLEL: usize = 5;
const EDGE: usize = 6;
const COMPILE: usize = 7;

fn model_lock(kind: usize, arch: usize, index: usize) -> Option<&'static str> {
    let text = matches!(kind, 4..=7 | 9..=13);
    match index {
        CACHE | PAGING | DRAFT if !text => Some("Only for text generation."),
        CACHE | PAGING if (kind, arch) == (9, 1) => {
            Some("State space uses recurrent memory instead.")
        }
        COMPILE if text => Some("Only for fixed-format tasks."),
        PARALLEL if matches!(kind, 0 | 1) || kind == 8 && arch != 2 => {
            Some("Requires a neural network.")
        }
        _ => None,
    }
}

/// Compare the theoretical speed ceiling with the requested targets.
/// This checks compatible methods at full bandwidth, independent of the
/// player's current research, available memory and service queue.
pub(crate) fn any_configuration(api: &Api, accept: impl Fn(InferenceStats) -> bool) -> bool {
    let mut allowed = 0u8;
    for i in 0..OPTIMIZATIONS.len() {
        if model_lock(api.kind, api.arch, i).is_none() {
            allowed |= 1 << i;
        }
    }
    let mut flags = allowed;
    loop {
        if (flags & (1 << PAGING) == 0 || flags & (1 << CACHE) != 0) && accept(measure(api, flags))
        {
            return true;
        }
        if flags == 0 {
            return false;
        }
        flags = (flags - 1) & allowed;
    }
}

fn toggled_flags(flags: u8, index: usize) -> u8 {
    let mut next = flags ^ (1 << index);
    if index == CACHE && next & (1 << CACHE) == 0 {
        next &= !(1 << PAGING);
    }
    next
}

fn baseline(kind: usize) -> (i32, i32, &'static str) {
    match kind {
        0 => (24, 480, "emails/s"),
        1 => (55, 220, "orders/s"),
        2 => (120, 28, "images/s"),
        3 => (340, 57, "clips/min"),
        4 => (290, 48, "tokens/s"),
        5 => (330, 38, "tokens/s"),
        6 => (560, 29, "tokens/s"),
        7 => (680, 27, "tokens/s"),
        8 => (65, 186, "plans/s"),
        9 => (540, 32, "tokens/s"),
        10 => (770, 24, "tokens/s"),
        11 => (850, 21, "tokens/s"),
        12 => (975, 18, "tokens/s"),
        13 => (1350, 14, "tokens/s"),
        14 => (240, 80, "clips/min"),
        15 => (190, 15, "pages/s"),
        16 => (95, 156, "queries/s"),
        17 => (5200, 12, "images/min"),
        _ => unreachable!("validated brief id"),
    }
}

/// Unit for a client's service target, including projects with no API yet.
pub fn inference_unit(kind: usize) -> &'static str {
    baseline(kind).2
}

fn percent(n: i32, ratio: i32) -> i32 {
    (n * ratio + 50) / 100
}

fn tuned_load(base: i32, flags: u8) -> i32 {
    if flags == 0 {
        return base;
    }
    // Keep factors in thousandths until the end so small per-request savings
    // can add up to a whole CU. A live endpoint always reserves at least one.
    let on = |index: usize| flags & (1 << index) != 0;
    let mut cost = 1000;
    for (index, factor) in [
        (FUSION, 90),
        (BATCH, 68),
        (CACHE, if on(PAGING) { 93 } else { 118 }),
        (DRAFT, 112),
        (PARALLEL, 128),
        (COMPILE, 82),
    ] {
        if on(index) {
            cost = percent(cost, factor);
        }
    }
    let mut load = ((base * cost + 500) / 1000).max(1);
    if on(EDGE) {
        load += (load + 3) / 4;
    }
    load
}

pub(crate) fn measure(api: &Api, flags: u8) -> InferenceStats {
    let on = |index: usize| flags & (1 << index) != 0;
    let (mut initial, mut rate, unit) = baseline(api.kind);
    // Half of a typical request's time scales with architecture size.
    // The rest covers fixed work like preprocessing. Show the speed impact
    // of a smaller design without awarding a second financial bonus.
    let design = Plan {
        kind: api.kind,
        arch: api.arch,
        ..Plan::default()
    }
    .design();
    let work = 100 + design.load;
    initial = (initial * work + 100) / 200;
    rate = (rate * 200 + work / 2) / work;
    for (enabled, speed) in [(api.student, 130), (api.compact, 118)] {
        if enabled {
            initial = (100 * initial + speed / 2) / speed;
            rate = percent(rate, speed);
        }
    }
    let (mut speed, mut first_ms) = (1000, initial);
    if on(FUSION) {
        speed = percent(speed, 115);
        first_ms = percent(first_ms, 85);
    }
    if on(BATCH) {
        speed = percent(speed, 150);
    }
    if on(CACHE) {
        speed = percent(speed, 160);
    }
    if on(DRAFT) {
        let gain = match api.kind {
            5 => 62,
            4 | 9 => 36,
            6 | 7 => 24,
            _ => 12,
        };
        // A busy batched server has less spare capacity for draft checks.
        speed = percent(speed, 100 + if on(BATCH) { gain / 2 } else { gain });
        first_ms += 18;
    }
    if on(PARALLEL) {
        speed = percent(speed, 136);
        first_ms = percent(first_ms, 64);
    }
    if on(COMPILE) {
        speed = percent(speed, 122);
        first_ms = percent(first_ms, 76);
    }
    if on(EDGE) {
        first_ms -= (first_ms / 3).min(85);
    }
    if on(BATCH) {
        first_ms += (initial / 4).clamp(20, 180);
    }
    // Budget buyers value volume. Premium buyers pay more for low latency.
    let responsiveness = (100 * (initial - first_ms) / initial).clamp(-80, 80);
    let speed_gain = ((speed - 1000 + 80) / 160).min(8) * [2, 1, 1][api.price];
    let promptness = responsiveness * [5, 16, 45][api.price] / 100;
    InferenceStats {
        load: tuned_load(api.load(), flags),
        first_ms,
        rate: ((rate * speed + 500) / 1000).max(1),
        unit,
        value_percent: (100 + speed_gain + promptness).clamp(78, 125),
    }
}

impl Game {
    /// A replacement inherits the current service settings that still apply
    /// to its architecture. Both the planning UI and release use this rule.
    pub fn tuning_for(&self, plan: Plan) -> u8 {
        let mut flags = self.inference[plan.kind];
        if flags != 0 {
            for i in 0..OPTIMIZATIONS.len() {
                if model_lock(plan.kind, plan.arch, i).is_some() {
                    flags &= !(1 << i);
                }
            }
        }
        flags
    }

    /// New deployments always start at standard pricing and full precision.
    pub fn deployment_load(&self, plan: Plan, student: bool) -> i32 {
        tuned_load(plan.load(student), self.tuning_for(plan))
    }

    pub fn api_load(&self, api: &Api) -> i32 {
        tuned_load(api.load(), self.inference[api.kind])
    }

    pub(crate) fn measure_for(&self, api: &Api, flags: u8) -> InferenceStats {
        let mut metrics = measure(api, flags);
        let pct = self.service_memory_speed(api, flags) as i32;
        if pct < 100 {
            metrics.first_ms = (metrics.first_ms * 100 + pct - 1) / pct;
            metrics.rate = percent(metrics.rate, pct).max(1);
            metrics.value_percent = percent(metrics.value_percent, pct);
        }
        metrics
    }

    pub fn speed_value(&self, api: &Api) -> i32 {
        self.measure_for(api, self.inference[api.kind])
            .value_percent
    }

    pub fn inference_stats(&self, slot: usize) -> Option<InferenceStats> {
        let api = self.apis.get(slot)?;
        Some(self.measure_for(api, self.inference[api.kind]))
    }

    pub fn optimization_enabled(&self, slot: usize, index: usize) -> bool {
        index < OPTIMIZATIONS.len()
            && self
                .apis
                .get(slot)
                .is_some_and(|a| self.inference[a.kind] & (1 << index) != 0)
    }

    pub(crate) fn tensor_devices(&self) -> bool {
        self.rigs.len() >= 2 || self.device_count(0) >= 2
    }

    pub(crate) fn tensor_client(&self) -> Option<usize> {
        self.apis
            .iter()
            .find(|a| self.inference[a.kind] & (1 << PARALLEL) != 0)
            .map(|a| a.kind)
    }

    /// Previous releases permitted the pruned dispatch tree to use an
    /// optimization intended only for the neural policy. Keep other settings.
    pub fn migrate_inference(&mut self) {
        if self.apis.iter().any(|a| a.kind == 8 && a.arch == 1) {
            self.inference[8] &= !(1 << PARALLEL);
        }
    }

    /// Structural requirements for an enabled setting. Keep these separate
    /// from switch previews. Turning off a valid setting can require *more*
    /// memory, and old oversized deployments must still load for repairs.
    fn optimization_requirement(&self, slot: usize, index: usize) -> Option<String> {
        let (Some(api), Some(opt)) = (self.apis.get(slot), OPTIMIZATIONS.get(index)) else {
            return Some("Select a live API and an optimization.".into());
        };
        if let Some(reason) = model_lock(api.kind, api.arch, index) {
            return Some(reason.into());
        }
        match index {
            _ if !self.tech[opt.tech] => Some(format!("Research {}.", TECH[opt.tech].name)),
            PAGING if !self.optimization_enabled(slot, CACHE) => {
                Some("Enable KV cache first.".into())
            }
            PARALLEL if !self.tensor_devices() => Some("Install two GPUs.".into()),
            _ => None,
        }
    }

    pub fn optimization_lock(&self, slot: usize, index: usize) -> Option<String> {
        if !self.optimization_enabled(slot, index)
            && let Some(reason) = self.optimization_requirement(slot, index)
        {
            return Some(reason);
        }
        let api = &self.apis[slot];
        let flags = toggled_flags(self.inference[api.kind], index);
        let changed = self.serve_fit(&api.plan(), api.student, api.compact, flags);
        worsens_memory(self.inference_fit(api), changed)
            .then(|| "This switch exceeds GPU and system memory.".into())
    }

    pub fn toggle_optimization(&mut self, slot: usize, index: usize) -> Outcome {
        if let Some(reason) = self.optimization_lock(slot, index) {
            return Err(reason);
        }
        let kind = self.apis[slot].kind;
        let mode = &mut self.inference[kind];
        *mode = toggled_flags(*mode, index);
        let state = if *mode & (1 << index) != 0 {
            "enabled"
        } else {
            "disabled"
        };
        Ok(format!("{} {state}.", TECH[OPTIMIZATIONS[index].tech].name))
    }

    pub fn valid_inference(&self) -> bool {
        self.apis
            .iter()
            .enumerate()
            .all(|(i, a)| a.kind < BRIEFS.len() && !self.apis[..i].iter().any(|b| b.kind == a.kind))
            && self.unmonitored_age.iter().enumerate().all(|(kind, &age)| {
                age == 0
                    || self.tech[8]
                        && self
                            .apis
                            .iter()
                            .any(|a| a.kind == kind && (1..=a.age).contains(&age))
            })
            && self.inference.iter().enumerate().all(|(kind, &flags)| {
                flags == 0
                    || self
                        .apis
                        .iter()
                        .position(|a| a.kind == kind)
                        .is_some_and(|slot| {
                            (0..OPTIMIZATIONS.len()).all(|i| {
                                flags & (1 << i) == 0
                                    || self.optimization_requirement(slot, i).is_none()
                            })
                        })
            })
    }
}
