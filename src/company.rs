//! Your lab's identity and commemorative trophies. Recognition never changes
//! cash or a model's score. A trophy remembers the first day it was earned.
use crate::{
    catalog::NAMES,
    sim::{Game, Outcome},
};
use serde::{Deserialize, Serialize};

pub const LOGOS: [usize; 8] = [7, 12, 3, 11, 2, 10, 4, 6];
pub const NAME_LIMIT: usize = 16;
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum Lighting {
    #[default]
    Auto,
    Daylight,
    Evening,
}
impl Lighting {
    pub fn next(self) -> Self {
        match self {
            Self::Auto => Self::Daylight,
            Self::Daylight => Self::Evening,
            Self::Evening => Self::Auto,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Automatic",
            Self::Daylight => "Daylight",
            Self::Evening => "Evening",
        }
    }
    /// A visual cycle across a 120-day season. Changing the lights has no
    /// economic effect. A two-second game day would flicker distractingly.
    pub fn dusk(self, day: i32) -> i32 {
        match self {
            Self::Daylight => 0,
            Self::Evening => 256,
            Self::Auto => {
                let x = (1.6 - (day.rem_euclid(120) - 60).abs() as f32 / 20.).clamp(0., 1.);
                (x * x * (3. - 2. * x) * 256.).round() as i32
            }
        }
    }
}
pub const TROPHIES: [(&str, &str); 8] = [
    ("First client", "Pass your first client brief."),
    (
        "Community builder",
        "Reach 500 downloads across all open models.",
    ),
    ("Mentor", "Train three people to level 3 or above."),
    (
        "Always online",
        "Serve every request for 20 days with four or more APIs.",
    ),
    ("Polymath", "Research every lab and inference technology."),
    ("First to market", "Beat Northline to a qualifying release."),
    ("Beyond the frontier", "Pass the final ASI scenario."),
    (
        "Gold standard",
        "Fulfil 36 service contracts after the campaign.",
    ),
];

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Company {
    pub name: String,
    pub logo: usize,
    pub lighting: Lighting,
    pub target: Option<usize>,
    pub awards: [i32; TROPHIES.len()],
    pub medals: [i32; crate::challenges::NAMES.len()],
    pub display: Option<usize>,
    pub uptime: i32,
}
impl Default for Company {
    fn default() -> Self {
        Self {
            name: "Frontier Lab".into(),
            logo: 0,
            lighting: Lighting::Auto,
            target: None,
            awards: [0; TROPHIES.len()],
            medals: [0; crate::challenges::NAMES.len()],
            display: None,
            uptime: 0,
        }
    }
}

