//! Space and capital are competing constraints, independent of compute slots.
use crate::sim::{Game, Outcome};
pub const AUDIT_STATION_BONUS: i32 = 3;

pub struct Facility {
    pub name: &'static str,
    pub cost: i32,
    pub benefit: &'static str,
    pub description: &'static str,
}
pub const FACILITIES: [Facility; 4] = [
    Facility {
        name: "Study library",
        cost: 1_500,
        benefit: "3-day courses",
        description: "Give the team access to course materials. Training takes three days instead of five.",
    },
    Facility {
        name: "Cooling plant",
        cost: 5_500,
        benefit: "20% off power",
        description: "Recover heat from local machines. Cloud providers still bill at their usual rates.",
    },
    Facility {
        name: "Prototype bench",
        cost: 3_800,
        benefit: "+1 research point",
        description: "Run small experiments between projects. Earn an extra point the first time you pass each brief.",
    },
    Facility {
        name: "Audit station",
        cost: 18_000,
        benefit: "+3 assurance",
        description: "Track evidence for reviewers. New agent and frontier trials start with higher assurance.",
    },
];
impl Game {
    pub fn space(&self) -> usize {
        self.office + 1
    }
    pub fn built(&self) -> usize {
        self.fitout.iter().filter(|&&v| v).count()
    }
    pub fn construct(&mut self, id: usize) -> Outcome {
        let Some(item) = FACILITIES.get(id) else {
            return Err("Choose an upgrade.".into());
        };
        if self.fitout[id] {
            return Err("Already installed.".into());
        }
        if self.built() >= self.space() {
            return Err("Make room by selling a facility or moving offices.".into());
        }
        self.spend(item.cost)?;
        self.fitout[id] = true;
        Ok(self.note(format!("Installed {}. {}.", item.name, item.benefit)))
    }
    pub fn dismantle(&mut self, id: usize) -> Outcome {
        let Some(item) = FACILITIES.get(id) else {
            return Err("Choose a facility.".into());
        };
        if !self.fitout[id] {
            return Err("No facility to sell.".into());
        }
        self.fitout[id] = false;
        let credit = item.cost / 2;
        self.cash = self.cash.saturating_add(credit);
        Ok(self.note(format!("Sold {} for ${credit}.", item.name)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn facilities_share_space_and_change_active_systems() {
        let mut g = Game::default();
        let initial = g.cash;
        g.construct(0).unwrap();
        g.teach(0).unwrap();
        assert_eq!(g.team[0].course, 3);
        assert!(g.construct(2).is_err());
        g.dismantle(0).unwrap();
        assert_eq!(g.cash, initial - 450 - 750);
        assert_eq!(g.team[0].course, 3);
        assert_eq!(g.course_days(), 5);
        g.cash = 99_000;
        g.expand().unwrap();
        g.expand().unwrap();
        g.construct(1).unwrap();
        g.construct(2).unwrap();
        let assurance = g.assurance(Default::default());
        g.construct(3).unwrap();
        assert_eq!(g.assurance(Default::default()), assurance + 3);
        assert_eq!(g.power_rate(100), 80);
        assert_eq!(g.reward(0), 4);
        assert!(g.construct(0).is_err());
        assert!(g.dismantle(0).is_err());
    }
}
