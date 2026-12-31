//! Illustrative model dimensions in decimal MB. Distinguish state split
//! across devices from the working buffers that each device needs locally.
//! This is a budgeting game, so we model peak working sets, not real kernels.
use crate::{
    catalog::{BRIEFS, KIT, SLOTS},
    infrastructure::{CARDS, DEVICES, RACK_GB, SOCKETS},
    sim::{Api, Game, Plan},
};

// Frontier model is an illustrative 2.6B backbone plus eight 1.4B
// experts. Changing top-k affects active work, not the stored bank.
const EXPERT: u32 = 1400;
const EXPERT_BANK: u32 = 8;
const BACKBONE: u32 = 2600;

// Million parameters for neural jobs. For tree and linear jobs the budget
// below uses a compact feature table or serialized trees instead.
const MILLIONS: [u32; 18] = [
    0,
    0,
    86,
    240,
    1250,
    2700,
    6200,
    BACKBONE + EXPERT_BANK * EXPERT,
    0,
    24000,
    34000,
    64000,
    128000,
    260000,
    180,
    110,
    320,
    2000,
];
// Per-device activation, batch and runtime workspace. A model with many
// small image tiles can need more working memory than its weights suggest.
const TRAIN_WORK: [u32; 18] = [
    225, 570, 6390, 8100, 9300, 10100, 12800, 14700, 840, 16500, 18000, 20000, 23000, 26000, 10700,
    9800, 12000, 13400,
];
const SERVE_WORK: [u32; 18] = [
    80, 140, 1840, 3000, 3150, 4100, 5200, 6500, 230, 7500, 8500, 10500, 12300, 15000, 3300, 2440,
    4150, 7800,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Footprint {
    pub params_m: u32,
    pub weights: u32,
    pub state: u32,
    pub workspace: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fit {
    Single,
    Split,
    Offload,
    TooLarge,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placement {
    pub footprint: Footprint,
    pub shards: u32,
    pub per_device: u32,
    pub available: u32,
    pub fit: Fit,
    pub speed: u32,
}

/// GPU-resident working sets across the lab. Placement checks an individual
/// job first. When jobs overlap, active services get priority and the lab
/// rotates training state through host RAM. The speed is a game estimate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GpuPool {
    pub installed: u32,
    pub serving: u32,
    pub training: u32,
}
impl GpuPool {
    pub fn requested(self) -> u32 {
        self.serving + self.training
    }
    pub fn fitting_percent(self) -> u32 {
        if self.training == 0 || self.requested() <= self.installed {
            return 100;
        }
        (100 * self.installed / self.requested()).max(15)
    }
}

impl Footprint {
    fn shard(&self, n: u32) -> u32 {
        self.workspace + (self.weights + self.state).div_ceil(n)
    }
    pub fn single(&self) -> u32 {
        self.shard(1)
    }
}
impl Placement {
    pub fn label(&self) -> &'static str {
        match self.fit {
            Fit::Single => "Fits one GPU",
            Fit::Split => "Split across GPUs",
            Fit::Offload => "Uses system RAM",
            Fit::TooLarge => "Exceeds memory",
        }
    }
    pub fn resident(&self) -> u32 {
        self.shards * self.per_device.min(self.available)
    }
    pub fn fits(&self) -> bool {
        self.fit != Fit::TooLarge
    }
    pub fn rate(&self) -> f32 {
        self.speed as f32 / 100.
    }
}

fn scaled(value: u32, pct: u32) -> u32 {
    (value * pct).div_ceil(100)
}

impl Plan {
    pub fn parameters(&self) -> u32 {
        if self.kind == 8 && self.arch == 2 {
            return 21;
        }
        let scale = match (self.kind, self.arch) {
            (4..=6, 1) => 92, // fewer key/value projections in this GQA design
            (4..=6, 2) | (7, 1) | (9, 2) | (17, 1) => 100,
            (7, 2) => return MILLIONS[7] + EXPERT,
            (10..=13, 1) => 120, // smaller reviewers alongside the planner
            (10..=13, 2) => 115,
            (16, 2) => 150,
            (17, 2) => 122,
            (_, 1) => 57,
            (_, 2) => 140,
            _ => 100,
        };
        scaled(MILLIONS[self.kind], scale)
    }
    /// Millions of parameters used per token before quantization or
    /// distillation. A shared expert is always active in this configuration.
    pub fn active_parameters(&self) -> u32 {
        if self.kind == 7 {
            let routed = if self.arch == 1 { 1 } else { 2 };
            BACKBONE + EXPERT * (routed + u32::from(self.arch == 2))
        } else {
            self.parameters()
        }
    }
    pub fn size_label(&self) -> String {
        match self.parameters() {
            0 if self.kind == 0 => "32k features".into(),
            0 if self.kind == 1 => "240 trees".into(),
            0 if self.arch == 1 => "16 leaves".into(),
            0 => "64 leaves".into(),
            m if m < 1000 => format!("{m}M parameters"),
            m if m % 1000 == 0 => format!("{}B parameters", m / 1000),
            m => format!("{:.2}B parameters", m as f32 / 1000.),
        }
    }
    fn table(&self) -> u32 {
        match self.kind {
            0 => 1,
            1 => 12,
            _ => 2,
        }
    }
    fn workspace_scale(&self, training: bool) -> u32 {
        match (self.kind, self.arch) {
            // Sharing KV heads cuts the decoding cache much more than
            // training activations. Workspace also includes non-cache buffers.
            (4..=6, 1) if training => 95,
            (4..=6, 1) => 58,
            (7, 1) => 88,
            (7, 2) => 115,
            (4..=6, 2) => 210,
            (9, 2) => 148,
            (16, 2) => 150,
            (10..=13, 1) => 120,
            (10..=13, 2) => 100,
            (17, 1) => 100,
            (_, 1) => 68,
            (_, 2) => 135,
            _ => 100,
        }
    }
    fn training_memory(&self, mixed: bool, tuning: bool) -> Footprint {
        let m = self.parameters();
        let scratch = scaled(TRAIN_WORK[self.kind], self.workspace_scale(true));
        if m == 0 {
            return Footprint {
                params_m: 0,
                weights: self.table(),
                state: self.table(),
                workspace: scratch,
            };
        }
        let lora = tuning && self.training().name == "LoRA";
        let weights = m * if mixed { 2 } else { 4 };
        // Full Adam-style training. Two moments plus gradients. In the
        // mixed recipe the master weights also need a full-precision copy.
        let state = m * if mixed { 16 } else { 12 };
        Footprint {
            params_m: m,
            weights,
            state: if lora { state.div_ceil(50) } else { state },
            workspace: scaled(
                scratch,
                match (mixed, lora) {
                    (true, true) => 43,
                    (true, false) => 58,
                    (false, true) => 72,
                    _ => 100,
                },
            ),
        }
    }
    pub fn serving_memory(&self, student: bool, compact: bool, flags: u8) -> Footprint {
        let mut m = self.parameters();
        let mut space = scaled(SERVE_WORK[self.kind], self.workspace_scale(false));
        if student {
            m = m.div_ceil(2);
            space = scaled(space, 70)
        }
        let weights = if m == 0 {
            self.table()
        } else if compact {
            m
        } else {
            2 * m
        };
        let on = |bit: u32| flags & (1u8 << bit) != 0;
        if on(0) {
            space = scaled(space, 92)
        }
        if on(1) {
            space = scaled(space, 145)
        }
        if on(2) {
            space += scaled(space, if on(3) { 47 } else { 80 })
        }
        if on(4) {
            space += weights.div_ceil(12)
        }
        if on(7) {
            space = scaled(space, 91)
        }
        Footprint {
            params_m: m,
            weights,
            state: 0,
            workspace: space,
        }
    }
}
impl Api {
    pub fn plan(&self) -> Plan {
        Plan {
            kind: self.kind,
            arch: self.arch,
            ..Plan::default()
        }
    }
}

const BANKS: [u32; 7] = [144, 96, 80, 40, 24, 12, 6];
// One immutable inventory per calculation, shared by every job and API in it.
// Each group counts GPUs in one machine that meet a given memory threshold.
#[derive(Clone, Copy)]
struct Devices<'a> {
    lab: &'a Game,
    total: [u32; BANKS.len()],
    group: [u32; BANKS.len()],
    installed: u32,
}

