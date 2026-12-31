//! Keep a short account of actual changes, including partial gains at the cap.
//! Older saves have a score but no itemized history.
use crate::{
    catalog::{BRIEFS, NAMES},
    sim::Game,
};
use serde::{Deserialize, Serialize};

pub const HISTORY_LIMIT: usize = 8;
pub const BASE_REPUTATION: i32 = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Reason {
    Licensed(usize),
    Hosted(usize),
    Study(usize),
    Shared(usize),
    Archive(usize),
    BelowTarget(usize),
    PrivateReport(usize),
    Dismissed(usize),
    Workshop,
    Conference,
    Interview,
    Benchmark,
    ServiceAward(usize),
    Drift,
    UptimePledge,
    Unserved,
    ContractMet(usize),
    ContractMissed(usize),
}

impl Reason {
    fn points(self) -> i32 {
        match self {
            Self::Licensed(_) | Self::Hosted(_) => 6,
            Self::Study(_) | Self::ContractMet(_) => 10,
            Self::Shared(_) => 12,
            Self::Archive(_) => 4,
            Self::BelowTarget(_) | Self::PrivateReport(_) => -5,
            Self::Dismissed(_) => -3,
            Self::Workshop => 8,
            Self::Conference => crate::careers::Visit::Conference.reputation(),
            Self::Interview => crate::careers::Visit::Press.reputation(),
            Self::Benchmark => 5,
            Self::ServiceAward(_) => 3,
            Self::Drift => -6,
            Self::UptimePledge => -4,
            Self::Unserved => -1,
            Self::ContractMissed(_) => -15,
        }
    }

    fn valid(self) -> bool {
        match self {
            Self::Licensed(i)
            | Self::Hosted(i)
            | Self::Study(i)
            | Self::Shared(i)
            | Self::Archive(i)
            | Self::BelowTarget(i)
            | Self::PrivateReport(i)
            | Self::ServiceAward(i)
            | Self::ContractMet(i)
            | Self::ContractMissed(i) => i < BRIEFS.len(),
            Self::Dismissed(i) => i < NAMES.len(),
            _ => true,
        }
    }

    pub fn label(self) -> String {
        match self {
            Self::Licensed(i) => format!("Licensed {}", BRIEFS[i].title),
            Self::Hosted(i) => format!("Hosted {}", BRIEFS[i].title),
            Self::Study(i) => format!("Published a study on {}", BRIEFS[i].title),
            Self::Shared(i) => format!("Shared {} at release", BRIEFS[i].title),
            Self::Archive(i) => format!("Opened {} from the library", BRIEFS[i].title),
            Self::BelowTarget(i) => format!("{} missed its target", BRIEFS[i].title),
            Self::PrivateReport(i) => format!("{} failed approval", BRIEFS[i].title),
            Self::Dismissed(i) => format!("Dismissed {}", NAMES[i]),
            Self::Workshop => "Sponsored a local workshop".into(),
            Self::Conference => "Founder presented at a conference".into(),
            Self::Interview => "Founder gave a media interview".into(),
            Self::Benchmark => "Funded a public benchmark".into(),
            Self::ServiceAward(i) => format!("Met the {} benchmark", BRIEFS[i].title),
            Self::Drift => "Left a traffic shift unresolved".into(),
            Self::UptimePledge => "Declined a service credit".into(),
            Self::Unserved => "Missed API requests".into(),
            Self::ContractMet(i) => format!("Met the {} contract", BRIEFS[i].title),
            Self::ContractMissed(i) => format!("Missed the {} contract", BRIEFS[i].title),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Change {
    pub day: i32,
    pub before: i32,
    pub after: i32,
    pub reason: Reason,
}

impl Change {
    pub fn delta(self) -> i32 {
        self.after - self.before
    }

    /// Consecutive shortfalls cost one point per billing day.
    pub fn first_day(self) -> i32 {
        if self.reason == Reason::Unserved {
            self.day + self.delta() + 1
        } else {
            self.day
        }
    }
}

#[derive(Default, Clone, Debug, Serialize, Deserialize)]
pub struct Standing {
    pub changes: Vec<Change>,
}

impl Game {
    /// Preview the same bounded change that will be recorded in the ledger.
    pub fn reputation_change(&self, reason: Reason) -> i32 {
        (self.rep + reason.points()).clamp(0, 100) - self.rep
    }

    pub(crate) fn change_reputation(&mut self, reason: Reason) {
        let before = self.rep;
        self.rep += self.reputation_change(reason);
        if before == self.rep {
            return;
        }
        let changes = &mut self.standing.changes;
        if reason == Reason::Unserved
            && let Some(last) = changes.first_mut()
            && last.reason == reason
            && last.day + 1 == self.day
        {
            last.day = self.day;
            last.after = self.rep;
            return;
        }
        changes.insert(
            0,
            Change {
                day: self.day,
                before,
                after: self.rep,
                reason,
            },
        );
        changes.truncate(HISTORY_LIMIT);
    }

    pub fn valid_reputation(&self) -> bool {
        let changes = &self.standing.changes;
        if !(0..=100).contains(&self.rep) || changes.len() > HISTORY_LIMIT {
            return false;
        }
        let (mut latest, mut score) = (self.day, self.rep);
        for &change in changes {
            if !(1..=latest).contains(&change.day)
                || !(0..=100).contains(&change.before)
                || change.after != score
                || change.before == score
                || !change.reason.valid()
            {
                return false;
            }
            if change.reason == Reason::Unserved {
                if change.delta() >= 0 || change.first_day() < 1 {
                    return false;
                }
            } else if (change.before + change.reason.points()).clamp(0, 100) != score {
                return false;
            }
            latest = change.first_day();
            score = change.before;
        }
        true
    }

    /// The economic comparison keeps today's prices, demand and available
    /// compute fixed and uses exactly the same settlement rules as a real day.
    pub fn reference_income(&self) -> i32 {
        if self.apis.is_empty() {
            return 0;
        }
        let mut reference = self.clone();
        reference.rep = BASE_REPUTATION;
        reference.income()
    }

    pub fn customer_spending(&self, base: f32) -> f32 {
        base * (80 + self.rep) as f32 / (80 + BASE_REPUTATION) as f32
    }

    pub fn extra_downloads(&self) -> i32 {
        self.rep / 8
    }
}
