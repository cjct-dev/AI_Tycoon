//! Optional staff projects borrow a specialist from daily work. A completed
//! project gives the whole lab a temporary benefit, independent of team order.
use crate::{
    catalog::{NAMES, ROLES},
    sim::{Game, Outcome, Person},
};
use serde::{Deserialize, Serialize};

pub const BENEFIT_DAYS: i32 = 20;
pub const LABEL_BONUS: i32 = 3;
pub const PREFLIGHT_BONUS: i32 = 4;
pub struct Project {
    pub name: &'static str,
    pub description: &'static str,
    pub benefit: &'static str,
}
pub fn project(role: usize) -> Option<&'static Project> {
    match role {
        1 => Some(&Project {
            name: "Label audit",
            description: "Compare disputed examples with the labeling guide and agree on clearer rules.",
            benefit: "+3 starting score on curated runs. Prevents label mix-ups.",
        }),
        2 => Some(&Project {
            name: "Kernel profiling",
            description: "Measure GPU operations and reduce time spent waiting for data.",
            benefit: "+25% speed for fitting, pretraining and fine-tuning.",
        }),
        3 => Some(&Project {
            name: "Safety preflight",
            description: "Prepare independent checks for errors that earlier versions had fixed.",
            benefit: "+4 starting assurance. +25% evaluation speed. Prevents regressions.",
        }),
        4 => Some(&Project {
            name: "Failover drill",
            description: "Rehearse switching work to spare hardware and check the cooling system.",
            benefit: "+20% local capacity. Prevents cooling faults.",
        }),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Assignment {
    /// A stable staff ID. Dismissing a colleague can change team indices.
    pub person: usize,
    pub role: usize,
    pub days: i32,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Assignments {
    pub active: Option<Assignment>,
    benefits: [i32; ROLES.len()],
    /// Store the length chosen at enrollment, even if the library changes.
    pub(crate) courses: [i32; NAMES.len()],
}

impl Person {
    /// A generalist can take responsibility after substantial cross-training.
    pub fn side_project_days(&self, role: usize) -> Option<i32> {
        project(role)?;
        let rank = self.rank(role);
        (self.role == role || rank >= 3).then_some(7 - rank)
    }
}

impl Game {
    pub fn course_length(&self, index: usize) -> i32 {
        let Some(p) = self.team.get(index) else {
            return 0;
        };
        if p.course == 0 {
            return self.course_days();
        }
        if let Some(v) = p.career.visit {
            return v.days();
        }
        match self.assignments.courses[p.name] {
            0 => 5, // Older saves only had five-day courses.
            n => n,
        }
    }

    pub fn assignment_days(&self, index: usize) -> i32 {
        self.assignments
            .active
            .filter(|a| self.team.get(index).is_some_and(|p| p.name == a.person))
            .map_or(0, |a| a.days)
    }
    pub fn benefit_days(&self, role: usize) -> i32 {
        self.assignments.benefits.get(role).copied().unwrap_or(0)
    }
    pub fn assignment_duration(&self, index: usize) -> i32 {
        self.team
            .get(index)
            .and_then(|p| p.side_project_days(p.role))
            .unwrap_or(0)
    }
    pub fn assignment_cost(&self) -> i32 {
        // Supplies plus a quarter of the current incident response budget,
        // rounded up to the next hundred for predictable pricing.
        let supplies = 350 + self.event_cost() / 4;
        (supplies + 99) / 100 * 100
    }

    pub fn assignment_lock(&self, index: usize, role: usize) -> Option<String> {
        let Some(p) = self.team.get(index) else {
            return Some("Choose a staff member.".into());
        };
        if p.side_project_days(role).is_none() {
            return Some("Choose a specialist or reach rank 3 in this skill.".into());
        }
        if self.completed() < 3 {
            return Some("Pass three different briefs first.".into());
        }
        if p.requested_raise().is_some() {
            return Some("Review pay first.".into());
        }
        if self.on_project(p.name) {
            return Some("Assigned to another project.".into());
        }
        if p.course > 0 {
            return Some("Wait for the course to finish.".into());
        }
        if self.assignments.active.is_some() {
            return Some("One side project can run at a time.".into());
        }
        let days = self.benefit_days(role);
        if days > 0 {
            return Some(format!("Already active for {days} more days."));
        }
        let cost = self.assignment_cost();
        if self.cash < cost {
            return Some(format!("Need another ${} in cash.", cost - self.cash));
        }
        None
    }

    pub fn assign(&mut self, index: usize) -> Outcome {
        let role = self.team.get(index).ok_or("Choose a staff member.")?.role;
        self.assign_skill(index, role)
    }

    pub fn assign_skill(&mut self, index: usize, role: usize) -> Outcome {
        if let Some(reason) = self.assignment_lock(index, role) {
            return Err(reason);
        }
        let cost = self.assignment_cost();
        self.spend(cost)?;
        let p = &self.team[index];
        let days = p.side_project_days(role).unwrap();
        self.assignments.active = Some(Assignment {
            person: p.name,
            role,
            days,
        });
        let task = project(role).unwrap();
        Ok(self.note(format!(
            "{} started {}. Off duty for {days} days.",
            NAMES[p.name], task.name
        )))
    }

    pub fn cancel_assignment(&mut self) -> Outcome {
        let a = self
            .assignments
            .active
            .take()
            .ok_or("No active side project.")?;
        Ok(self.note(format!(
            "{} returned to duty. Project costs were spent.",
            NAMES[a.person]
        )))
    }

    pub(crate) fn advance_assignments(&mut self) {
        // Age existing benefits before activating a new one. Work and API
        // billing for the outgoing day already received their full effects.
        for role in 1..ROLES.len() {
            let days = &mut self.assignments.benefits[role];
            if *days > 0 {
                *days -= 1;
                if *days == 0 {
                    self.note(format!("{} benefit ended.", project(role).unwrap().name));
                }
            }
        }
        if let Some(a) = &mut self.assignments.active {
            a.days -= 1;
            if a.days == 0 {
                let person = NAMES[a.person];
                let task = project(a.role).unwrap();
                self.assignments.benefits[a.role] = BENEFIT_DAYS;
                let (mask, field) = (1 << a.person, a.role);
                // The assignee cannot take another job or course while away,
                // so the starting rank still gives the full duration on reload.
                let days = self
                    .team
                    .iter()
                    .find(|p| p.name == a.person)
                    .and_then(|p| p.side_project_days(field))
                    .expect("active projects have an eligible assignee");
                self.assignments.active = None;
                self.practice(mask, field, days as u16);
                self.note(format!(
                    "{person} finished {}. Active for {BENEFIT_DAYS} days.",
                    task.name
                ));
            }
        }
    }

    pub fn assignments_valid(&self) -> bool {
        let state = &self.assignments;
        if state.benefits[0] != 0
            || state
                .benefits
                .iter()
                .any(|n| !(0..=BENEFIT_DAYS).contains(n))
        {
            return false;
        }
        for (name, &length) in state.courses.iter().enumerate() {
            if length != 0
                && (!matches!(length, 3 | 5)
                    || !self
                        .team
                        .iter()
                        .any(|p| p.name == name && (1..=length).contains(&p.course)))
            {
                return false;
            }
        }
        let Some(a) = state.active else { return true };
        a.person < NAMES.len()
            && project(a.role).is_some()
            && state.benefits[a.role] == 0
            && self.completed() >= 3
            && self.team.iter().any(|p| {
                p.name == a.person
                    && p.course == 0
                    && p.side_project_days(a.role)
                        .is_some_and(|duration| (1..=duration).contains(&a.days))
            })
    }
}
