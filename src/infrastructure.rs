//! Workstations use PCIe cards. Server enclosures use a separate, provisioned
//! power and cooling budget. Values are scaled for a game day, not hardware
//! shopping advice. A CU is throughput, not a quantity of memory.
use crate::{
    catalog::{BRIEFS, COST, KIT, POWER, SLOTS, WATTS},
    market::quote,
    memory::Placement,
    sim::{Game, Outcome},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy)]
pub struct Card {
    pub name: &'static str,
    pub gb: u32,
    pub watts: u32,
    pub cu: i32,
    pub list: i32,
    pub daily: i32,
}
impl Card {
    pub fn trade_in(self) -> i32 {
        self.list / 2
    }
}
pub const CARDS: [Card; 3] = [
    Card {
        name: "Pico 6",
        gb: 6,
        watts: 110,
        cu: 1,
        list: 310,
        daily: 3,
    },
    Card {
        name: "Studio 12",
        gb: 12,
        watts: 175,
        cu: 2,
        list: 690,
        daily: 6,
    },
    Card {
        name: "Pro 24",
        gb: 24,
        watts: 280,
        cu: 4,
        list: 1400,
        daily: 12,
    },
];
pub const SOCKETS: [usize; 2] = [2, 3];
pub const PSU: [u32; 2] = [350, 750]; // dedicated GPU budget after CPU, fans, drives
const FACTORY: [usize; 2] = [0, 2];
pub const RACK_KW: [u32; 7] = [0, 0, 2, 6, 12, 24, 56];
pub const RACK_GB: [u32; 7] = [0, 0, 24, 40, 80, 96, 144];
pub const DEVICES: [usize; 7] = [1, 1, 4, 8, 8, 16, 32];
pub const FEED: [[u32; 4]; 3] = [[0; 4], [8, 16, 24, 0], [32, 64, 128, 360]];
pub const FEED_NAMES: [&str; 4] = [
    "Air cooling",
    "Contained aisle",
    "Liquid loop",
    "Dual feeds",
];
pub const UPGRADE: [i32; 4] = [0, 7_500, 32_000, 120_000];
pub const SERVICE: [i32; 4] = [0, 30, 100, 240];
pub type Sockets = [Option<usize>; 3];

#[derive(Default, Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Infrastructure {
    /// A missing entry means the factory card is still fitted.
    cards: [Option<Sockets>; 6],
    pub feed: usize,
}

/// Old deployments may already exceed the staging limit. Permit incremental
/// repairs, but never make the ratio of required to available memory worse.
pub(crate) fn worsens_memory(before: Placement, after: Placement) -> bool {
    !after.fits()
        && (before.fits()
            || u64::from(after.per_device) * u64::from(before.available)
                > u64::from(before.per_device) * u64::from(after.available))
}

/// A validated change to the fleet, including its effect on cash. A negative
/// projected balance lets the shop show the shortfall without borrowing.
pub struct HardwareChange {
    pub after: Game,
    price: i32,
}

impl HardwareChange {
    pub(crate) fn install(self, lab: &mut Game) -> Result<i32, String> {
        if self.price < 0 {
            lab.cash = self.after.cash;
        } else {
            lab.spend(self.price)?;
        }
        lab.infra = self.after.infra;
        lab.rigs = self.after.rigs;
        Ok(self.price)
    }
}

impl Game {
    /// A faster machine can have fewer devices, a different memory layout
    /// or both. Test every running workload before spending money or trading
    /// in hardware. Overbooking traffic remains a separate business choice.
    pub(crate) fn checked_hardware(
        &self,
        price: i32,
        update: impl FnOnce(&mut Game),
    ) -> Result<HardwareChange, String> {
        let mut next = self.clone();
        update(&mut next);
        let before = self.raw();
        let remaining = next.raw();
        if remaining <= self.pilot_cu() {
            return Err("The test bench needs these GPUs. Finish the pilot first.".into());
        }
        for run in self.jobs() {
            let brief = run.brief();
            if remaining < before.min(brief.units) {
                return Err(format!(
                    "{} needs {} owned CU. Finish this run first.",
                    brief.title, brief.units
                ));
            }
            if worsens_memory(self.training_fit(&run.plan), next.training_fit(&run.plan)) {
                return Err(format!(
                    "{} would exceed memory. Finish this run first.",
                    brief.title
                ));
            }
        }
        if self.tensor_devices()
            && !next.tensor_devices()
            && let Some(kind) = self.tensor_client()
        {
            return Err(format!(
                "{} uses tensor parallelism. Keep two GPUs or turn it off in Serving.",
                BRIEFS[kind].title
            ));
        }
        for api in &self.apis {
            if worsens_memory(self.inference_fit(api), next.inference_fit(api)) {
                return Err(format!(
                    "The {} API would exceed memory. Reduce its size or retire it first.",
                    BRIEFS[api.kind].title
                ));
            }
        }
        next.cash = self.cash.saturating_sub(price);
        Ok(HardwareChange { after: next, price })
    }

