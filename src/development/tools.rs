//! A released checkpoint can also be used inside the lab. These are game
//! assumptions for well-scoped tasks. Human sign-off is never accelerated.
use super::Task;
use crate::sim::{Game, Outcome, Plan};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum Assistant {
    #[default]
    Off,
    Code,
    Agent,
}

impl Assistant {
    pub const ALL: [Self; 3] = [Self::Off, Self::Code, Self::Agent];

    pub fn name(self) -> &'static str {
        match self {
            Self::Off => "Manual",
            Self::Code => "Code assistant",
            Self::Agent => "Research agent",
        }
    }

    pub fn for_release(kind: usize) -> Option<Self> {
        match kind {
            5 => Some(Self::Code),
            10 => Some(Self::Agent),
            _ => None,
        }
    }

    pub fn rate(self) -> i32 {
        match self {
            Self::Off => 0,
            Self::Code => 6,
            Self::Agent => 14,
        }
    }

    pub fn available(self, g: &Game) -> bool {
        match self {
            Self::Off => true,
            Self::Code => g.passed(5),
            Self::Agent => g.passed(10),
        }
    }

    /// Private inference is priced separately from public API traffic. A
    /// snapshot in each job keeps later changes from rewriting its schedule.
    pub fn fee(self, price: i32) -> i32 {
        (price * self.rate() + 99) / 100
    }

    pub fn savings(self, task: Task, days: i32) -> i32 {
        let pct = match (self, task) {
            (Self::Off, _) | (_, Task::Replication) => return 0,
            (Self::Code, Task::Evaluation) => return -1,
            (Self::Code, Task::Architecture) => 18,
            (Self::Code, _) => 32,
            (Self::Agent, Task::Evaluation) => 12,
            (Self::Agent, _) => 45,
        };
        // Check generated scripts and approve each proposed action.
        (days * pct + 50) / 100 - 1
    }

    pub fn task_note(self, task: Task) -> &'static str {
        match (self, task) {
            (Self::Off, _) => "Your team runs the experiment and checks the result.",
            (_, Task::Replication) => {
                "Independent reviewers start clean. Switch tools off to save the fee."
            }
            (Self::Code, Task::Evaluation) => {
                "Reviewing generated checks takes an extra day on this task."
            }
            (Self::Code, _) => "Draft test scripts. An engineer reviews each change.",
            (Self::Agent, Task::Evaluation) => {
                "Replay failures in a sandbox. A person checks the final state."
            }
            (Self::Agent, _) => {
                "Run bounded comparisons in a sandbox. A person approves the next step."
            }
        }
    }

    pub(crate) fn work(self, phase: usize, work: f32) -> f32 {
        // Assist with tooling and preference-data preparation. All forward
        // and backward passes, evaluations and audits keep their original cost.
        let factor = match (self, phase) {
            (Self::Code, 0) => 0.72,
            (Self::Agent, 0) => 0.54,
            (Self::Code, 4) => 0.90,
            (Self::Agent, 4) => 0.76,
            _ => 1.0,
        };
        work * factor
    }
}

impl Game {
    pub fn set_helper(&mut self, choice: Assistant) -> Outcome {
        if !choice.available(self) {
            return Err(format!("Release a passing {} first.", choice.name()));
        }
        self.development.helper = choice;
        Ok(format!("{} selected for new work.", choice.name()))
    }

    pub fn setup(&self, plan: Plan) -> i32 {
        let base = plan.cost();
        base + self.development.helper.fee(base)
    }
}
