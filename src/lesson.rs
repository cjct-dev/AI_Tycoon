//! The academy is a separate, deterministic sandbox. It never mutates a company.
//! The email, forecast and reply experiments fit small models. The others
//! use explicit assumptions and fictional review cases.
//!
//! Background reading for the examples
//! - https://developers.google.com/machine-learning/crash-course/classification/thresholding
//! - https://developers.google.com/machine-learning/crash-course/overfitting/overfitting
//! - https://huggingface.co/docs/transformers/v4.50.0/en/kv_cache
//! - https://docs.nvidia.com/deeplearning/triton-inference-server/user-guide/docs/tutorials/Conceptual_Guide/Part_2-improving_resource_utilization/README.html
//! - https://inst.eecs.berkeley.edu/~cs188/textbook/mdp/markov-decision-processes.html
//! - https://arxiv.org/abs/1706.03762 (Transformers)
//! - https://arxiv.org/abs/2203.02155 (human feedback)
//! - https://arxiv.org/abs/2312.00752 (selective state spaces)
//! - https://arxiv.org/abs/2311.02462 (operational definitions of AGI)
//! - https://docs.opencv.org/4.x/d2/d2c/tutorial_sobel_derivatives.html
//! - https://www.tensorflow.org/tutorials/images/transfer_learning
//! - https://huggingface.co/learn/audio-course/en/chapter5/evaluation

pub mod classification;
pub mod feedback;
pub mod forecast;
pub mod models;
pub mod operations;
pub mod perception;
pub mod reliability;
pub mod studio;

use classification::{BEST_CHECKPOINT, CURVE};
use models::{CLAIMS, Chain, Completion, PHASES};
use operations::{DEMAND, Memory, Queue, best_order};
use perception::{CAPTIONS, Edge};

