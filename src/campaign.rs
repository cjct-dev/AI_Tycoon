//! The project graph and management choices. None of the project scores,
//! especially the fictional RSI, AGI and ASI trials, are real-world criteria.
use crate::{
    catalog::{BRIEFS, ORDER, TECH},
    serving::API_LIMIT,
    sim::{Game, Plan, Run},
};

mod designs;
mod release;
mod reviews;

pub use designs::Architecture;

impl Game {
    pub fn passed(&self, kind: usize) -> bool {
        BRIEFS
            .get(kind)
            .is_some_and(|b| self.best[kind] >= b.target && (b.safety == 0 || self.cleared[kind]))
    }
    pub fn completed(&self) -> usize {
        ORDER.iter().filter(|&&i| self.passed(i)).count()
    }
    /// Prefer a project ready to run over forcing the player down a research
    /// branch they have not chosen yet. If none is ready, guide the next unlock.
    pub fn goal(&self) -> usize {
        if self.won {
            return self.challenge().0;
        }
        if self.tutorial >= 2
            && let Some(target) = self.pinned()
            && let Some(&next) = self.path_to(target).first()
        {
            return next;
        }
        let mut remaining = ORDER.iter().copied().filter(|&i| !self.passed(i));
        remaining
            .clone()
            .find(|&i| self.lock(i).is_none() || self.program_ready(i))
            .or_else(|| {
                remaining
                    .clone()
                    .find(|&i| self.prerequisite(i).is_none() && self.requires(i).is_none())
            })
            .or_else(|| remaining.next())
            .unwrap_or(13)
    }
    /// Every group is required, but a group may have several alternatives.
    pub fn requirements(kind: usize) -> &'static [&'static [usize]] {
        BRIEFS.get(kind).map_or(&[], |b| b.needs)
    }
    pub fn missing_domain(&self, kind: usize) -> Option<&'static [usize]> {
        Self::requirements(kind)
            .iter()
            .copied()
            .find(|group| !group.iter().any(|&id| self.passed(id)))
    }
    pub fn prerequisite(&self, kind: usize) -> Option<usize> {
        self.missing_domain(kind)?
            .iter()
            .copied()
            .min_by_key(|&id| {
                let b = &BRIEFS[id];
                (
                    self.prerequisite(id).is_some(),
                    self.requires(id).is_some(),
                    b.units,
                )
            })
    }
    /// Return the earliest unmet prerequisite, not a locked child technology.
    pub fn requires(&self, kind: usize) -> Option<usize> {
        let mut id = BRIEFS[kind]
            .research
            .iter()
            .copied()
            .find(|&i| !self.tech[i])?;
        while let Some(parent) = TECH[id].parent
            && !self.tech[parent]
        {
            id = parent
        }
        Some(id)
    }
    pub fn lock(&self, kind: usize) -> Option<String> {
        let Some(b) = BRIEFS.get(kind) else {
            return Some("Unknown brief.".into());
        };
        if self.jobs().any(|r| r.plan.kind == kind) {
            return Some("Already running".into());
        }
        if self.jobs().count() >= crate::work::MAX_RUNS {
            return Some("All project teams busy".into());
        }
        // An older lab can repeat a signed-off model even if its path
        // through the project graph now has different prerequisites.
        if !self.passed(kind)
            && let Some(group) = self.missing_domain(kind)
        {
            if group.len() > 1 {
                return Some(
                    match (kind, group[0]) {
                        (4, _) => "Need text or search",
                        (16, _) => "Need email or OCR",
                        (7, _) => "Need code or captioning",
                        (10, 7) => "Need routing or hybrid",
                        (10, 8) => "Need dispatch or code",
                        (12, 2) => "Need vision or OCR",
                        (12, 3) => "Need speech or voice",
                        (12, _) => "Need code, image or scene",
                        (9, _) => "Need search, support or speech",
                        (10, _) => "Need code or search",
                        (17, _) => "Need support or search",
                        _ => "Need search or support",
                    }
                    .into(),
                );
            }
            return Some(format!("Pass {}", BRIEFS[group[0]].title));
        }
        if let Some(id) = self.requires(kind) {
            return Some(format!("Research {}", TECH[id].name));
        }
        if self.needs_program(kind) {
            return Some("Prove the design in R&D".into());
        }
        if self.team.len() < b.people {
            return Some(format!("Hire a team of {}", b.people));
        }
        if self.raw() < b.units {
            if self.needs_power(kind) {
                return Some("Upgrade power & cooling".into());
            }
            return Some(format!("Install {} CU", b.units));
        }
        self.team_lock(kind, self.planning_team())
    }
    /// After the council the lab can start from reference checkpoints.
    fn first_campaign_penalty(&self, base: i32) -> i32 {
        if self.won { (base - 10).max(0) } else { base }
    }
    pub fn quality(&self, p: Plan) -> i32 {
        self.quality_with(p, self.planning_team())
    }
    pub(crate) fn quality_with(&self, p: Plan, staff: crate::work::Staff) -> i32 {
        let difficulty: i32 = match p.kind {
            4 => 10,
            5 | 17 => 13,
            6 => 15,
            7 => 19,
            9 => 20,
            10 => 23,
            11 => 25,
            12 => 26,
            13 => 27,
            _ => 0,
        };
        (66 + 2 * self.team_skill(staff, 0)
            + self.team_skill(staff, 1).min(5) * 2
            + self.team_skill(staff, 2).min(6)
            + self.team_skill(staff, 3).min(5)
            + p.example_score()
            + crate::assignments::LABEL_BONUS * i32::from(p.curated && self.benefit_days(1) > 0)
            + 3 * i32::from(self.validated_design(p.kind) == Some(p.arch))
            + p.design().score
            + p.training().score
            - self.first_campaign_penalty(difficulty))
        .clamp(1, 99)
    }
    pub fn assurance(&self, p: Plan) -> i32 {
        self.assurance_with(p, self.planning_team())
    }
    pub(crate) fn assurance_with(&self, p: Plan, staff: crate::work::Staff) -> i32 {
        let difficulty: i32 = match p.kind {
            10 => 22,
            11 => 28,
            12 => 31,
            13 => 33,
            _ => 0,
        };
        (36 + self.team_skill(staff, 0) * 2
            + self.team_skill(staff, 3).min(6) * 5
            + self.team_skill(staff, 4).min(4) * 3
            + self.team_skill(staff, 1).min(4) * 2
            + 4 * i32::from(p.curated)
            + 3 * i32::from(self.tech[7])
            + 4 * i32::from(self.tech[8])
            + p.design().safety
            + p.training().assurance
            + crate::fitout::AUDIT_STATION_BONUS * i32::from(self.fitout[3])
            + crate::assignments::PREFLIGHT_BONUS * i32::from(self.benefit_days(3) > 0)
            - self.first_campaign_penalty(difficulty))
        .clamp(1, 99)
    }
    pub fn due(&self, p: Plan) -> i32 {
        let days = match p.kind {
            9 => 32,
            10 => 30,
            11 => 46,
            12 => 45,
            13 => 55,
            17 => 36,
            _ => 14 + (BRIEFS[p.kind].units as f32).sqrt() as i32 * 4,
        };
        self.day + days
    }
    pub fn reward(&self, kind: usize) -> i32 {
        let base = if self.shipped[kind] > 0 {
            1
        } else {
            match kind {
                4..=6 | 17 => 4,
                7 | 9..=13 => 5,
                _ => 3,
            }
        };
        base + i32::from(self.fitout[2] && !self.passed(kind))
    }
    /// Either branch proves readiness for frontier-scale infrastructure.
    /// Regulators, lenders and cloud providers use the same milestone.
    pub fn frontier_scale(&self) -> bool {
        self.passed(7) || self.passed(9)
    }
    pub fn credit_limit(&self) -> i32 {
        if self.debt > 0 {
            self.debt
        } else if self.passed(12) {
            350_000
        } else if self.frontier_scale() {
            100_000
        } else {
            [4_000, 12_000, 40_000][self.office]
        }
    }
    pub fn can_host(&self, r: &Run) -> bool {
        (r.brief().safety == 0 || r.passed())
            && self.deployment_fit(&r.plan, r.student).fits()
            && (self.apis.len() < API_LIMIT || self.apis.iter().any(|a| a.kind == r.plan.kind))
    }
}
