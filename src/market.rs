//! Fictional accelerator exchange and short-term cloud contracts.
//!
//! Quotes are a function of the in-game date. The chart, store, transaction
//! and replay of an old save all see the same price. Only the active cloud
//! contract needs to be serialized.
use crate::{
    catalog::*,
    infrastructure::HardwareChange,
    sim::{Game, Outcome},
};
use serde::{Deserialize, Serialize};

pub const LEASE_TERM: i32 = 7;
const RENTALS: [(i32, i32); 4] = [(4, 30), (16, 100), (64, 340), (160, 720)];
pub const PRICE_FLOOR: i32 = 78;
pub const PRICE_CEILING: i32 = 132;
const NEWS_INTERVAL: i32 = 12;
const BULLETINS: [(&str, i32); 12] = [
    ("Foundries meet demand", 100),
    ("New factory adds supply", 85),
    ("Cloud firms buy up stock", 116),
    ("Refurbished GPUs arrive", 92),
    ("A chip plant pauses production", 123),
    ("Better yields cut production costs", 88),
    ("A robotics boom lifts demand", 111),
    ("Last year's chips go on sale", 80),
    ("AI labs bid for the next batch", 117),
    ("A packaging shortage hits supply", 130),
    ("A new supplier enters the market", 97),
    ("Export queues clear", 100),
];

#[derive(Clone, Copy, Debug)]
pub struct Quote {
    /// Percentage of manufacturers' undiscounted list prices.
    pub index: i32,
    pub news: &'static str,
    pub next_news: i32,
}

impl Quote {
    pub(crate) fn retail(self, list: i32) -> i32 {
        (list * self.index + 50) / 100
    }
}

