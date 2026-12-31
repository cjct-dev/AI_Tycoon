//! Stable seating, power and utility footprints in the cutaway offices.
//! Moves change the display order only. No cash or capacity is manufactured.
use crate::{
    catalog::{DESKS, SLOTS},
    sim::{Game, Outcome},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub enum Zone {
    #[default]
    Desks,
    Machines,
    Racks,
    Facilities,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Layout {
    desks: [usize; 8],
    machines: [usize; 6],
    racks: [usize; 6],
    facilities: [usize; 3],
    facing: [bool; 8],
    pub centered: bool,
}

impl Default for Layout {
    fn default() -> Self {
        Self {
            desks: std::array::from_fn(|i| i),
            machines: std::array::from_fn(|i| i),
            racks: std::array::from_fn(|i| i),
            facilities: std::array::from_fn(|i| i),
            facing: [false; 8],
            centered: true,
        }
    }
}
impl Layout {
    fn slots(&self, zone: Zone) -> &[usize] {
        match zone {
            Zone::Desks => &self.desks,
            Zone::Machines => &self.machines,
            Zone::Racks => &self.racks,
            Zone::Facilities => &self.facilities,
        }
    }
    pub fn at(&self, zone: Zone, item: usize) -> usize {
        self.slots(zone)[item]
    }
    pub fn item(&self, zone: Zone, pad: usize) -> Option<usize> {
        self.slots(zone).iter().position(|&i| i == pad)
    }
    pub fn mirror(&self, seat: usize) -> bool {
        self.facing[seat]
    }
}

impl Game {
    pub fn pads(&self, zone: Zone) -> usize {
        match zone {
            Zone::Desks => DESKS[self.office],
            Zone::Machines => SLOTS[self.office],
            Zone::Racks => {
                if self.office == 0 {
                    0
                } else {
                    SLOTS[self.office]
                }
            }
            Zone::Facilities => self.space(),
        }
    }
    pub fn occupants(&self, zone: Zone) -> usize {
        match zone {
            Zone::Desks => self.team.len(),
            Zone::Machines => self.rigs.iter().filter(|&&k| k < 2).count(),
            Zone::Racks => self.rigs.iter().filter(|&&k| k >= 2).count(),
            Zone::Facilities => self.built(),
        }
    }
    /// A circuit has both an office position and a server position, only
    /// one occupied at a time. Refitting a PC must never move a neighbour.
    pub fn occupant_at(&self, zone: Zone, pad: usize) -> Option<usize> {
        if pad >= self.pads(zone) {
            return None;
        }
        let index = self.layout.item(zone, pad)?;
        match zone {
            Zone::Machines => self.pc(index).then_some(index),
            Zone::Racks => self
                .rigs
                .get(index)
                .is_some_and(|&k| k >= 2)
                .then_some(index),
            _ => (index < self.occupants(zone)).then_some(index),
        }
    }
    pub fn valid_layout(&self) -> bool {
        [Zone::Desks, Zone::Machines, Zone::Racks, Zone::Facilities]
            .iter()
            .all(|&z| {
                let count = self.pads(z);
                let order = self.layout.slots(z);
                order.iter().enumerate().all(|(i, &n)| {
                    if i >= count {
                        n == i
                    } else {
                        n < count && !order[..i].contains(&n)
                    }
                })
            })
    }
    pub fn arrange(&mut self, zone: Zone, from: usize, to: usize) -> Outcome {
        if from >= self.pads(zone) || to >= self.pads(zone) {
            return Err("Choose a marked position.".into());
        }
        let i = self.layout.item(zone, from).unwrap();
        let j = self.layout.item(zone, to).unwrap();
        let swap = self.occupant_at(zone, to).is_some();
        if self.occupant_at(zone, from).is_none() {
            return Err("Select a placed item first.".into());
        }
        match zone {
            Zone::Desks => {
                self.layout.desks.swap(i, j);
                self.layout.centered = false;
            }
            Zone::Machines => self.layout.machines.swap(i, j),
            Zone::Racks => self.layout.racks.swap(i, j),
            Zone::Facilities => self.layout.facilities.swap(i, j),
        }
        Ok(if swap { "Swapped positions." } else { "Moved." }.into())
    }
    pub fn turn_desk(&mut self, pad: usize) -> Outcome {
        if self
            .layout
            .item(Zone::Desks, pad)
            .is_none_or(|i| i >= self.team.len())
        {
            return Err("Select a desk first.".into());
        }
        self.layout.facing[pad] = !self.layout.facing[pad];
        Ok("Desk rotated.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rearrangement_preserves_jobs_and_grows_with_the_lab() {
        let mut g = Game::default();
        assert!(g.arrange(Zone::Machines, 1, 0).is_err());
        assert!(g.arrange(Zone::Desks, 0, 3).is_err());
        g.arrange(Zone::Desks, 0, 1).unwrap();
        g.turn_desk(1).unwrap();
        assert_eq!(g.layout.item(Zone::Desks, 1), Some(0));
        g.hire(1).unwrap();
        g.cash = 100000;
        g.expand().unwrap();
        assert!(g.valid_layout());
        g.arrange(Zone::Desks, 1, 3).unwrap();
        g.arrange(Zone::Machines, 0, 3).unwrap();
        assert_eq!(g.raw(), 1);
        assert_eq!(g.skill(1), 1);
        assert!(g.valid_layout());
        g.layout.desks[0] = g.layout.desks[1];
        assert!(!g.valid_layout());
    }
}
