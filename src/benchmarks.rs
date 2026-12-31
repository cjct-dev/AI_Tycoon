//! One optional service challenge per model. A client checks the performance
//! of the running API each day. Prices, data and speeds are fictional.
use crate::{catalog::BRIEFS, reputation::Reason, serving::InferenceStats, sim::Game};
mod clients;
pub use clients::{Offer, offer};

pub const STREAK: u8 = 5;
pub const MAX_AGE: i32 = 60;

#[derive(Clone, Copy, Debug)]
pub struct Benchmark {
    pub latency: i32,
    pub throughput: i32,
    pub open: bool,
    pub request: &'static str,
    pub hint: &'static str,
}

impl Benchmark {
    pub fn fast_enough(self, stats: InferenceStats) -> bool {
        stats.first_ms <= self.latency && stats.rate >= self.throughput
    }
}

/// Stable save IDs. The order on screen is the teaching order in the catalog.
pub fn benchmark(kind: usize) -> Benchmark {
    let (latency, throughput, open, request, hint) = match kind {
        0 => (
            23,
            540,
            false,
            "A batch of morning mail just hit the inbox. Can we check it quickly without making one sender wait?",
            "Try fused kernels. Combining small operations cuts the work for each request.",
        ),
        1 => (
            70,
            310,
            false,
            "Our tills send orders in bursts. We can wait a little longer if the whole queue moves faster.",
            "Try batching orders, then reduce the added wait with fused kernels.",
        ),
        2 => (
            94,
            38,
            false,
            "Catch cracked tiles before they leave the belt. Each camera sends the same size frame.",
            "Compile for a fixed image size and fuse adjacent operations.",
        ),
        3 => (
            190,
            85,
            true,
            "Keep live captions close to the speaker. Community theatres also need an edition they can adapt.",
            "Spread work over two machines, then cut memory transfers. Share an approved captioner.",
        ),
        4 => (
            210,
            110,
            false,
            "People want an instant greeting, but we also need to finish long replies during the lunch rush.",
            "Cache past tokens for throughput. Split work across devices to improve the first response.",
        ),
        5 => (
            270,
            108,
            false,
            "Suggestions should arrive before the next keystroke. Most lines follow familiar patterns.",
            "Try a draft model with a KV cache. A draft can speed up generation and delay the first token.",
        ),
        6 => (
            325,
            78,
            false,
            "Describe a crossing before the light changes, even with many people sending photographs.",
            "Use the cache and parallelism together. A nearby replica can cut the network delay.",
        ),
        7 => (
            398,
            82,
            false,
            "Our expert model needs to serve a crowd without a slow first token. Can you keep both promises?",
            "Try verified drafts and cached attention. A smaller design also needs less work per token.",
        ),
        8 => (
            53,
            240,
            false,
            "Update routes before riders reach the next junction. Our depot runs the same plan format all day.",
            "A compiled graph can reuse the fixed plan format. Pair it with kernel fusion.",
        ),
        9 => (
            315,
            97,
            false,
            "Keep up with the live research feed. Which memory design works best with our hardware?",
            "Hybrid attention can use a KV cache. A pure state space design needs another strategy.",
        ),
        10 => (
            550,
            84,
            false,
            "Our researchers submit many small tasks together. Give them fast starts and a steady stream of results.",
            "Batch requests and cache earlier tokens. Parallel workers can recover some of the lost time.",
        ),
        11 => (
            575,
            78,
            false,
            "Run approved revisions in a supervised sandbox. Reviewers need frequent outputs with short waits.",
            "Combine batching with parallel workers, then bring replicas closer to the reviewers.",
        ),
        12 => (
            675,
            68,
            false,
            "Several evaluation teams share one approved model. Keep their test sessions responsive.",
            "At this quality target, quantization can cost too much. Try improving the serving stack instead.",
        ),
        13 => (
            860,
            52,
            false,
            "Council observers need prompt results from the same controlled trial. Keep every other service online too.",
            "Combine cache, batching and draft checks. Compare the cost of replicas with a faster local design.",
        ),
        14 => (
            140,
            135,
            false,
            "Listeners should hear the opening line quickly while the rest of the audiobook streams.",
            "Compile fixed chunks of audio, fuse operations and split the work between devices.",
        ),
        15 => (
            190,
            28,
            true,
            "Clear a backlog of scanned forms. Give other archives an open edition they can adapt to local layouts.",
            "Batch similar pages and compile for one page size. Open an approved reader in the library.",
        ),
        16 => (
            110,
            295,
            true,
            "Keep library search responsive at peak time. Smaller branches need their own open search model.",
            "Group queries with matching shapes. Share an approved embedding model for local use.",
        ),
        17 => (
            3600,
            30,
            false,
            "Our designers compare many variations at once. They need the first image before the next pitch.",
            "Compile the fixed image shape and batch variations. Add parallel workers to cut the wait.",
        ),
        _ => unreachable!("validated brief ID"),
    };
    Benchmark {
        latency,
        throughput,
        open,
        request,
        hint,
    }
}