impl Devices<'_> {
    fn add(&mut self, gb: u32, count: usize, group: usize) {
        let i = BANKS
            .iter()
            .position(|&k| k == gb)
            .expect("Unknown GPU size");
        self.total[i] += count as u32;
        self.group[i] = self.group[i].max(group as u32);
        self.installed += gb * count as u32;
    }

    fn place(&self, f: Footprint, split: bool, interconnect: bool, min_shards: u32) -> Placement {
        let mut all = 0;
        let mut largest_group = 0;
        let mut best = None;
        // A balanced partition is limited by the smallest participating
        // device. Try larger devices first. Never penalize adding an old PC.
        for (i, &vram) in BANKS.iter().enumerate() {
            if self.total[i] == 0 {
                continue;
            }
            all += self.total[i];
            largest_group = largest_group.max(self.group[i]);
            let limit = if !split {
                1
            } else if interconnect {
                all
            } else {
                largest_group
            };
            // Tensor parallelism actively divides each layer, even when
            // the unsplit model would fit on the largest device.
            if limit < min_shards {
                continue;
            }
            let available = vram * 1000;
            let payload = f.weights + f.state;
            let needed = payload.div_ceil(available.saturating_sub(f.workspace).max(1));
            let shards = needed.clamp(min_shards, limit);
            let per_device = f.shard(shards);
            let fit = if per_device <= available {
                if shards == 1 { Fit::Single } else { Fit::Split }
            } else if per_device <= available * 2 {
                Fit::Offload
            } else {
                Fit::TooLarge
            };
            // Small microbatches, transfers and recomputation can rescue
            // modest oversubscription, at a visible throughput cost.
            let speed = if per_device <= available {
                100
            } else {
                (available * 96 / per_device).max(25)
            };
            let result = Placement {
                footprint: f,
                fit,
                shards,
                per_device,
                available,
                speed,
            };
            if per_device <= available {
                return result;
            }
            // The speed floor can hide a better partition on an older
            // deployment. Prefer less spill so adding capacity never
            // makes a partially repaired workload look worse.
            if best.is_none_or(|prev: Placement| {
                speed > prev.speed
                    || speed == prev.speed
                        && u64::from(per_device) * u64::from(prev.available)
                            < u64::from(prev.per_device) * u64::from(available)
            }) {
                best = Some(result)
            }
            if !split {
                break;
            }
        }
        best.unwrap_or(Placement {
            footprint: f,
            shards: 1,
            per_device: f.single(),
            available: 0,
            fit: Fit::TooLarge,
            speed: 0,
        })
    }

    fn training_fit(&self, plan: &Plan, mixed: bool) -> Placement {
        self.fit_phase(plan, !BRIEFS[plan.kind].phases.contains(&2), mixed)
    }

    fn fit_phase(&self, plan: &Plan, tuning: bool, mixed: bool) -> Placement {
        let f = plan.training_memory(mixed, tuning);
        self.place(f, self.lab.tech[3], self.lab.tech[4], 1)
    }

    fn serve_fit(&self, plan: &Plan, student: bool, compact: bool, flags: u8) -> Placement {
        let f = plan.serving_memory(student, compact, flags);
        // Linked servers can stream layers between devices. Tensor
        // parallelism also permits splitting a layer across cards.
        let tensor = flags & (1 << 5) != 0;
        let linked = self.lab.tech[4] || tensor;
        self.place(f, linked, linked, if tensor { 2 } else { 1 })
    }

    fn inference_fit(&self, api: &Api) -> Placement {
        self.serve_fit(
            &api.plan(),
            api.student,
            api.compact,
            self.lab.inference[api.kind],
        )
    }

    fn memory_used(&self) -> u32 {
        self.lab
            .apis
            .iter()
            .map(|api| self.inference_fit(api).resident())
            .sum()
    }

    fn pool(&self, include: Option<(usize, Placement)>) -> GpuPool {
        let mut training = include.map_or(0, |(_, fit)| fit.resident());
        for r in self.lab.jobs() {
            if r.fitting() && include.is_none_or(|(kind, _)| kind != r.plan.kind) {
                training += self
                    .fit_phase(&r.plan, r.phase() == 3, self.lab.tech[5])
                    .resident();
            }
        }
        GpuPool {
            installed: self.installed * 1000,
            serving: self.memory_used(),
            training,
        }
    }
}

