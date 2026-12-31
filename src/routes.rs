//! A goal is a hint. Players may take any qualifying alternative and a
//! different team may work on a completely unrelated project at the same time.
use crate::{
    catalog::{BRIEFS, ORDER},
    sim::Game,
};

type Set = u32;

fn members(set: Set) -> impl Iterator<Item = usize> {
    ORDER.into_iter().filter(move |&id| set & (1 << id) != 0)
}

/// Keep the inclusion-minimal alternatives. Counting projects in each
/// prerequisite branch separately would double-count shared prerequisites.
fn alternatives(lab: &Game, target: usize) -> Vec<Set> {
    let mut routes: [Vec<Set>; BRIEFS.len()] = std::array::from_fn(|_| Vec::new());
    for id in ORDER {
        let mut sets = vec![0];
        if !lab.passed(id) {
            sets[0] = 1 << id;
            for &group in Game::requirements(id) {
                let mut combined: Vec<Set> = Vec::new();
                for prefix in sets {
                    for &prior in group {
                        for &suffix in &routes[prior] {
                            let set = prefix | suffix;
                            if combined.iter().any(|&old| old & !set == 0) {
                                continue;
                            }
                            combined.retain(|&old| old & set != set);
                            combined.push(set);
                        }
                    }
                }
                sets = combined;
            }
        }
        if id == target {
            return sets;
        }
        routes[id] = sets;
    }
    Vec::new()
}

impl Game {
    /// Unstarted and in-progress models both count toward a portfolio limit.
    pub fn minimum_portfolio(&self) -> usize {
        self.completed()
            + alternatives(self, 13)
                .iter()
                .map(|s| s.count_ones() as usize)
                .min()
                .unwrap_or(0)
    }

    pub fn pinned(&self) -> Option<usize> {
        self.company
            .target
            .filter(|&i| i < BRIEFS.len() && !self.won && !self.passed(i))
    }

    /// Count work in progress towards the chosen path. Among equally short
    /// routes, prefer one the lab can start, then familiar methods and lower
    /// total setup costs. This makes a useful guide, not a profit forecast.
    pub fn path_to(&self, target: usize) -> Vec<usize> {
        if target >= BRIEFS.len() || self.passed(target) {
            return Vec::new();
        }
        let active = self.jobs().fold(0, |m, r| m | 1 << r.plan.kind);
        let mut ready = 0;
        let mut known = 0;
        for id in ORDER {
            if self.requires(id).is_none() {
                known |= 1 << id;
                if self.lock(id).is_none() {
                    ready |= 1 << id;
                }
            }
        }
        let Some(route) = alternatives(self, target).into_iter().min_by_key(|&mask| {
            let pending = mask & !active;
            (
                pending.count_ones(),
                mask.count_ones(),
                pending & ready == 0,
                (pending & !known).count_ones(),
                members(pending).map(|i| BRIEFS[i].budget).sum::<i32>(),
            )
        }) else {
            return Vec::new();
        };
        let mut result: Vec<_> = members(route).collect();
        // Move one currently actionable model to the front. Its groups are
        // already satisfied, so the remaining display order stays valid.
        if let Some(pos) = result.iter().position(|&i| ready & (1 << i) != 0) {
            result[..=pos].rotate_right(1);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_model_helps_some_minimal_route_to_the_final_trial() {
        let g = Game::default();
        let mut seen = 0;
        for id in ORDER {
            assert!(
                Game::requirements(id)
                    .iter()
                    .all(|group| !group.is_empty() && group.iter().all(|j| seen & (1 << j) != 0)),
                "cycle or late prerequisite for {id}"
            );
            seen |= 1 << id;
        }
        assert_eq!(seen, (1 << BRIEFS.len()) - 1);
        let sets = alternatives(&g, 13);
        assert_eq!(sets.len(), 24);
        for (size, count) in [(10, 12), (12, 4), (13, 8)] {
            assert_eq!(
                sets.iter().filter(|m| m.count_ones() == size).count(),
                count
            );
        }
        assert_eq!(sets.iter().fold(0, |a, b| a | b), seen);
        assert_eq!(
            sets.iter().fold(seen, |a, b| a & b),
            (1 << 10) | (1 << 11) | (1 << 12) | (1 << 13)
        );
        for &mask in &sets {
            let mut lab = Game::default();
            for id in members(mask) {
                assert!(lab.missing_domain(id).is_none());
                lab.best[id] = BRIEFS[id].target;
                lab.cleared[id] = true;
            }
            assert!(lab.passed(13));
            for id in members(mask) {
                let mut other = lab.clone();
                other.cleared[id] = false;
                other.best[id] = 0;
                assert!(id == 13 || members(mask).any(|i| other.missing_domain(i).is_some()));
            }
        }
    }

    #[test]
    fn a_new_and_a_partly_completed_lab_can_pin_any_unfinished_model() {
        for target in ORDER {
            let mut lab = Game {
                tutorial: 3,
                ..Game::default()
            };
            lab.company.target = Some(target);
            let mut previous = BRIEFS.len() + 1;
            while !lab.passed(target) {
                let path = lab.path_to(target);
                assert!(path.len() < previous);
                previous = path.len();
                assert_eq!(path.last(), Some(&target));
                let id = lab.goal();
                assert_eq!(id, path[0]);
                assert!(lab.missing_domain(id).is_none());
                lab.best[id] = BRIEFS[id].target;
                lab.cleared[id] = true;
            }
            assert_eq!(lab.pinned(), None);
        }
        // The lab can choose a different audio branch without losing credit.
        let mut lab = Game::default();
        let prior = lab.path_to(12);
        let other = if prior.contains(&3) { 14 } else { 3 };
        lab.best[other] = BRIEFS[other].target;
        let path = lab.path_to(12);
        assert!(!path.contains(&3) && !path.contains(&14));
        assert_eq!(path.len() + 1, prior.len());
    }
}
