//! Architecture choices feed both training and deployment estimates.
use crate::{catalog::BRIEFS, sim::Plan};

/// Setup cost, fitting work and serving load as percentages of the baseline.
/// The scheduler rounds each phase up to whole days and serving to whole CU.
#[derive(Clone, Copy, Debug)]
pub struct Architecture {
    pub name: &'static str,
    pub desc: &'static str,
    pub budget: i32,
    pub work: i32,
    pub load: i32,
    pub score: i32,
    pub safety: i32,
}
const fn baseline(name: &'static str, desc: &'static str) -> Architecture {
    Architecture {
        name,
        desc,
        budget: 100,
        work: 100,
        load: 100,
        score: 0,
        safety: 0,
    }
}
const fn lean(name: &'static str) -> Architecture {
    Architecture {
        desc: "Small network. -15% setup, -25% fitting work, lighter serving, -3 score.",
        budget: 85,
        work: 75,
        load: 65,
        score: -3,
        ..baseline(name, "")
    }
}
const fn wide(name: &'static str) -> Architecture {
    Architecture {
        desc: "Wider context. +20% setup, +35% fitting work, heavier serving, +3 score.",
        budget: 120,
        work: 135,
        load: 125,
        score: 3,
        ..baseline(name, "")
    }
}

const LINEAR: [Architecture; 1] = [baseline(
    "Logistic regression",
    "Estimate a probability from the weighted features.",
)];
const TREES: [Architecture; 1] = [baseline(
    "Boosted trees",
    "Each new tree tries to correct earlier prediction errors.",
)];
const DECISION: [Architecture; 3] = [
    baseline(
        "Policy tree",
        "Simple routing rules are easy for a dispatcher to inspect.",
    ),
    Architecture {
        desc: "Pruned tree with 16 leaves. -15% setup, -25% fitting work, lighter serving, -3 score.",
        ..lean("Small policy")
    },
    wide("Sequence policy"),
];
const VISION: [Architecture; 3] = [
    baseline(
        "Convolution",
        "Reuse a visual encoder that learns local patterns.",
    ),
    lean("Mobile encoder"),
    wide("Global attention"),
];
const AUDIO: [Architecture; 3] = [
    baseline(
        "Audio encoder",
        "Use an encoder trained on short windows of speech.",
    ),
    lean("Streaming"),
    wide("Full context"),
];
const VOICE: [Architecture; 3] = [
    baseline(
        "Acoustic model",
        "Predict speech features from a script, then synthesize the audio.",
    ),
    Architecture {
        desc: "Stream phrases. -15% setup, -25% fitting work, lighter serving, -3 score.",
        load: 60,
        ..lean("Streaming TTS")
    },
    Architecture {
        desc: "Model speech rhythm. +20% setup, +35% fitting work, heavier serving, +3 score.",
        ..wide("Prosody model")
    },
];
const DOCUMENTS: [Architecture; 3] = [
    baseline(
        "Layout reader",
        "Combine recognized words with their positions on the page.",
    ),
    Architecture {
        desc: "Read by row. -15% setup, -25% fitting work, lighter serving, -3 score.",
        load: 50,
        ..lean("Line reader")
    },
    Architecture {
        desc: "Track table cells. +20% setup, +35% fitting work, heavier serving, +3 score.",
        load: 150,
        ..wide("Table parser")
    },
];
const SEARCH: [Architecture; 3] = [
    baseline(
        "Dual encoder",
        "Embed queries and passages separately, then compare their vectors.",
    ),
    Architecture {
        desc: "Short vectors. -15% setup, -25% fitting work, lighter serving, -3 score.",
        load: 50,
        ..lean("Small encoder")
    },
    Architecture {
        desc: "Reread top matches. +20% setup, +35% fitting work, heavier serving, +4 score.",
        load: 200,
        score: 4,
        ..wide("Reranker")
    },
];
const DIFFUSION: [Architecture; 3] = [
    baseline(
        "Latent diffusion",
        "Learn to remove noise from a compressed image representation.",
    ),
    Architecture {
        desc: "Denoise in fewer steps. Lighter serving, -3 score.",
        load: 50,
        score: -3,
        ..baseline("Few-step sampler", "")
    },
    Architecture {
        desc: "Follow an outline. +25% setup, +15% fitting work, heavier serving, +4 score.",
        budget: 125,
        work: 115,
        load: 130,
        score: 4,
        ..baseline("Shape control", "")
    },
];
const LANGUAGE: [Architecture; 3] = [
    baseline(
        "Transformer",
        "Use full causal attention over the tokens available so far.",
    ),
    Architecture {
        desc: "Share key and value heads. Lighter serving and a smaller cache, -2 score.",
        load: 75,
        score: -2,
        work: 95,
        ..baseline("Grouped query", "")
    },
    wide("Long context"),
];
const EXPERTS: [Architecture; 3] = [
    baseline(
        "Sparse experts",
        "Route each input to a few specialized subnetworks.",
    ),
    Architecture {
        desc: "One expert per token. Less routing work, lighter serving, -3 score.",
        ..lean("Top-1 routing")
    },
    Architecture {
        desc: "Run a shared path on every token. Heavier serving, +3 score.",
        ..wide("Shared expert")
    },
];
const HYBRIDS: [Architecture; 3] = [
    baseline(
        "Hybrid",
        "Alternate attention and recurrent layers for long documents.",
    ),
    Architecture {
        desc: "Selective state space. -25% fitting work, lighter serving, -2 score.",
        budget: 100,
        work: 75,
        load: 65,
        score: -2,
        ..baseline("State space", "")
    },
    Architecture {
        desc: "Reread passages from memory. +25% setup, heavier serving, +4 score.",
        budget: 125,
        work: 100,
        load: 140,
        score: 4,
        ..baseline("Memory bank", "")
    },
];
/// Keep three comparable operating profiles across the agent and the
/// speculative trials. Each brief spends its review budget differently.
/// Extra checks cost setup and serving work. A single large policy trades
/// independent oversight for task score.
const fn oversight(
    base: Architecture,
    pair: Architecture,
    single: Architecture,
) -> [Architecture; 3] {
    [
        base,
        Architecture {
            budget: 120,
            load: 150,
            safety: 8,
            ..pair
        },
        Architecture {
            score: 4,
            safety: -8,
            work: 120,
            load: 80,
            ..single
        },
    ]
}

