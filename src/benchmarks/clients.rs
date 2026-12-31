//! Clients pay more per served request for the service they need. This offer
//! follows the running API. It is separate from the one-time five-day award.
use super::benchmark;
use crate::{
    catalog::BRIEFS,
    serving::InferenceStats,
    sim::{Api, Game},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offer {
    Volume,
    Balanced,
    Interactive,
}

pub fn offer(kind: usize) -> Offer {
    match kind {
        // Store orders, research batches, evaluation, scans, retrieval, images.
        1 | 10 | 12 | 15..=17 => Offer::Volume,
        // A person or a dispatcher needs an immediate response.
        3 | 5 | 6 | 8 | 14 => Offer::Interactive,
        _ => Offer::Balanced,
    }
}

impl Offer {
    pub fn price(self) -> usize {
        match self {
            Self::Volume => 0,
            Self::Balanced => 1,
            Self::Interactive => 2,
        }
    }

    pub fn bonus(self) -> i32 {
        match self {
            Self::Volume => 35,
            Self::Balanced => 25,
            Self::Interactive => 45,
        }
    }

    pub fn speed_met(self, kind: usize, stats: InferenceStats) -> bool {
        let target = benchmark(kind);
        match self {
            Self::Volume => stats.rate >= target.throughput,
            Self::Interactive => stats.first_ms <= target.latency,
            Self::Balanced => target.fast_enough(stats),
        }
    }
}

impl Game {
    /// A load shortfall already reduces the number of paid calls. The extra
    /// fee applies to calls we do serve, including in the release preview.
    pub fn client_bonus(&self, api: &Api) -> i32 {
        let deal = offer(api.kind);
        if api.price != deal.price()
            || api.score < BRIEFS[api.kind].target
            || api.paying_days(self) == 0
        {
            return 0;
        }
        let stats = self.measure_for(api, self.inference[api.kind]);
        if deal.speed_met(api.kind, stats) {
            deal.bonus()
        } else {
            0
        }
    }

    // Demand starts at 115 points. Audited trials have a short sales window,
    // even after ASI. Monitoring halves future losses only.
    fn decline(&self, kind: usize, won: bool) -> (i32, i32) {
        let (points, days) = if matches!(kind, 11..=13) {
            (3, 1)
        } else if won {
            (3, 2)
        } else if kind == 10 {
            (1, 1)
        } else {
            (1, 2)
        };
        (points, days * if self.tech[8] { 2 } else { 1 })
    }

    /// Paid days for a new deployment at today's rate of decline.
    pub fn paying_term(&self, kind: usize) -> i32 {
        self.paying_term_for(kind, self.won)
    }
    fn paying_term_for(&self, kind: usize, won: bool) -> i32 {
        let (points, days) = self.decline(kind, won);
        (115 * days + points - 1) / points
    }

    /// The first ASI release changes demand even on the licensing path.
    /// Omit endpoints that have already aged out or will still be selling.
    pub fn expiring_at_asi(&self) -> usize {
        self.apis
            .iter()
            .filter(|a| {
                a.paying_days(self) > 0 && self.paying_term_for(a.kind, true) <= a.demand_age(self)
            })
            .count()
    }
}

impl Api {
    /// At half speed, each earlier unmonitored day counts twice. Keep the
    /// physical age for benchmark eligibility. A fresh-version preview uses
    /// age zero even when it shares the current deployment's brief.
    fn demand_age(&self, g: &Game) -> i32 {
        self.age + g.unmonitored_age[self.kind].min(self.age)
    }

    pub(crate) fn freshness_at(&self, g: &Game, offset: i32) -> i32 {
        let (points, days) = g.decline(self.kind, g.won);
        (115 - (self.demand_age(g) + offset) * points / days).max(0)
    }

    /// Includes today. A traffic incident or a change in the market can
    /// shorten the remaining window. Fractional dollars round down as usual.
    pub fn paying_days(&self, g: &Game) -> i32 {
        (g.paying_term(self.kind) - self.demand_age(g)).max(0)
    }
}