pub fn prize(kind: usize) -> i32 {
    400 + BRIEFS[kind].budget / 4
}

impl Game {
    pub fn benchmark_count(&self) -> usize {
        self.streaks.iter().filter(|&&v| v == STREAK).count()
    }

    pub fn benchmark_ready(&self, slot: usize) -> bool {
        self.served() == self.load() && self.client_ready(slot)
    }

    fn client_ready(&self, slot: usize) -> bool {
        let Some(api) = self.apis.get(slot) else {
            return false;
        };
        let target = benchmark(api.kind);
        api.age < MAX_AGE
            && api.paying_days(self) > 0
            && api.score >= BRIEFS[api.kind].target
            && (!target.open || self.library.public(api.kind).is_some())
            && self
                .inference_stats(slot)
                .is_some_and(|stats| target.fast_enough(stats))
    }

    /// A streak of five stays in the trophy record. Unfinished streaks reset
    /// when a customer goes a billing day without a qualifying service.
    pub(crate) fn benchmark_day(&mut self, all_served: bool) {
        let mut qualifying = [false; BRIEFS.len()];
        if all_served {
            for (slot, api) in self.apis.iter().enumerate() {
                if self.streaks[api.kind] != STREAK {
                    qualifying[api.kind] = self.client_ready(slot)
                }
            }
        }
        for (kind, met) in qualifying.into_iter().enumerate() {
            let progress = &mut self.streaks[kind];
            if *progress == STREAK {
                continue;
            }
            if !met {
                *progress = 0;
                continue;
            }
            *progress += 1;
            if *progress == STREAK {
                self.cash = self.cash.saturating_add(prize(kind));
                self.science += 1;
                let before = self.rep;
                self.change_reputation(Reason::ServiceAward(kind));
                let earned = self.rep - before;
                self.note(format!(
                    "{} benchmark met. +${} and 1 RP. Reputation +{earned}.",
                    BRIEFS[kind].title,
                    prize(kind)
                ));
            }
        }
    }
}

/// Structural speed requirements. Price, approval, remaining service life
/// and the separate open-release condition are checked independently.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SpeedPath {
    Tune,
    Quantize,
    Distill,
    OtherDesign,
}

/// A day-rate offer can require only one of the two award targets.
/// Do not promise a five-day award on the strength of a price bonus.
pub fn speed_path(plan: crate::sim::Plan, student: bool, compact: bool, daily: bool) -> SpeedPath {
    use crate::serving::{COMPACTION_PENALTY, any_configuration};
    let kind = plan.kind;
    let deal = offer(kind);
    let award = benchmark(kind);
    let speed = |student, compact| {
        let api = crate::sim::Api {
            kind,
            arch: plan.arch,
            student,
            compact,
            price: deal.price(),
            age: 0,
            score: 99,
        };
        any_configuration(&api, |stats| {
            if daily {
                deal.speed_met(kind, stats)
            } else {
                award.fast_enough(stats)
            }
        })
    };
    let can_reduce = BRIEFS[kind].target + COMPACTION_PENALTY <= 99;
    if speed(student, compact) {
        SpeedPath::Tune
    } else if can_reduce && !compact && speed(student, true) {
        SpeedPath::Quantize
    } else if !student
        && BRIEFS[kind].phases.contains(&2)
        && (speed(true, false) || can_reduce && speed(true, true))
    {
        SpeedPath::Distill
    } else {
        SpeedPath::OtherDesign
    }
}