const AGENT: [Architecture; 3] = oversight(
    baseline(
        "Approval gate",
        "A separate gate checks actions before a tool changes anything.",
    ),
    baseline(
        "Two reviewers",
        "Check each tool request twice. +20% setup, heavier serving, +8 assurance.",
    ),
    baseline(
        "Action policy",
        "One policy proposes actions. +20% fitting, lighter serving, +4 score, -8 assurance.",
    ),
);
const REVISION: [Architecture; 3] = oversight(
    baseline(
        "Fixed scorer",
        "Freeze the scoring rule and compare each proposal with the last accepted version.",
    ),
    baseline(
        "Critic pair",
        "Seek independent critiques. +20% setup, heavier serving, +8 assurance.",
    ),
    baseline(
        "Self-ranking",
        "Let the proposer rank its edits. +20% fitting, lighter serving, +4 score, -8 assurance.",
    ),
);
const TRANSFER: [Architecture; 3] = oversight(
    baseline(
        "Skill router",
        "Choose a specialist for each new task. Test the routing decision on unfamiliar problems.",
    ),
    baseline(
        "Paired solvers",
        "Compare two solutions. +20% setup, heavier serving, +8 assurance.",
    ),
    baseline(
        "Shared policy",
        "One policy for all tasks. +20% fitting, lighter serving, +4 score, -8 assurance.",
    ),
);
const COUNCIL: [Architecture; 3] = oversight(
    baseline(
        "Gated search",
        "Explore several plans and check selected steps before spending more compute.",
    ),
    baseline(
        "Two verifiers",
        "Cross-check critical steps. +20% setup, heavier serving, +8 assurance.",
    ),
    baseline(
        "Deep search",
        "Explore one line in depth. +20% fitting, lighter serving, +4 score, -8 assurance.",
    ),
);

impl Plan {
    pub fn architectures(self) -> &'static [Architecture] {
        match self.kind {
            0 => &LINEAR,
            1 => &TREES,
            2 => &VISION,
            3 => &AUDIO,
            4..=6 => &LANGUAGE,
            7 => &EXPERTS,
            8 => &DECISION,
            9 => &HYBRIDS,
            14 => &VOICE,
            15 => &DOCUMENTS,
            16 => &SEARCH,
            17 => &DIFFUSION,
            11 => &REVISION,
            12 => &TRANSFER,
            13 => &COUNCIL,
            _ => &AGENT,
        }
    }
    pub fn design(self) -> &'static Architecture {
        let choices = self.architectures();
        choices.get(self.arch).unwrap_or(&choices[0])
    }
    pub fn cost(self) -> i32 {
        let adjusted = 100
            + 45 * i64::from(self.curated)
            + i64::from(self.extended_cost()) * i64::from(self.deep);
        (i64::from(BRIEFS[self.kind].budget)
            * adjusted
            * i64::from(self.design().budget)
            * i64::from(self.training().budget)
            / 1_000_000) as i32
    }
    pub fn load(self, student: bool) -> i32 {
        let load = (BRIEFS[self.kind].load * self.design().load + 50) / 100;
        if student { (load + 1) / 2 } else { load }
    }
}