/// Topic indices also identify badge slots on disk. Preserve them when adding
/// material, even if the display order changes.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Topic {
    #[default]
    Spam,
    Validation,
    Memory,
    Queues,
    Stock,
    Vision,
    Ocr,
    Speech,
    Voice,
    Openness,
    Retrieval,
    Tokens,
    Training,
    Diffusion,
    Decoding,
    Structure,
    Agents,
    Evidence,
    Reliability,
    Feedback,
}
pub const PAGE_SIZE: usize = 10;
impl Topic {
    /// Each page has its own bookmark. Badge slots follow the topic IDs.
    pub fn page(self) -> usize {
        usize::from(self as usize >= PAGE_SIZE)
    }
}
pub const TOPICS: [Topic; 20] = [
    Topic::Spam,
    Topic::Validation,
    Topic::Memory,
    Topic::Queues,
    Topic::Stock,
    Topic::Vision,
    Topic::Ocr,
    Topic::Speech,
    Topic::Voice,
    Topic::Openness,
    Topic::Retrieval,
    Topic::Tokens,
    Topic::Training,
    Topic::Diffusion,
    Topic::Decoding,
    Topic::Structure,
    Topic::Agents,
    Topic::Evidence,
    Topic::Reliability,
    Topic::Feedback,
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Experiment {
    Open(Topic),
    Notes(bool),
    Preview,
    Checkpoint(usize),
    Precision(usize),
    Context(usize),
    Users(usize),
    Traffic(usize),
    Batch(usize),
    Delay(usize),
    Demand(usize),
    Stock(usize),
    Photo(usize),
    Filter(usize),
    Focus(usize, usize),
    Label(usize),
    Threshold(usize),
    Clip(usize),
    Caption(usize),
    Script(usize),
    Expansion(usize),
    Rate(usize),
    Pause(usize),
    Query(usize),
    Cite(usize),
    Prompt(usize),
    Mask(usize),
    Temperature(usize),
    Stage(usize),
    Answer(usize),
    Object(usize),
    Subtract(usize),
    Drafter(usize),
    Ahead(usize),
    Request(usize),
    Include(usize),
    Architecture(usize),
    Length(usize),
    Success(usize),
    Steps(usize),
    Review(usize),
    Claim(usize),
    Verdict(usize),
    Trial(reliability::Control),
    Feedback(feedback::Control),
}

pub struct Lesson {
    pub topic: Topic,
    pub bookmarks: [Topic; 2],
    pub notes: bool,
    pub preview: [bool; TOPICS.len()],
    pub weights: [f32; 3],
    pub threshold: i32,
    pub epoch: i32,
    pub checkpoint: usize,
    pub memory: Memory,
    pub queue: Queue,
    pub demand: usize,
    pub stock: usize,
    pub edge: Edge,
    pub scan: studio::Scan,
    pub clip: usize,
    pub captions: [Option<usize>; CAPTIONS.len()],
    pub voice: studio::Voice,
    pub search: studio::Search,
    pub completion: Completion,
    pub stage: usize,
    pub answers: [Option<usize>; PHASES.len()],
    pub denoise: studio::Denoise,
    pub decoder: studio::Decoder,
    pub package: studio::Package,
    pub architecture: usize,
    pub length: usize,
    pub chain: Chain,
    pub trial: reliability::Trial,
    pub feedback: feedback::Lab,
    pub claim: usize,
    pub verdicts: [Option<usize>; CLAIMS.len()],
    // Each bit remembers one solved case. Exploring other settings leaves
    // previously earned badges intact.
    solved: [u8; TOPICS.len()],
}
impl Default for Lesson {
    fn default() -> Self {
        Self {
            topic: Topic::Spam,
            bookmarks: [TOPICS[0], TOPICS[PAGE_SIZE]],
            notes: false,
            preview: [false; TOPICS.len()],
            weights: [0.; 3],
            threshold: 50,
            epoch: 0,
            checkpoint: 12,
            memory: Memory {
                precision: 0,
                context: 2,
                users: 1,
            },
            queue: Queue::default(),
            demand: 1,
            stock: 2,
            edge: Edge::default(),
            scan: studio::Scan::default(),
            clip: 0,
            captions: [None; CAPTIONS.len()],
            voice: studio::Voice::default(),
            search: studio::Search::default(),
            completion: Completion {
                temperature: 1,
                ..Default::default()
            },
            stage: 0,
            answers: [None; PHASES.len()],
            denoise: studio::Denoise::default(),
            decoder: studio::Decoder::default(),
            package: studio::Package::default(),
            architecture: 0,
            length: 1,
            chain: Chain {
                success: 1,
                steps: 2,
                review: 0,
            },
            trial: reliability::Trial::default(),
            feedback: feedback::Lab::default(),
            claim: 0,
            verdicts: [None; CLAIMS.len()],
            solved: [0; TOPICS.len()],
        }
    }
}
impl Lesson {
    pub fn explore(&mut self, event: Experiment) {
        use Experiment::*;
        match event {
            Open(topic) => {
                self.topic = topic;
                self.bookmarks[topic.page()] = topic;
                self.notes = false;
                return;
            }
            Notes(notes) => {
                self.notes = notes;
                return;
            }
            Preview => {
                self.preview[self.topic as usize] = true;
                return;
            }
            Checkpoint(i) => self.checkpoint = i.min(CURVE.len() - 1),
            Precision(i) => self.memory.precision = i.min(2),
            Context(i) => self.memory.context = i.min(2),
            Users(i) => self.memory.users = i.min(2),
            Traffic(i) => self.queue.traffic = i.min(1),
            Batch(i) => self.queue.batch = i.min(2),
            Delay(i) => self.queue.delay = i.min(2),
            Demand(i) => self.demand = i.min(2),
            Stock(i) => self.stock = i.min(2),
            Photo(i) => self.edge.photo = i.min(1),
            Filter(i) => self.edge.filter = i.min(1),
            Focus(x, y) => (self.edge.x, self.edge.y) = (x.clamp(1, 3), y.clamp(1, 3)),
            Label(i) => self.scan.sample = i.min(1),
            Threshold(i) => self.scan.threshold = i.min(2),
            Clip(i) => self.clip = i.min(CAPTIONS.len() - 1),
            Caption(i) => self.captions[self.clip] = Some(i.min(1)),
            Script(i) => self.voice.script = i.min(1),
            Expansion(i) => self.voice.expansion = i.min(1),
            Rate(i) => self.voice.rate = i.min(2),
            Pause(i) => self.voice.pause = i.min(2),
            Query(i) => self.search.query = i.min(studio::QUESTIONS.len() - 1),
            Cite(i) => self.search.citations[self.search.query] = Some(i.min(studio::NO_EVIDENCE)),
            Prompt(i) => self.completion.prompt = i.min(1),
            Mask(i) => self.completion.mask = i.min(1),
            Temperature(i) => self.completion.temperature = i.min(2),
            Stage(i) => self.stage = i.min(PHASES.len() - 1),
            Answer(i) => self.answers[self.stage] = Some(i.min(3)),
            Object(i) => self.denoise.shot = i.min(1),
            Subtract(i) => self.denoise.estimate = i.min(3),
            Drafter(i) => self.decoder.model = i.min(2),
            Ahead(i) => self.decoder.lookahead = i.min(3),
            Request(i) => self.package.client = i.min(studio::REQUESTS.len() - 1),
            Include(i) => self.package.toggle(i),
            Architecture(i) => self.architecture = i.min(2),
            Length(i) => self.length = i.min(3),
            Success(i) => self.chain.success = i.min(2),
            Steps(i) => self.chain.steps = i.min(2),
            Review(i) => self.chain.review = i.min(2),
            Trial(event) => self.trial.apply(event),
            Feedback(event) => self.feedback.apply(event),
            Claim(i) => self.claim = i.min(CLAIMS.len() - 1),
            Verdict(i) => self.verdicts[self.claim] = Some(i.min(1)),
        }
        self.record();
    }
    pub fn solved_case(&self, topic: Topic, index: usize) -> bool {
        self.solved[topic as usize] & (1 << index) != 0
    }
    pub fn badges(&self) -> [u8; TOPICS.len()] {
        self.solved
    }
    pub fn restore_badges(&mut self, badges: &[u8]) {
        for topic in TOPICS {
            let index = topic as usize;
            let mask = ((1_u16 << Self::case_count(topic)) - 1) as u8;
            self.solved[index] = badges.get(index).copied().unwrap_or(0) & mask;
        }
    }
    fn case_count(topic: Topic) -> usize {
        match topic {
            Topic::Queues | Topic::Vision | Topic::Ocr | Topic::Voice | Topic::Diffusion => 2,
            Topic::Stock => DEMAND.len(),
            Topic::Speech => CAPTIONS.len(),
            Topic::Retrieval => studio::QUESTIONS.len(),
            Topic::Training => PHASES.len(),
            Topic::Decoding => 3,
            Topic::Openness => studio::REQUESTS.len(),
            Topic::Evidence => CLAIMS.len(),
            Topic::Reliability => reliability::TASKS.len(),
            Topic::Feedback => feedback::TASKS.len(),
            _ => 1,
        }
    }
    pub fn progress(&self, topic: Topic) -> (usize, usize) {
        (
            self.solved[topic as usize].count_ones() as usize,
            Self::case_count(topic),
        )
    }
    pub fn completed(&self, topic: Topic) -> bool {
        let (solved, total) = self.progress(topic);
        solved == total
    }
    fn record(&mut self) {
        use Topic::*;
        let (index, success) = match self.topic {
            Spam => (0, self.epoch > 0 && self.errors() == (0, 1)),
            Validation => (0, self.checkpoint == *BEST_CHECKPOINT),
            Memory => (0, self.memory.full_load() && self.memory.fits()),
            Queues => (self.queue.traffic, self.queue.on_time()),
            Stock => (self.demand, self.stock == best_order(self.demand)),
            Vision => (self.edge.photo, self.edge.contrast() >= Edge::TARGET),
            Ocr => (self.scan.sample, self.scan.correct()),
            Speech => (
                self.clip,
                self.captions[self.clip] == Some(CAPTIONS[self.clip].answer),
            ),
            Voice => (self.voice.script, self.voice.meets_brief()),
            Retrieval => (self.search.query, self.search.supported()),
            Tokens => (
                0,
                self.completion.probabilities().1[1] >= Completion::CLOTH_TARGET,
            ),
            Training => (
                self.stage,
                self.answers[self.stage] == Some(PHASES[self.stage].answer),
            ),
            Diffusion => (self.denoise.shot, self.denoise.residual() == 0.),
            Decoding => (self.decoder.model, self.decoder.fastest()),
            Openness => (self.package.client, self.package.matches()),
            Structure => (0, self.architecture == 1 && self.length == 3),
            Agents => (0, self.chain.meets_goal()),
            Reliability => (self.trial.task, self.trial.solved()),
            Feedback => (self.feedback.task, self.feedback.solved()),
            Evidence => (
                self.claim,
                self.verdicts[self.claim] == Some(CLAIMS[self.claim].answer),
            ),
        };
        if success {
            self.solved[self.topic as usize] |= 1 << index;
        }
    }
}

#[cfg(test)]
mod tests;