impl Game {
    fn devices(&self) -> Devices<'_> {
        let mut out = Devices {
            lab: self,
            total: [0; BANKS.len()],
            group: [0; BANKS.len()],
            installed: 0,
        };
        for (slot, &k) in self.rigs.iter().enumerate() {
            if k < 2 {
                let mut cards = self.sockets(slot).map(|id| id.map_or(0, |id| CARDS[id].gb));
                cards.sort_unstable_by(|a, b| b.cmp(a));
                for (j, gb) in cards.into_iter().take_while(|&gb| gb > 0).enumerate() {
                    out.add(gb, 1, j + 1);
                }
            } else {
                out.add(RACK_GB[k], DEVICES[k], DEVICES[k]);
            }
        }
        out
    }
    pub fn total_memory(&self) -> u32 {
        self.devices().installed
    }
    pub fn training_fit(&self, plan: &Plan) -> Placement {
        self.devices().training_fit(plan, self.tech[5])
    }
    pub fn fit_phase(&self, plan: &Plan, tuning: bool) -> Placement {
        self.devices().fit_phase(plan, tuning, self.tech[5])
    }
    pub fn memory_for(&self, plan: &Plan) -> u32 {
        self.training_fit(plan).per_device.div_ceil(1000)
    }
    pub fn memory_factor(&self, plan: &Plan) -> f32 {
        self.training_fit(plan).rate()
    }
    pub fn gpu_pool(&self) -> GpuPool {
        self.devices().pool(None)
    }

    /// Include the plan exactly once, even during a progress inspection.
    pub fn projected_pool(&self, plan: &Plan) -> GpuPool {
        let devices = self.devices();
        devices.pool(Some((plan.kind, devices.training_fit(plan, self.tech[5]))))
    }

    /// Use the same placements for progress, projected peak memory and
    /// swapping warnings. A peer could start fitting several days from now.
    pub(crate) fn memory_timing(&self, plan: &Plan, phase: usize) -> (f32, GpuPool) {
        let devices = self.devices();
        let fit = devices.fit_phase(plan, phase == 3, self.tech[5]);
        let pool = devices.pool(Some((plan.kind, fit)));
        (fit.rate() * (pool.fitting_percent() as f32 / 100.), pool)
    }
    pub fn inference_fit(&self, api: &Api) -> Placement {
        self.devices().inference_fit(api)
    }
    pub fn serve_fit(&self, plan: &Plan, student: bool, compact: bool, flags: u8) -> Placement {
        self.devices().serve_fit(plan, student, compact, flags)
    }
    pub fn deployment_fit(&self, plan: &Plan, student: bool) -> Placement {
        self.serve_fit(plan, student, false, self.tuning_for(*plan))
    }
    pub fn memory_used(&self) -> u32 {
        self.devices().memory_used()
    }

    /// At capacity, swapping API weights also slows the other tenants.
    /// Training yields to live requests when both compete for VRAM.
    pub fn service_memory_speed(&self, api: &Api, flags: u8) -> u32 {
        let devices = self.devices();
        let fit = devices.serve_fit(&api.plan(), api.student, api.compact, flags);
        if self.apis.len() <= 1 {
            return fit.speed.max(1);
        }
        let used = devices.memory_used().max(1);
        fit.speed
            .min((devices.installed * 100_000 / used).max(15))
            .max(1)
    }

    /// Recommended accelerator meeting this peak without offload. Avoid
    /// promises about aggregated memory on an unlinked pair of cards.
    pub fn memory_advice(&self, plan: &Plan, fit: Placement, serving: bool) -> String {
        if fit.fit == Fit::Single {
            if fit.footprint.params_m == 0 {
                return "This fitted model is small. Preparing feature data uses most of the working memory on one device.".into();
            }
            if serving {
                if fit.footprint.weights == fit.footprint.params_m {
                    return "The 8-bit copy fits on one GPU. Its weights take half the space of the original 16-bit copy.".into();
                }
                return "Fits on one device. A lower-precision copy can free memory for more simultaneous requests.".into();
            }
            return "Fits on one device. More GPUs can process different batches, but each keeps a copy of the working data.".into();
        }
        if fit.fit == Fit::Split {
            return format!(
                "The lab splits the model across {} linked GPUs. Each needs its own workspace. Ordinary batch parallelism would copy the model.",
                fit.shards
            );
        }
        let devices = self.devices();
        let flags = self.tuning_for(*plan);
        let tensor = serving && flags & (1 << 5) != 0;
        let min_shards = if tensor { 2 } else { 1 };
        if !serving && !self.tech[3] && devices.place(fit.footprint, true, false, 1).speed == 100 {
            return "Research Parallel training. Sharding can divide the model state across the cards already in a machine.".into();
        }
        if !self.tech[4] {
            let linked = devices.place(fit.footprint, true, true, min_shards);
            if linked.speed == 100 {
                let skills = if self.tech[3] {
                    "Fast interconnects"
                } else {
                    "Parallel training and Fast interconnects"
                };
                return format!(
                    "Research {skills}. Your existing {} GPUs can share this job at {} GB per GPU.",
                    linked.shards,
                    linked.per_device.div_ceil(1000)
                );
            }
        }
        if serving && self.tech[6] {
            let student = plan.serving_memory(true, false, flags) == fit.footprint;
            if plan.serving_memory(student, false, flags) == fit.footprint
                && devices.serve_fit(plan, student, true, flags).speed == 100
            {
                return "Try Quantization in Serving. The smaller weights fit. Check the model score before switching.".into();
            }
        }
        if !self.tech[5]
            && !serving
            && plan.parameters() > 0
            && devices.training_fit(plan, true).speed == 100
        {
            return "Research Mixed precision. Smaller activation buffers would make this run fit on your current hardware.".into();
        }
        let gb = fit.per_device.div_ceil(1000);
        if fit.shards == 1 && gb <= 24 {
            let card = if gb <= 12 { 1 } else { 2 };
            for (slot, &kind) in self.rigs.iter().enumerate().filter(|(_, k)| **k < 2) {
                if (0..SOCKETS[kind]).any(|bay| self.card_lock(slot, bay, card).is_none()) {
                    return format!(
                        "Fit a {} in machine {} to get at least {gb} GB on one GPU.",
                        CARDS[card].name,
                        slot + 1
                    );
                }
            }
        }
        if self.rigs.len() >= SLOTS[self.office] {
            return "All machine slots are occupied. Replace a machine with a larger one or choose a leaner design. Cloud rental adds compute only.".into();
        }
        for (kind, &board) in RACK_GB.iter().enumerate().skip(2) {
            let mut bigger = devices;
            bigger.add(board, DEVICES[kind], DEVICES[kind]);
            let min = bigger.place(fit.footprint, true, true, min_shards);
            if min.speed == 100 {
                let tech = if self.tech[4] {
                    ""
                } else {
                    " with Fast interconnects"
                };
                return format!(
                    "Adding a {}{tech} would fit this job across {} GPUs. Check power and free slots in Compute.",
                    KIT[kind], min.shards
                );
            }
        }
        "Use a leaner design or add more linked racks. Rented capacity speeds work after the local model fits.".into()
    }
}
