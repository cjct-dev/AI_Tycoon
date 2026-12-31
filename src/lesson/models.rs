//! Language model training, attention, agents and evidence.
/// The order of the cases deliberately differs from the training pipeline.
pub struct PhaseCase {
    pub headline: &'static str,
    pub request: &'static str,
    pub answer: usize,
    pub explanation: &'static str,
}
pub const PHASES: [PhaseCase; 4] = [
    PhaseCase {
        headline: "An assistant that ignores instructions",
        request: "We wrote examples of good replies to support tickets. Can the model learn to follow that format?",
        answer: 1,
        explanation: "Supervised fine-tuning updates a model using demonstrations. The team has shown it exactly what a useful response looks like.",
    },
    PhaseCase {
        headline: "A collection of books with no labels",
        request: "We licensed a library of text. We want a new model to learn general patterns by predicting the next piece of text.",
        answer: 0,
        explanation: "In next-token pretraining, the text itself supplies the answers. The model can learn broad patterns before it learns any specific job.",
    },
    PhaseCase {
        headline: "One final check before release",
        request: "We kept some unusual refund requests out of training and model selection. How well does the finished model handle them?",
        answer: 3,
        explanation: "These requests make an independent test. If the team uses the results to change the model, it will need another fresh test.",
    },
    PhaseCase {
        headline: "Reviewers prefer one answer over another",
        request: "Our team ranked pairs of replies for how well they explain missing information. Can the model learn from those rankings?",
        answer: 2,
        explanation: "Preference training uses comparisons to shape behavior. Reviewers can agree on a polished answer while missing a factual mistake.",
    },
];

pub struct ClaimCase {
    pub claim: &'static str,
    pub scores: [(&'static str, i32); 3],
    pub verdicts: [&'static str; 2],
    pub answer: usize,
    pub explanation: &'static str,
}
pub const CLAIMS: [ClaimCase; 3] = [
    ClaimCase {
        claim: "Our system can keep improving itself.",
        scores: [
            ("Familiar test, before", 72),
            ("Familiar test, after", 94),
            ("Fresh test, after", 65),
        ],
        verdicts: [
            "Only one gain is demonstrated",
            "Progress transfers to new tasks",
        ],
        answer: 0,
        explanation: "The old score rose from 72 to 94. The fresh test has no starting score for comparison. One gain cannot establish recursive self-improvement.",
    },
    ClaimCase {
        claim: "Our assistant performs well across all domains.",
        scores: [
            ("Translation", 99),
            ("Programming", 98),
            ("New planning tasks", 41),
        ],
        verdicts: [
            "The average confirms the claim",
            "A high average hides a weak area",
        ],
        answer: 1,
        explanation: "The mean is 79, yet planning scores only 41. Three tests also leave many abilities unexamined. They cannot settle whether this is general intelligence.",
    },
    ClaimCase {
        claim: "Our system surpasses people in every field.",
        scores: [("Game A", 99), ("Game B", 96), ("Game C", 98)],
        verdicts: [
            "No human scores were supplied",
            "Near-perfect scores settle the question",
        ],
        answer: 0,
        explanation: "We lack human scores for comparison. Even beating people at these three games would say little about performance in other fields or safe use.",
    },
];

#[derive(Clone, Copy, Default)]
pub struct Completion {
    pub prompt: usize,
    pub mask: usize,
    pub temperature: usize,
}
#[derive(Clone, Copy, Default)]
pub struct Chain {
    pub success: usize,
    pub steps: usize,
    pub review: usize,
}
fn softmax<const N: usize>(mut scores: [f32; N]) -> [f32; N] {
    let max = scores.into_iter().fold(f32::NEG_INFINITY, f32::max);
    for s in &mut scores {
        *s = (*s - max).exp()
    }
    let sum = scores.iter().sum::<f32>();
    scores.map(|s| s / sum)
}
impl Completion {
    pub const CLOTH_TARGET: f32 = 0.95;
    /// One invented attention head and hand-authored output weights. Attention
    /// normalizes over the input positions. A second softmax over candidates
    /// is where the sampling temperature is applied.
    pub fn probabilities(self) -> ([f32; 4], [f32; 3]) {
        let cue = if self.mask == 0 {
            2.5
        } else {
            f32::NEG_INFINITY
        };
        let attention = softmax([0., cue, 0.6, -0.5]);
        let mut logits = [0.3, 0.3, 0.15 + 2.7 * attention[2]];
        logits[self.prompt] += 3. * attention[1];
        let temperature = [0.5, 1., 2.][self.temperature];
        (attention, softmax(logits.map(|s| s / temperature)))
    }
}

// Attention follows recurrent layers in the hybrid diagram.
pub const ATTENTION_LAYERS: [u64; 3] = [4, 1, 0];

/// Theoretical interaction counts for four toy layers. Attention counts
/// causal query-key pairs. Recurrent layers count per-token state updates.
/// These operations have different costs and must not be added as FLOPs.
pub fn layer_counts(architecture: usize, length: usize) -> (u64, u64) {
    let n = [128, 512, 2048, 8192][length];
    let attention_layers = ATTENTION_LAYERS[architecture];
    (
        n * (n + 1) / 2 * attention_layers,
        n * (4 - attention_layers),
    )
}

impl Chain {
    pub fn meets_goal(self) -> bool {
        self.success == 1 && self.length() == 10 && self.survival()[10] >= 0.85
    }
    pub fn length(self) -> usize {
        [2, 5, 10][self.steps]
    }
    /// Conditional on reaching the next step, identical independent error
    /// rates are assumed. A review fixes 75% of the errors at that step.
    pub fn survival(self) -> [f32; 11] {
        let mut rates = [1.; 11];
        let p = [0.85, 0.95, 0.99][self.success];
        for i in 1..=self.length() {
            let review = self.review == 2 || (self.review == 1 && i == self.length());
            let chance = if review { p + (1. - p) * 0.75 } else { p };
            rates[i] = rates[i - 1] * chance;
        }
        rates
    }
}