pub fn permitted(c: char) -> bool {
    c.is_ascii_alphanumeric() || " -._+&'!".contains(c)
}
fn valid_name(s: &str) -> bool {
    !s.trim().is_empty() && s.len() <= NAME_LIMIT && s.chars().all(permitted)
}
impl Company {
    pub fn valid(&self, day: i32) -> bool {
        valid_name(&self.name)
            && self
                .target
                .is_none_or(|id| id < crate::catalog::BRIEFS.len())
            && self.logo < LOGOS.len()
            && (0..=20).contains(&self.uptime)
            && self
                .awards
                .iter()
                .chain(&self.medals)
                .all(|&d| (0..=day).contains(&d))
            && self
                .display
                .is_none_or(|id| self.awards.get(id).is_some_and(|&d| d > 0))
    }
    pub fn count(&self) -> usize {
        self.awards.iter().filter(|&&d| d > 0).count()
    }
    pub fn medal_count(&self) -> usize {
        self.medals.iter().filter(|&&d| d > 0).count()
    }
    pub fn shown(&self) -> Option<usize> {
        self.display.or_else(|| {
            self.awards
                .iter()
                .enumerate()
                .filter(|&(_, d)| *d > 0)
                .max_by_key(|&(_, d)| *d)
                .map(|(n, _)| n)
        })
    }
    pub(crate) fn service_day(&mut self, full: bool) {
        self.uptime = if full { (self.uptime + 1).min(20) } else { 0 };
    }
}
impl Game {
    pub fn can_change_founder(&self) -> bool {
        self.team.len() == 1 && self.alumni.is_empty() && !self.staff_busy(self.team[0].name)
    }
    pub fn rebrand(&mut self, name: &str, logo: usize, founder: usize) -> Outcome {
        let name = name.trim();
        if !valid_name(name) || logo >= LOGOS.len() {
            return Err("Choose a name with 1 to 16 letters or numbers.".into());
        }
        if founder >= crate::catalog::FOUNDERS
            || founder != self.team[0].name && !self.can_change_founder()
        {
            return Err("Choose your founder before hiring and while off duty.".into());
        }
        self.company.name = name.to_string();
        self.company.logo = logo;
        self.team[0].name = founder;
        Ok(format!("Welcome to {name}, {}!", NAMES[founder]))
    }
    pub fn showcase(&mut self, id: Option<usize>) -> Outcome {
        if id.is_some_and(|id| self.company.awards.get(id).is_none_or(|&d| d == 0)) {
            return Err("Complete the goal to display this trophy.".into());
        }
        self.company.display = id;
        Ok("Trophy display updated.".into())
    }
    /// Called at the end of a player transaction and after daily settlement.
    /// Loading a lab started before the trophy case also runs this once.
    pub fn recognize(&mut self) -> Option<usize> {
        let goals = [
            self.completed() > 0,
            self.library.downloads() >= 500,
            self.team.iter().filter(|p| p.level >= 3).count() >= 3,
            self.company.uptime >= 20,
            self.tech.iter().all(|&v| v),
            self.first.iter().any(|&v| v),
            self.won,
            self.wins >= 36,
        ];
        let mut latest = None;
        for (id, met) in goals.into_iter().enumerate() {
            if met && self.company.awards[id] == 0 {
                self.company.awards[id] = self.day;
                latest = Some(id);
            }
        }
        latest
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Api;
    #[test]
    fn founder_can_take_any_of_the_eight_desks() {
        for id in 0..8 {
            let mut g = Game {
                cash: 200_000,
                ..Game::default()
            };
            assert!(g.rebrand("  ", 0, id).is_err());
            assert!(g.rebrand("bad\nname", 0, id).is_err());
            g.rebrand("Cloud 9", id, id).unwrap();
            assert_eq!(g.team[0].name, id);
            g.teach(0).unwrap();
            assert!(g.rebrand("New", 0, (id + 1) % 8).is_err());
            g.expand().unwrap();
            g.expand().unwrap();
            for i in 1..8 {
                g.hire(1 + i % 4).unwrap();
            }
            assert_eq!(g.team.len(), 8);
            assert_eq!(g.idle_staff().count_ones(), 7); // Founder is still studying.
            assert_eq!(
                g.team
                    .iter()
                    .map(|p| p.name)
                    .collect::<std::collections::BTreeSet<_>>()
                    .len(),
                8
            );
            assert!(g.assignments_valid() && g.company.valid(g.day));
        }
    }
    #[test]
    fn service_trophy_needs_a_real_unbroken_streak_and_survives_retirement() {
        let mut g = Game {
            rigs: vec![6],
            next_event: 1000,
            ..Default::default()
        };
        for kind in 0..4 {
            g.apis.push(Api {
                kind,
                arch: 0,
                age: 0,
                score: 85,
                price: 1,
                student: false,
                compact: false,
            });
        }
        for _ in 0..19 {
            g.tick();
            assert_eq!(g.recognize(), None)
        }
        g.rigs[0] = 0;
        g.tick();
        assert_eq!(g.company.uptime, 0);
        assert!(g.showcase(Some(3)).is_err());
        g.rigs[0] = 6;
        for _ in 0..20 {
            g.tick()
        }
        assert_eq!(g.recognize(), Some(3));
        let day = g.day;
        g.apis.clear();
        g.tick();
        assert_eq!(g.recognize(), None);
        assert_eq!(g.company.shown(), Some(3));
        assert_eq!(g.company.awards[3], day);
    }
}
