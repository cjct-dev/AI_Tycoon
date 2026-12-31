//! Costs describe the scale of each proposed experiment. Gains are points
//! towards this customer's acceptance criteria, never real model statistics.
mod generative;
mod systems;
mod trials;

use super::{
    FollowUp, Method, Program, Study,
    Task::{self, *},
};

const DATA: usize = 1;
const ML: usize = 2;
const SAFETY: usize = 3;
const SYSTEMS: usize = 4;

const fn trial(name: &'static str, test: &'static str, x: i32, y: i32, scale: i32) -> Method {
    Method {
        name,
        test,
        gains: [x, y],
        follow_up: None,
        scale,
    }
}

impl Method {
    const fn follow(mut self, method: usize, axis: usize, reason: &'static str) -> Self {
        self.follow_up = Some(FollowUp {
            method,
            axis,
            reason,
        });
        self
    }
}

const fn study(
    question: &'static str,
    task: Task,
    role: usize,
    methods: [Method; 3],
    lesson: &'static str,
) -> Study {
    Study {
        question,
        task,
        role,
        methods,
        lesson,
    }
}

pub const RETEST: Study = study(
    "Which gap needs a fresh test?",
    Evaluation,
    SAFETY,
    [
        trial(
            "First metric",
            "Trace misses on the first metric. Rebuild that slice and check on fresh cases.",
            9,
            0,
            95,
        ),
        trial(
            "Both metrics",
            "Change one factor at a time. Split the budget across both weak spots.",
            5,
            5,
            117,
        ),
        trial(
            "Second metric",
            "Target failures on the second metric. Hold the rest of the system fixed.",
            0,
            9,
            95,
        ),
    ],
    "Feedback turns examples into development data. Keep a separate, unseen test for the final release.",
);

pub fn program(kind: usize) -> Option<&'static Program> {
    Some(match kind {
        4 => &generative::SUPPORT,
        5 => &generative::CODE,
        6 => &generative::CAPTION,
        7 => &systems::EXPERTS,
        9 => &systems::HYBRID,
        10 => &systems::AGENT,
        11 => &trials::RECURSION,
        12 => &trials::GENERALITY,
        13 => &trials::SUPERIORITY,
        17 => &generative::IMAGE,
        _ => return None,
    })
}