/// A new supply or demand shock takes a few days to reach the retail market.
/// `day` may be before day one to populate the chart of the pre-game market.
pub fn quote(day: i32) -> Quote {
    let elapsed = day.saturating_sub(1);
    let period = elapsed.div_euclid(NEWS_INTERVAL);
    let within = elapsed.rem_euclid(NEWS_INTERVAL);
    let event = period.rem_euclid(BULLETINS.len() as i32) as usize;
    let previous = (event + BULLETINS.len() - 1) % BULLETINS.len();
    let (news, target) = BULLETINS[event];
    let baseline = BULLETINS[previous].1;
    let movement = (target - baseline) * (within + 1).min(5) / 5;
    let noise = [0, 1, -2, 3, -1, 0, 2, -1, 1, -3, 0][elapsed.rem_euclid(11) as usize];
    Quote {
        index: (baseline + movement + noise).clamp(PRICE_FLOOR, PRICE_CEILING),
        news,
        next_news: day.saturating_add(NEWS_INTERVAL - within),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HardwareGate {
    Office(usize),
    Project(usize),
    Research(usize),
    Unknown,
}

impl HardwareGate {
    pub fn reason(self) -> String {
        match self {
            Self::Office(i) => format!("Move to {}", OFFICES[i]),
            Self::Project(7) => "Frontier or hybrid".into(),
            Self::Project(9) => "Hybrid or agent".into(),
            Self::Project(i) => format!("Pass {}", BRIEFS[i].title),
            Self::Research(i) => format!("Research {}", TECH[i].name),
            Self::Unknown => "Unknown machine.".into(),
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Market {
    pub lease_days: i32,
    units: i32,
    rate: i32,
}

// Utility and support costs stay fixed. Only a third of a rental is exposed
// to the GPU price, making it less volatile than buying hardware outright.
fn rental_rate(base: i32, index: i32) -> i32 {
    (base * (200 + index) + 150) / 300
}

impl Market {
    /// Called *after* the outgoing day's work and bill have been accounted for.
    pub fn advance(&mut self) {
        if self.lease_days > 0 {
            self.lease_days -= 1;
            if self.lease_days == 0 {
                *self = Self::default();
            }
        }
    }

    pub fn valid(&self) -> bool {
        if self.lease_days == 0 {
            return self.units == 0 && self.rate == 0;
        }
        (1..=LEASE_TERM).contains(&self.lease_days)
            && RENTALS.iter().any(|&(units, base)| {
                self.units == units
                    && (rental_rate(base, PRICE_FLOOR)..=rental_rate(base, PRICE_CEILING))
                        .contains(&self.rate)
            })
    }
}

impl Game {
    pub fn cloud(&self) -> i32 {
        self.market.units
    }

    pub fn cloud_cost(&self) -> i32 {
        self.market.rate
    }

    /// Daily rent and capacity are locked when the contract is signed, even
    /// across a price change, a hardware upgrade or a move to a bigger office.
    pub fn cloud_offer(&self) -> (i32, i32) {
        let tier = if self.frontier_scale() {
            3
        } else {
            self.office
        };
        let (units, base) = RENTALS[tier];
        (units, rental_rate(base, quote(self.day).index))
    }

    /// 0 releases capacity before the next bill. 1 starts a seven-day burst.
    pub fn lease(&mut self, choice: usize) -> Outcome {
        match (choice, self.market.lease_days > 0) {
            (0, true) => {
                self.market = Market::default();
                Ok(self.note("Returned rented capacity. Billing stopped."))
            }
            (1, false) => {
                let (units, rate) = self.cloud_offer();
                if self.cash < rate {
                    return Err("Keep enough cash for the first day of cloud service.".into());
                }
                self.market = Market {
                    lease_days: LEASE_TERM,
                    units,
                    rate,
                };
                Ok(self.note(format!(
                    "Rented {units} CU at ${rate}/day for {LEASE_TERM} days."
                )))
            }
            (0, false) => Err("No active cloud rental.".into()),
            (1, true) => Err("Return the current rental first.".into()),
            _ => Err("Unknown cloud contract.".into()),
        }
    }

    pub fn hardware_gate(&self, kind: usize) -> Option<HardwareGate> {
        let (tech, milestone) = match kind {
            0 | 1 => return None,
            2 => (3, None),                                  // Parallel training
            3 => (4, None),                                  // Fast interconnects
            4 => (5, (!self.frontier_scale()).then_some(7)), // Either architecture
            5 => (5, if self.passed(10) { None } else { Some(9) }), // Hybrid or research agent
            6 => (5, Some(12)),                              // AGI candidate
            _ => return Some(HardwareGate::Unknown),
        };
        let floor = if kind >= 4 { 2 } else { 1 };
        if self.office < floor {
            return Some(HardwareGate::Office(floor));
        }
        if let Some(brief) = milestone
            && !self.passed(brief)
        {
            return Some(HardwareGate::Project(brief));
        }
        (!self.tech[tech]).then_some(HardwareGate::Research(tech))
    }

    pub fn hardware_lock(&self, kind: usize) -> Option<String> {
        self.hardware_gate(kind).map(HardwareGate::reason)
    }

    /// A guaranteed manufacturer trade-in of half list protects old hardware
    /// against price drops. Even at the market floor the buyer pays more than
    /// its future trade-in credit, and rigs may only be upgraded.
    pub fn trade_in(&self, slot: usize) -> i32 {
        self.machine_value(slot) / 2
    }

    pub fn kit_cost(&self, kind: usize, slot: usize) -> i32 {
        let retail = quote(self.day).retail(COST[kind]);
        (retail - self.trade_in(slot)).max(0)
    }

    pub fn proposed_purchase(&self, kind: usize, slot: usize) -> Result<HardwareChange, String> {
        if let Some(reason) = self.hardware_lock(kind) {
            return Err(reason);
        }
        if slot >= SLOTS[self.office] || slot > self.rigs.len() {
            return Err("Select an installed machine or the next empty slot.".into());
        }
        if self
            .rigs
            .get(slot)
            .is_some_and(|&old| old >= kind || self.machine_cu(slot) >= POWER[kind])
        {
            return Err("Choose a faster machine for this slot.".into());
        }
        let draw = self.draw_after(slot, kind);
        if draw > self.supply() {
            return Err(format!(
                "Need {draw} kW. Your server room supports {} kW.",
                self.supply()
            ));
        }
        self.checked_hardware(self.kit_cost(kind, slot), |g| {
            g.reset_cards(slot);
            if slot == g.rigs.len() {
                g.rigs.push(kind);
            } else {
                g.rigs[slot] = kind;
            }
        })
    }

    /// Hardware and workload limits, excluding affordability.
    pub fn purchase_lock(&self, kind: usize, slot: usize) -> Option<String> {
        self.proposed_purchase(kind, slot).err()
    }

    pub fn buy(&mut self, kind: usize, slot: usize) -> Outcome {
        let price = self.proposed_purchase(kind, slot)?.install(self)?;
        Ok(self.note(format!("Installed {} for ${price}.", KIT[kind])))
    }
}
