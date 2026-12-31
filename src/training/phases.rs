//! The scheduler shares stages. The work at a stage depends on the product.
use crate::{
    catalog::{NOTES, PHASES},
    sim::Run,
};

impl Run {
    pub fn phase_name(&self) -> &'static str {
        self.name_for(self.phase())
    }

    pub fn name_for(&self, phase: usize) -> &'static str {
        match (self.plan.kind, phase) {
            (_, 5) if self.audit => "Independent audit",
            (0, 1) => "Fit classifier",
            (0, 5) => "Test threshold",
            (1, 0) => "Split by date",
            (1, 1) => "Fit boosted trees",
            (1, 5) => "Backtest",
            (2, 3) => "Adapt vision model",
            (3, 3) => "Adapt recognizer",
            (3, 5) => "Count word errors",
            (4, 2) if self.first_build => "Pretrain decoder",
            (4, 2) => "Refresh decoder",
            (4, 3) => "Instruction tuning",
            (4, 4) => "Fit preferences",
            (4, 5) => "Check grounding",
            (5, 2) => "Train on code",
            (5, 3) => "Tune on edits",
            (5, 4) => "Test feedback",
            (5, 5) => "Run hidden tests",
            (6, 2) => "Fit connector",
            (6, 3) => "Tune captions",
            (6, 4) => "Ground captions",
            (6, 5) => "Check objects",
            (7, 2) => "Train experts",
            (7, 3) => "Tune on tasks",
            (7, 4) => "Rank answers",
            (7, 5) => "Stress test",
            (8, 1) => "Fit route policy",
            (8, 5) => "Replay shifts",
            (9, 2) => "Train sequence LM",
            (9, 3) => "Tune long inputs",
            (9, 4) => "Rank evidence",
            (9, 5) => "Test recall",
            (10, 0) => "Collect traces",
            (10, 2) => "Learn tool calls",
            (10, 3) => "Tune action policy",
            (10, 4) => "Refine policy",
            (10, 5) => "Check outcomes",
            (11, 2) => "Train proposer",
            (11, 3) => "Tune proposals",
            (11, 4) => "Verify changes",
            (11, 5) => "Replay changes",
            (12, 2) => "Train across tasks",
            (12, 3) => "Tune adaptation",
            (12, 4) => "Calibrate trust",
            (12, 5) => "Test transfer",
            (13, 2) => "Fit candidate",
            (13, 3) => "Tune oversight",
            (13, 4) => "Review evidence",
            (13, 5) => "Council trials",
            (14, 3) => "Tune voice",
            (14, 5) => "Listening tests",
            (15, 3) => "Tune reader",
            (15, 5) => "Check fields",
            (16, 3) => "Tune retrieval",
            (16, 5) => "Check ranking",
            (17, 2) => "Train denoiser",
            (17, 3) => "Tune product style",
            (17, 4) => "Rank images",
            (17, 5) => "Check fidelity",
            _ => PHASES[phase],
        }
    }

    pub fn phase_short(&self, phase: usize) -> &'static str {
        match (self.plan.kind, phase) {
            (_, 5) if self.audit => "Audit",
            (6, 2) => "Link",
            (10, 2) => "Tools",
            (11..=13, 4) => "Check",
            (17, 4) => "Rank",
            _ => ["Data", "Fit", "Base", "Tune", "Align", "Test", "Ship"][phase],
        }
    }
    pub fn phase_note(&self) -> &'static str {
        if self.audit && self.phase() == 5 {
            return "Independent reviewers rerun checks on fresh examples and document failures. Keep the evidence separate from training and model selection.";
        }
        if let Some(note) = self.plan.training().phase_note(self.phase()) {
            return note;
        }
        match (self.plan.kind, self.phase()) {
            (0, 1) => {
                "The classifier learns a weight for each input. A logistic function turns the sum into a spam probability. Your cutoff decides which mail gets blocked."
            }
            (0, 5) => {
                "Choose a cutoff using validation mail. On fresh messages count both receipts blocked and junk delivered. The cost of each mistake matters."
            }
            (1, 1) => {
                "Fit trees in sequence. Each new tree tries to correct the earlier ensemble. Limit its depth to avoid chasing random swings in sales."
            }
            (1, 5) => {
                "Predict a later week using only earlier information. Compare against repeating last week's sales, then move the test window forward."
            }
            (1, 0) => {
                "Train on earlier sales and test on a later period. If the model sees tomorrow's prices today, the forecast can look better than it is."
            }
            (2, 3) => {
                "Adapt a vision model to tile defects. A model can learn to recognize the inspection lamp if every cracked tile was lit the same way."
            }
            (3, 3) => {
                "Adapt a speech encoder to paired recordings and text. It can first learn audio patterns from clips without transcripts."
            }
            (3, 5) => {
                "Compare the text with a human transcript. Add substitutions, deletions and insertions, then divide by the reference word count for word error rate."
            }
            (4, 0) => {
                "Split documents by source and date. Tokenize each document into pieces the model can predict. Keep support tickets with near-identical replies together."
            }
            (4, 2) if !self.first_build => {
                "Resume from a language checkpoint. Mix verified updates with older material and check that new manuals have not displaced basic language skills."
            }
            (4, 2) => {
                "Predict each token from the tokens before it. Mask future positions during training. Lower prediction loss alone cannot tell us if an answer is true."
            }
            (4, 3) => {
                "Show the decoder example questions and approved replies. Train it to predict the reply given the question. This is supervised fine-tuning."
            }
            (4, 5) => {
                "Ask about new products and retired policies. Check claims against the current manual and track how often the model declines an answer."
            }
            (5, 0) => {
                "Split repositories before sampling files. Forks, copied functions and tests can otherwise leak solutions into the training set."
            }
            (5, 2) => {
                "Continue from a language model on licensed code. For some files, move a span to the end so the decoder learns to fill a gap using both sides."
            }
            (5, 3) => {
                "Pair issues with reviewed patches. Teach the model to edit the relevant code while preserving the surrounding file."
            }
            (5, 4) => {
                "Compare patches using practice tests and maintainer feedback. Keep the final tests hidden to catch code that only handles familiar examples."
            }
            (5, 5) => {
                "Run candidate patches in an isolated copy. Check new behaviour and old tests. Passing once among many attempts differs from passing on the first try."
            }
            (6, 2) => {
                "A connector maps visual features into the decoder's input space. Train on paired images and captions while keeping the large backbones frozen."
            }
            (6, 4) => {
                "Compare descriptions of the same scene. Prefer claims supported by the frames. Penalize invented objects even when the wording sounds natural."
            }
            (6, 5) => {
                "Remove one object and repeat the question. A model that still names the object may rely on language patterns more than the picture."
            }
            (6, 3) => {
                "Combine features from ordered video frames. Reverse a clip and check if the narrator can tell an arrival from a departure."
            }
            (7, 2) => {
                "Route each token to a few experts. Monitor load throughout training. Sparse computation saves arithmetic, but every expert still needs storage."
            }
            (7, 3) => {
                "Tune the experts on realistic tasks. Watch which devices fill first. Communication and a busy expert can hold up a whole batch."
            }
            (7, 4) => {
                "Compare answers on rare tasks. Check solutions automatically where possible and use human preferences when the task needs judgement."
            }
            (7, 5) => {
                "Replay a mix of tasks at peak demand. Compare answer quality, memory use, throughput and the wait for the slowest requests."
            }
            (8, 5) => {
                "Replay complete shifts with the same starting conditions. Compare late deliveries, distance and missed stops across policies."
            }
            (9, 2) => {
                "Predict tokens from long streams. Compressed state can reduce memory use during decoding. Compare it with attention on details from much earlier."
            }
            (9, 3) => {
                "Increase document length in stages. Vary where the answer is buried, then combine clues across sections to test what the model can actually use."
            }
            (9, 4) => {
                "Rank answers against the right edition of the manual. A plausible quote from an obsolete page can be worse than admitting uncertainty."
            }
            (9, 5) => {
                "Test whether recall changes with the position of a clue. Measure the time to read the prompt separately from time per generated token."
            }
            (10, 0) => {
                "Record the goal, available tools, actions, observations and final state. Include failed attempts and recoveries, with sensitive fields removed."
            }
            (10, 2) => {
                "Adapt a language model to choose a tool and provide valid arguments. The application checks permissions, executes the call and returns an observation."
            }
            (10, 3) => {
                "Teach the next decision from tool results. Include examples where the correct response is to ask for approval, retry, or stop."
            }
            (10, 4) => {
                "Use a sandbox to score task completion, side effects and cost. Enforce spending and permission limits outside the learned policy."
            }
            (10, 5) => {
                "Inspect the final state after several fresh attempts. A successful message can hide a failed action. Count how often every trial succeeds."
            }
            (11..=13, 0) => {
                "Fictional trial. Agree on the scope and budget before experiments begin. Isolate fresh test cases from all proposal and training data."
            }
            (11, 2) => {
                "Train a proposer on previous changes and measured outcomes. A better proposal on one task says little about future rounds of improvement."
            }
            (11, 3) => {
                "Tune proposed changes against a fixed budget. Compare with a team that spends the same compute without using the proposer."
            }
            (11, 4) => {
                "Require approval before applying each change. Keep the scorer independent and preserve a rollback checkpoint for the next round."
            }
            (11, 5) => {
                "Replay successive versions from the same starting point. Check that gains survive new tasks, fresh seeds and equal compute."
            }
            (12, 2) => {
                "Combine several task families. Reserve entire families for later tests so the team can distinguish broad transfer from repeated examples."
            }
            (12, 3) => {
                "Measure how much feedback a new task requires. Test whether the system can learn a changed rule with only a few examples."
            }
            (12, 4) => {
                "Compare confidence with the fraction of answers that are right. Check each domain separately and measure how often the system asks for help."
            }
            (12, 5) => {
                "An outside team introduces unfamiliar tasks. The sponsor's threshold is a game rule. No single score settles what counts as general intelligence."
            }
            (13, 2) => {
                "Fictional trial. Fit a candidate to difficult tasks under a fixed compute budget. Track where the team can still verify the answers independently."
            }
            (13, 3) => {
                "Train reviewers to break difficult claims into smaller checks. Shared blind spots can make two reviewers agree on the same wrong answer."
            }
            (13, 4) => {
                "Compare independent evidence and investigate disagreements. The council can restrict deployment even when the candidate performs well."
            }
            (13, 5) => {
                "The fictional council judges the submitted evidence. Passing its test cannot establish superiority over people in every field."
            }
            (8, 1) => {
                "A policy chooses actions. Compare the outcomes of routes across a whole shift. A quick first delivery can leave later pickups far away."
            }
            (14, 0) => {
                "Pair each line of text with its recording. Track which uses each narrator agreed to and keep a way to remove withdrawn recordings."
            }
            (14, 3) => {
                "Text-to-speech turns a script into sound. Learn how punctuation, stress and duration change the rhythm of a sentence."
            }
            (15, 0) => {
                "Keep multiple scans of the same form together when splitting the data. A cleaner scan of a test page can give away the answer."
            }
            (15, 3) => {
                "Optical character recognition turns pixels into text. Page layout helps link each value to its heading and recover reading order."
            }
            (16, 0) => {
                "Collect questions with relevant passages and plausible wrong matches. Keep test documents out of training."
            }
            (16, 3) => {
                "Embeddings represent meaning with vectors. Retrieval-augmented generation (RAG) supplies matching passages to a generator as context."
            }
            (17, 0) => {
                "Pair licensed photographs with accurate descriptions. Reserve unseen products to check whether new mockups preserve important details."
            }
            (17, 2) => {
                "A diffusion model learns to remove noise introduced into training images. Generation starts from noise and refines it over several steps."
            }
            (17, 3) => {
                "Adapt the generator to the catalog. Compare unseen products to check whether a style change also alters their shape or packaging."
            }
            (17, 4) => {
                "Ask reviewers to compare mockups with the real product. An attractive result can still show a feature the customer will never receive."
            }
            (17, 5) => {
                "Use fresh prompts and several random seeds. Check object count, shape and colour separately from whether buyers like an image."
            }
            _ => NOTES[self.phase()],
        }
    }
}
