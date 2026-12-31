//! Optional goals reward different paths without changing the economy.
//! Count real releases, not today's open projects or papers read from a rival.
use crate::{catalog::BRIEFS, sim::Game};

pub const SPRINT_DAY: i32 = 750;
pub const FOCUS_LIMIT: usize = 10;
pub const OPEN_DAY: i32 = 1100;
pub const FIRSTS: usize = 10;
pub const WEEK_MODELS: usize = 3;
pub const WEEK_PAPERS: usize = 2;
pub const NAMES: [&str; 4] = [
    "Frontier sprint",
    "Focused lab",
    "Open science",
    "Launch week",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Earned(i32),
    Active,
    Closed,
}

#[derive(Clone, Copy, Debug)]
pub struct Progress {
    pub week_models: usize,
    pub week_papers: usize,
    pub firsts: usize,
    pub remaining_races: usize,
}

impl Game {
    pub fn challenges(&self) -> Progress {
        let this_week = |day| day > 0 && (self.day - 6..=self.day).contains(&day);
        Progress {
            week_models: self
                .library
                .models
                .iter()
                .filter(|model| this_week(model.day))
                .count(),
            week_papers: self
                .papers
                .published
                .iter()
                .filter(|&&day| this_week(day))
                .count(),
            firsts: self.first.iter().filter(|&&first| first).count(),
            remaining_races: (0..BRIEFS.len())
                .filter(|&id| !self.passed(id) && self.rival_day(id).is_some_and(|d| self.day < d))
                .count(),
        }
    }

    pub fn challenge_status(&self) -> [Status; NAMES.len()] {
        let progress = self.challenges();
        let remaining = self.tech.iter().filter(|&&known| !known).count();
        let closed = [
            self.won || self.day > SPRINT_DAY,
            self.won || self.minimum_portfolio() > FOCUS_LIMIT,
            self.day > OPEN_DAY || progress.firsts + progress.remaining_races < FIRSTS,
            progress.week_papers + remaining < WEEK_PAPERS,
        ];
        std::array::from_fn(|i| match self.company.medals[i] {
            d if d > 0 => Status::Earned(d),
            _ if closed[i] => Status::Closed,
            _ => Status::Active,
        })
    }

    // Only the actual crossing of the finish line qualifies for the first
    // two. Never guess a veteran save's first ASI date or portfolio size.
    pub(crate) fn check_challenges(&mut self, first_asi: bool) {
        let p = self.challenges();
        let met = [
            first_asi && self.day <= SPRINT_DAY,
            first_asi && self.completed() == FOCUS_LIMIT,
            self.day <= OPEN_DAY
                && self.debt == 0
                && self.library.repositories.len() == BRIEFS.len()
                && p.firsts >= FIRSTS,
            p.week_models >= WEEK_MODELS && p.week_papers >= WEEK_PAPERS,
        ];
        for (i, unlocked) in met.into_iter().enumerate() {
            if unlocked && self.company.medals[i] == 0 {
                self.company.medals[i] = self.day;
                self.note(format!("Challenge medal earned! {}", NAMES[i]));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::community::Version;

    fn deliver(g: &mut Game, kind: usize) {
        let score = BRIEFS[kind].target;
        g.best[kind] = score;
        g.cleared[kind] = true;
        g.shipped[kind] += 1;
        g.library.remember(Version {
            day: g.day,
            kind,
            number: g.shipped[kind],
            score,
            arch: 0,
            student: false,
            assurance: 95,
        });
        g.check_challenges(false);
    }

    #[test]
    fn paid_jobs_are_distinct_and_papers_must_be_authored_within_seven_days() {
        let mut g = Game {
            day: 12,
            ..Game::default()
        };
        deliver(&mut g, 0);
        g.day = 18;
        for i in [1, 1, 2] {
            deliver(&mut g, i);
        }
        assert_eq!(g.challenges().week_models, 3);
        g.papers.read[0] = 18;
        g.tech[0] = true;
        g.papers.ready[1] = 18;
        g.publish_paper(1).unwrap();
        assert_eq!(g.company.medals[3], 0);
        g.day = 19;
        g.papers.ready[2] = 19;
        g.publish_paper(2).unwrap();
        assert_eq!(g.challenges().week_models, 2);
        assert_eq!(g.company.medals[3], 0);
        deliver(&mut g, 0);
        assert_eq!(g.company.medals[3], 19);
        g.day = 80;
        assert_eq!(g.challenge_status()[3], Status::Earned(19));
        assert_eq!(g.company.medal_count(), 1);
    }

    #[test]
    fn the_short_route_closes_as_soon_as_ten_distinct_projects_are_impossible() {
        let mut g = Game::default();
        assert_eq!(g.challenge_status(), [Status::Active; 4]);
        assert_eq!(g.minimum_portfolio(), FOCUS_LIMIT);
        deliver(&mut g, 0);
        assert_eq!(g.challenge_status()[1], Status::Active);
        deliver(&mut g, 1);
        assert_eq!(g.minimum_portfolio(), 11);
        assert_eq!(g.challenge_status()[1], Status::Closed);
        g.day = SPRINT_DAY;
        assert_eq!(g.challenge_status()[0], Status::Active);
        g.day += 1;
        assert_eq!(g.challenge_status()[0], Status::Closed);
        assert_eq!(g.challenge_status()[2], Status::Closed);
        g.tech.fill(true);
        assert_eq!(g.challenge_status()[3], Status::Closed);
    }

    #[test]
    fn a_paid_off_bridge_loan_qualifies_but_cannot_retroactively_meet_a_deadline() {
        let mut g = Game {
            day: OPEN_DAY,
            cash: 8_000_000,
            debt: 100_000,
            ..Game::default()
        };
        for kind in 0..BRIEFS.len() {
            deliver(&mut g, kind);
            g.first[kind] = g.rival_day(kind).is_some();
            g.open_archive(kind).unwrap();
        }
        assert_eq!(g.company.medal_count(), 0);
        let mut late = g.clone();
        late.day += 1;
        late.finance().unwrap();
        assert_eq!(late.challenge_status()[2], Status::Closed);
        g.finance().unwrap();
        assert_eq!(g.challenge_status()[2], Status::Earned(OPEN_DAY));
        g.finance().unwrap();
        assert_eq!(g.company.medals[2], OPEN_DAY);
    }
}
