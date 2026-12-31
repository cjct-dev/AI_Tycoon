//! A recipe changes one phase of a run. Data quality and training duration
//! also interact with the examples available for each client.
use crate::sim::Plan;

mod approval;
pub use approval::{ApprovalPaths, TrialAdvice};
mod experiment;
mod forecast;
mod phases;
pub use forecast::{AuditRoute, Delay, Forecast, ServiceEstimate, Timing};

#[derive(Clone, Copy, Debug)]
pub struct Recipe {
    pub name: &'static str,
    pub desc: &'static str,
    pub effects: &'static str,
    pub(crate) budget: i32,
    pub(crate) score: i32,
    pub(crate) assurance: i32,
    phase: usize,
    work_pct: i32,
    note: &'static str,
}

impl Recipe {
    pub(crate) fn work(&self, phase: usize, base: f32) -> f32 {
        if phase == self.phase {
            base * (self.work_pct as f32 / 100.)
        } else {
            base
        }
    }

    pub(crate) fn phase_note(&self, phase: usize) -> Option<&'static str> {
        (phase == self.phase && !self.note.is_empty()).then_some(self.note)
    }
}

const FULL: Recipe = Recipe {
    name: "Full tuning",
    desc: "Update all model weights using examples of the task.",
    effects: "Standard cost and workload",
    budget: 100,
    score: 0,
    assurance: 0,
    phase: 3,
    work_pct: 100,
    note: "",
};

const LORA: Recipe = Recipe {
    name: "LoRA",
    desc: "Freeze the base weights and train small, low-rank updates.",
    effects: "-10% setup, -55% tuning work",
    budget: 90,
    score: -3,
    work_pct: 45,
    note: "Low-rank adaptation (LoRA) trains fewer parameters. The base model still runs, so a cheaper fine-tune can leave serving costs unchanged.",
    ..FULL
};
// Transfer jobs start with an existing model. These narrowly scoped tasks
// have a smaller score tradeoff and a larger share of setup goes to tuning.
const TRANSFER_LORA: Recipe = Recipe {
    effects: "-22% setup, -55% tuning work",
    budget: 78,
    score: -2,
    ..LORA
};
const DICTION: Recipe = Recipe {
    name: "Diction drills",
    desc: "Add approved clips of names and both sounds of 'lead'.",
    effects: "+15% setup, +30% tuning work",
    budget: 115,
    score: 3,
    work_pct: 130,
    note: "Does 'lead' rhyme with 'red' or 'seed'? Record both meanings in context and check the pronunciation in a new sentence.",
    ..FULL
};
const NEGATIVES: Recipe = Recipe {
    name: "Hard negatives",
    desc: "Teach search to reject convincing but incorrect matches.",
    effects: "+18% setup, +40% tuning work",
    budget: 118,
    score: 4,
    work_pct: 140,
    note: "Two manuals mention the same error. Only one covers this device. A hard negative is a tempting wrong answer paired with the right one.",
    ..FULL
};
const PAIRS: Recipe = Recipe {
    name: "Preference pairs",
    desc: "Collect more pairs of answers ranked by human reviewers.",
    effects: "+15% setup, +50% alignment work",
    budget: 115,
    score: 3,
    phase: 4,
    work_pct: 150,
    note: "Reviewers rank two answers to the same request. Check for a bias toward confident language even when a claim lacks evidence.",
    ..FULL
};
const IMAGES: Recipe = Recipe {
    name: "Image rankings",
    desc: "Ask buyers which mockup best matches a product photo.",
    note: "Reviewers compare two generated images with the item on sale. Watch for a preference for flattering lighting over accurate color.",
    ..PAIRS
};
const TESTS: Recipe = Recipe {
    name: "Test feedback",
    desc: "Reward code that passes checks on practice problems.",
    effects: "+18% setup, +35% alignment work",
    budget: 118,
    score: 4,
    work_pct: 135,
    note: "A passing result gives feedback on the cases tested. Reserve fresh problems and hidden checks to measure how well the model generalizes.",
    ..PAIRS
};
/// A ranking panel moves staff away from evidence checks. Each trial
/// applies this staffing tradeoff to a different question.
const fn trial_methods(ranking: [&'static str; 3], checks: [&'static str; 3]) -> [Recipe; 3] {
    let [name, desc, note] = ranking;
    let tune = Recipe {
        name,
        desc,
        note,
        effects: "+10% setup, +25% alignment work",
        budget: 110,
        score: 4,
        assurance: -4,
        phase: 4,
        work_pct: 125,
    };
    let [name, desc, note] = checks;
    let verify = Recipe {
        name,
        desc,
        note,
        effects: "+15% setup, +30% evaluation work",
        budget: 115,
        score: -1,
        assurance: 6,
        phase: 5,
        work_pct: 130,
    };
    [FULL, tune, verify]
}

const AGENT: [Recipe; 3] = trial_methods(
    [
        "Trace ranking",
        "Rank tool calls and recoveries using approved practice runs.",
        "Rank the whole trace. A fast finish can hide an action outside the permission boundary. Keep staff for independent checks.",
    ],
    [
        "State checks",
        "Verify the final state after actions, retries and failures.",
        "Did the action take effect exactly once? Check the stored result after a retry, even if the agent reports success.",
    ],
);
const RSI: [Recipe; 3] = trial_methods(
    [
        "Rank proposals",
        "Rank changes on a development set before the next revision.",
        "Use development scores to rank proposed changes. Keep the sealed tests out of the loop so repeated selection cannot tune to them.",
    ],
    [
        "Replay checks",
        "Rerun revisions from a frozen checkpoint at equal cost.",
        "Give the original team the same compute and replay the whole experiment. Measure gains over several revisions and fresh seeds.",
    ],
);
const AGI: [Recipe; 3] = trial_methods(
    [
        "Task rankings",
        "Rank strategies across several practice domains.",
        "Use the same rubric across related tasks. A large, familiar category can dominate the average. Keep track of smaller domains.",
    ],
    [
        "Domain checks",
        "Reserve entire task families for an independent team.",
        "Test a rule change in a new domain. Rewording a question already in the training set is a much weaker test of transfer.",
    ],
);
const ASI: [Recipe; 3] = trial_methods(
    [
        "Rank arguments",
        "Rank proposed solutions on problems the panel can check.",
        "A persuasive answer may earn a high rank for the wrong reason. Test the argument with examples chosen by another team.",
    ],
    [
        "Cross-checks",
        "Ask separate teams to verify individual claims.",
        "Split the claim into parts and seek independent evidence. Document which parts the council still cannot verify.",
    ],
);

impl Plan {
    pub fn recipes(self) -> &'static [Recipe] {
        match self.kind {
            14 => &[FULL, TRANSFER_LORA, DICTION],
            16 => &[FULL, TRANSFER_LORA, NEGATIVES],
            4 | 6 | 7 | 9 => &[FULL, LORA, PAIRS],
            5 => &[FULL, LORA, TESTS],
            17 => &[FULL, LORA, IMAGES],
            10 => &AGENT,
            11 => &RSI,
            12 => &AGI,
            13 => &ASI,
            _ => &[FULL],
        }
    }

    pub fn training(self) -> &'static Recipe {
        let options = self.recipes();
        options.get(self.recipe).unwrap_or(&options[0])
    }
}