    pub fn sockets(&self, slot: usize) -> Sockets {
        match self.rigs.get(slot) {
            Some(&k @ 0..=1) if slot < self.infra.cards.len() => {
                self.infra.cards[slot].unwrap_or([Some(FACTORY[k]), None, None])
            }
            _ => [None; 3],
        }
    }

    pub fn pc(&self, slot: usize) -> bool {
        self.rigs.get(slot).is_some_and(|&k| k < 2)
    }

    pub fn installed_cards(&self, slot: usize) -> impl Iterator<Item = &'static Card> {
        self.sockets(slot)
            .into_iter()
            .flatten()
            .map(|id| &CARDS[id])
    }

    pub fn device_count(&self, slot: usize) -> usize {
        if self.pc(slot) {
            self.installed_cards(slot).count()
        } else {
            self.rigs.get(slot).map_or(0, |&k| DEVICES[k])
        }
    }

    pub fn pc_watts(&self, slot: usize) -> u32 {
        self.installed_cards(slot).map(|card| card.watts).sum()
    }

    pub fn machine_cu(&self, slot: usize) -> i32 {
        if self.pc(slot) {
            self.installed_cards(slot).map(|card| card.cu).sum()
        } else {
            self.rigs.get(slot).map_or(0, |&k| POWER[k])
        }
    }

    pub fn machine_gb(&self, slot: usize) -> u32 {
        if self.pc(slot) {
            self.installed_cards(slot)
                .map(|card| card.gb)
                .max()
                .unwrap_or(0)
        } else {
            self.rigs.get(slot).map_or(0, |&k| RACK_GB[k])
        }
    }

    pub fn machine_bill(&self, slot: usize) -> i32 {
        if self.pc(slot) {
            let kind = self.rigs[slot];
            let case = WATTS[kind] - CARDS[FACTORY[kind]].daily;
            case + self
                .installed_cards(slot)
                .map(|card| card.daily)
                .sum::<i32>()
        } else {
            self.rigs.get(slot).map_or(0, |&k| WATTS[k])
        }
    }

    fn case_price(kind: usize) -> i32 {
        COST[kind] - CARDS[FACTORY[kind]].list
    }

    pub(crate) fn machine_value(&self, slot: usize) -> i32 {
        if self.pc(slot) {
            let case = Self::case_price(self.rigs[slot]);
            case + self
                .installed_cards(slot)
                .map(|card| card.list)
                .sum::<i32>()
        } else {
            self.rigs.get(slot).map_or(0, |&k| COST[k])
        }
    }

    pub(crate) fn reset_cards(&mut self, slot: usize) {
        self.infra.cards[slot] = None;
    }

    /// Dollar quote including credit for just the board in the target socket.
    pub fn card_cost(&self, slot: usize, bay: usize, id: usize) -> i32 {
        let credit = self
            .sockets(slot)
            .get(bay)
            .copied()
            .flatten()
            .map_or(0, |c| CARDS[c].trade_in());
        quote(self.day).retail(CARDS[id].list) - credit
    }

    pub fn card_lock(&self, slot: usize, bay: usize, id: usize) -> Option<String> {
        if !self.pc(slot) || bay >= SOCKETS[self.rigs[slot]] || id >= CARDS.len() {
            return Some("Select a PC socket.".into());
        }
        let old = self.sockets(slot)[bay];
        if let Some(c) = old
            && id <= c
        {
            return Some(if id == c { "Installed" } else { "Slower card" }.into());
        }
        let draw = self.pc_watts(slot) - old.map_or(0, |c| CARDS[c].watts) + CARDS[id].watts;
        let budget = PSU[self.rigs[slot]];
        (draw > budget).then(|| format!("{} W over budget", draw - budget))
    }

    pub fn proposed_card(
        &self,
        slot: usize,
        bay: usize,
        id: usize,
    ) -> Result<HardwareChange, String> {
        if let Some(reason) = self.card_lock(slot, bay, id) {
            return Err(reason);
        }
        let mut cards = self.sockets(slot);
        cards[bay] = Some(id);
        self.checked_hardware(self.card_cost(slot, bay, id), |g| {
            g.infra.cards[slot] = Some(cards)
        })
    }

    pub fn fit_card(&mut self, slot: usize, bay: usize, id: usize) -> Outcome {
        let price = self.proposed_card(slot, bay, id)?.install(self)?;
        Ok(self.note(format!(
            "Fitted {} for ${price}. This PC now has {} CU.",
            CARDS[id].name,
            self.machine_cu(slot)
        )))
    }

    pub fn proposed_sale(&self, slot: usize, bay: usize) -> Result<(HardwareChange, Card), String> {
        let mut cards = self.sockets(slot);
        let Some(id) = cards.get(bay).copied().flatten() else {
            return Err("Select an installed card.".into());
        };
        if self.device_count(slot) <= 1 {
            return Err("Keep at least one GPU in each PC.".into());
        }
        cards[bay] = None;
        let card = CARDS[id];
        let change =
            self.checked_hardware(-card.trade_in(), |g| g.infra.cards[slot] = Some(cards))?;
        Ok((change, card))
    }

    pub fn sale_lock(&self, slot: usize, bay: usize) -> Option<String> {
        self.proposed_sale(slot, bay).err()
    }

    pub fn sell_card(&mut self, slot: usize, bay: usize) -> Outcome {
        let (change, card) = self.proposed_sale(slot, bay)?;
        let credit = -change.install(self)?;
        let remaining = self.raw();
        Ok(self.note(format!(
            "Sold {} for ${credit}. {remaining} CU still installed.",
            card.name
        )))
    }

    pub fn rehouse_cost(&self) -> i32 {
        Self::case_price(1) - Self::case_price(0) / 2
    }

    /// An alternative to trading the whole workstation. Keep the boards.
    pub fn rehouse(&mut self, slot: usize) -> Outcome {
        if self.rigs.get(slot) != Some(&0) {
            return Err("Select a desktop PC.".into());
        }
        let price = self.rehouse_cost();
        // Only the case changes. Keep every installed device and workload.
        self.spend(price)?;
        self.infra.cards[slot] = Some(self.sockets(slot));
        self.rigs[slot] = 1;
        Ok(self.note(format!("Moved the cards into a 750 W tower for ${price}.")))
    }

    pub fn rack_demand(&self) -> u32 {
        self.rigs.iter().map(|&k| RACK_KW[k]).sum()
    }
    pub fn supply(&self) -> u32 {
        FEED[self.office][self.infra.feed]
    }
    pub fn draw_after(&self, slot: usize, kind: usize) -> u32 {
        self.rack_demand() - self.rigs.get(slot).map_or(0, |&k| RACK_KW[k]) + RACK_KW[kind]
    }
    pub fn next_feed(&self) -> Option<usize> {
        let tier = self.infra.feed + 1;
        FEED[self.office]
            .get(tier)
            .is_some_and(|&kw| kw > 0)
            .then_some(tier)
    }
    pub fn upgrade_feed(&mut self) -> Outcome {
        let Some(next) = self.next_feed() else {
            return Err("No further room upgrades here.".into());
        };
        self.spend(UPGRADE[next])?;
        self.infra.feed = next;
        Ok(self.note(format!(
            "{} installed. The room supports {} kW.",
            FEED_NAMES[next],
            self.supply()
        )))
    }
    pub fn feed_service(&self) -> i32 {
        SERVICE[self.infra.feed]
    }

    /// Direct players to the room when a larger feed is the immediate
    /// obstacle. Do not ask for it while an available purchase can suffice.
    pub fn needs_power(&self, kind: usize) -> bool {
        let Some(b) = BRIEFS.get(kind) else {
            return false;
        };
        let owned = self.raw();
        if self.office == 0 || self.next_feed().is_none() || owned >= b.units {
            return false;
        }
        let mut blocked = false;
        for slot in 0..(self.rigs.len() + 1).min(SLOTS[self.office]) {
            let existing = self.machine_cu(slot);
            for (k, &cu) in POWER.iter().enumerate().rev() {
                if self.hardware_gate(k).is_some() || cu <= existing {
                    continue;
                }
                if self.draw_after(slot, k) <= self.supply() {
                    if owned - existing + cu >= b.units {
                        return false;
                    }
                } else {
                    blocked = true
                }
            }
        }
        blocked
    }

    pub fn device_memory(&self) -> u32 {
        (0..self.rigs.len())
            .map(|s| self.machine_gb(s))
            .max()
            .unwrap_or(0)
    }
    fn known_machines(&self) -> bool {
        self.office < FEED.len()
            && self.rigs.len() <= SLOTS[self.office]
            && self.rigs.iter().all(|&k| k < KIT.len())
    }

    pub fn valid_infrastructure(&self) -> bool {
        if !self.known_machines()
            || self.infra.feed >= SERVICE.len()
            || self.office == 0 && self.infra.feed != 0
            || self.office > 0 && self.supply() == 0
            || self.rigs.is_empty()
            || self
                .rigs
                .iter()
                .any(|&k| k >= 2 && self.office == 0 || k >= 4 && self.office < 2)
            || self.rack_demand() > self.supply()
        {
            return false;
        }
        self.infra.cards.iter().enumerate().all(|(slot, entry)| {
            let Some(cards) = entry else { return true };
            self.pc(slot)
                && cards.iter().flatten().all(|&id| id < CARDS.len())
                && cards[SOCKETS[self.rigs[slot]]..]
                    .iter()
                    .all(Option::is_none)
                && self.device_count(slot) > 0
                && self.pc_watts(slot) <= PSU[self.rigs[slot]]
        })
    }

    /// Pre-workshop saves have fixed-spec machines, sometimes even racks in
    /// the loft. Keep all purchases and grant the smallest compatible room.
    pub fn migrate_machines(&mut self) {
        if !self.known_machines() {
            return;
        }
        self.infra = Infrastructure::default();
        let room = match self.rigs.iter().max() {
            Some(4..) => 2,
            Some(2..) => 1,
            _ => 0,
        };
        self.office = self.office.max(room);
        while self.rack_demand() > self.supply() {
            let Some(t) = self.next_feed() else { break };
            self.infra.feed = t;
        }
    }
}
