//! Open releases are distinct from publishing a paper. Keep a checkpoint for
//! every approved project, even if its payment has left the finance journal.
//! All licenses, uptake and income effects here are fictional game rules.
use crate::{
    catalog::*,
    reputation::Reason,
    sim::{Game, Outcome, Plan, Run},
};
use serde::{Deserialize, Serialize};

pub const CONTRIBUTION_THRESHOLD: i32 = 500;
pub const GROUPS: [&str; 4] = ["Data & decisions", "Images & audio", "Language", "Frontier"];

pub fn family(id: usize) -> usize {
    match id {
        0 | 1 | 8 => 0,
        2 | 3 | 14 | 15 | 17 => 1,
        4 | 5 | 6 | 16 => 2,
        _ => 3,
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Version {
    pub day: i32,
    pub number: i32,
    pub kind: usize,
    pub arch: usize,
    pub score: i32,
    pub assurance: i32,
    pub student: bool,
}
impl Version {
    pub fn from_run(r: &Run, day: i32, number: i32) -> Self {
        Self {
            day,
            number,
            kind: r.plan.kind,
            arch: r.plan.arch,
            score: r.score(),
            assurance: r.assurance,
            student: r.student,
        }
    }
    pub fn architecture(&self) -> &'static str {
        Plan {
            kind: self.kind,
            arch: self.arch,
            ..Default::default()
        }
        .design()
        .name
    }
    fn valid(&self, g: &Game) -> bool {
        self.kind < BRIEFS.len()
            && (1..=g.day).contains(&self.day)
            && (1..=g.shipped[self.kind]).contains(&self.number)
            && self.arch
                < (Plan {
                    kind: self.kind,
                    ..Default::default()
                })
                .architectures()
                .len()
            && (BRIEFS[self.kind].target..=99).contains(&self.score)
            && (BRIEFS[self.kind].safety..=99).contains(&self.assurance)
    }
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Repository {
    pub model: Version,
    pub released: i32,
    pub downloads: i32,
}
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Library {
    pub models: Vec<Version>,
    pub repositories: Vec<Repository>,
    /// Balance owed only if the player distributes the study's checkpoint.
    /// Old studies keep their original terms. Receipts may expire independently.
    royalties: [i32; BRIEFS.len()],
    /// Same ordering as release receipts. Later opening an archived model
    /// cannot rewrite the original transaction.
    pub open_receipts: Vec<bool>,
}
impl Library {
    pub fn latest(&self, kind: usize) -> Option<&Version> {
        self.models.iter().find(|m| m.kind == kind)
    }
    pub fn public(&self, kind: usize) -> Option<&Repository> {
        self.repositories.iter().find(|r| r.model.kind == kind)
    }
    pub fn valid(&self, g: &Game) -> bool {
        self.models.len() <= BRIEFS.len()
            && self.repositories.len() <= BRIEFS.len()
            && self
                .models
                .iter()
                .enumerate()
                .all(|(i, m)| m.valid(g) && !self.models[..i].iter().any(|v| v.kind == m.kind))
            && self.repositories.iter().enumerate().all(|(i, r)| {
                r.model.valid(g)
                    && self
                        .latest(r.model.kind)
                        .is_some_and(|v| v.number >= r.model.number)
                    && (r.model.day..=g.day).contains(&r.released)
                    && r.downloads >= 0
                    && !self.repositories[..i]
                        .iter()
                        .any(|v| v.model.kind == r.model.kind)
            })
            && self.open_receipts.len() <= 40
            && self.royalties.iter().enumerate().all(|(kind, &fee)| {
                fee == 0
                    || ((1..=BRIEFS[kind].fee).contains(&fee)
                        && g.published[kind]
                        && self.latest(kind).is_some_and(|m| {
                            self.public(kind).is_none_or(|r| r.model.number < m.number)
                        }))
            })
    }
    pub fn fitting_bonus(&self, id: usize) -> i32 {
        let count = self
            .repositories
            .iter()
            .filter(|r| family(r.model.kind) == family(id))
            .count();
        5 * count.min(4) as i32
    }
    pub fn bonus_after_open(&self, id: usize) -> i32 {
        (self.fitting_bonus(id) + 5 * i32::from(self.public(id).is_none())).min(20)
    }
    pub fn downloads(&self) -> i64 {
        self.repositories
            .iter()
            .map(|r| i64::from(r.downloads))
            .sum()
    }
    fn share(&mut self, model: Version, day: i32) {
        self.royalties[model.kind] = 0;
        if let Some(repo) = self
            .repositories
            .iter_mut()
            .find(|r| r.model.kind == model.kind)
        {
            repo.model = model;
            repo.released = day;
        } else {
            self.repositories.push(Repository {
                model,
                released: day,
                downloads: 0,
            })
        }
    }
    pub fn remember(&mut self, model: Version) {
        self.royalties[model.kind] = 0;
        self.models.retain(|m| m.kind != model.kind);
        self.models.push(model);
    }
    pub(crate) fn record(
        &mut self,
        version: Option<Version>,
        open: bool,
        royalty: i32,
        history_len: usize,
    ) {
        self.open_receipts.resize(history_len, false);
        self.open_receipts.insert(0, open);
        self.open_receipts.truncate(40);
        if let Some(m) = version {
            self.remember(m);
            self.royalties[m.kind] = royalty;
            if open {
                self.share(m, m.day)
            }
        }
    }
}
impl Game {
    pub fn can_open(&self, r: &Run) -> bool {
        r.passed() && self.library.public(r.plan.kind).is_none()
    }
    pub fn open_grant(&self, r: &Run) -> i32 {
        self.payout(r) * 58 / 100
    }
    /// Return the study's premium over an open grant when releasing its
    /// weights later. Subtract the rounded payments to avoid rounding gains.
    pub fn study_royalty(&self, r: &Run) -> i32 {
        self.publish_value(r) - self.open_grant(r)
    }
    pub fn archive_royalty(&self, id: usize) -> i32 {
        self.library.royalties[id]
    }
    pub fn packaging_fee(&self, id: usize) -> i32 {
        let divisor = if self.library.public(id).is_none() {
            2
        } else {
            4
        };
        BRIEFS[id].budget / divisor + self.archive_royalty(id)
    }
    /// An already delivered brief may be cleared for redistribution with a
    /// separate rights and packaging budget. A new version adds no extra RP.
    pub fn open_archive(&mut self, id: usize) -> Outcome {
        let model = *self
            .library
            .latest(id)
            .ok_or("Pass this project before releasing its source.")?;
        let repo = self.library.public(id);
        let first = repo.is_none();
        if repo.is_some_and(|r| r.model.number >= model.number) {
            return Err("This version is already open.".into());
        }
        let cost = self.packaging_fee(id);
        self.spend(cost)?;
        self.library.share(model, self.day);
        self.check_challenges(false);
        if first {
            self.science += 1;
            self.change_reputation(Reason::Archive(id));
        }
        Ok(self.note(format!(
            "Opened {} v{} for the community. Paid ${cost}.",
            BRIEFS[id].title, model.number
        )))
    }
    pub(crate) fn contributions(&mut self) {
        let mut credited = vec![];
        let reputation = self.extra_downloads();
        for repo in &mut self.library.repositories {
            let before = repo.downloads;
            let model = repo.model;
            let launch = (24 - (self.day - repo.released)).max(0);
            let daily = 3 + reputation + (model.score - BRIEFS[model.kind].target).min(8) + launch;
            repo.downloads = before.saturating_add(daily);
            if before < CONTRIBUTION_THRESHOLD && repo.downloads >= CONTRIBUTION_THRESHOLD {
                credited.push(model.kind)
            }
        }
        for id in credited {
            self.science += 1;
            self.note(format!(
                "Community fixes for {}. +1 research.",
                BRIEFS[id].title
            ));
        }
    }
}
