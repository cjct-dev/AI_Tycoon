//! Small, offline experiments for specialist projects. Sizes, timings, sample
//! documents, model outputs and permission scenarios are all invented. See
//! docs/academy.md for the corresponding methods and their limitations.

/// Seven bars in clockwise order from the top, with the middle bar last.
/// We know the layout of this label, so digit segmentation is already done.
const DIGITS: [u8; 10] = [0x3f, 0x06, 0x5b, 0x4f, 0x66, 0x6d, 0x7d, 0x07, 0x7f, 0x6f];
pub const LABELS: [[usize; 3]; 2] = [[5, 8, 2], [9, 6, 4]];

#[derive(Clone, Copy)]
pub struct Scan {
    pub sample: usize,
    pub threshold: usize,
}
impl Default for Scan {
    fn default() -> Self {
        Self {
            sample: 0,
            threshold: 1,
        }
    }
}
impl Scan {
    pub fn brightness(self, digit: usize, bar: usize) -> u8 {
        let printed = DIGITS[LABELS[self.sample][digit]] & (1 << bar) != 0;
        match (self.sample, digit, bar, printed) {
            (0, 1, 4 | 5, true) => 162, // Two faded strokes.
            (0, _, _, true) => 108,
            (1, _, _, true) => 38,
            (1, 0, 4, false) | (1, 1, 1, false) => 111, // Ghost marks on reused paper.
            (1, 2, _, false) => 171,
            _ => 249,
        }
    }
    pub fn ink(self, digit: usize, bar: usize) -> bool {
        self.brightness(digit, bar) < [65, 130, 195][self.threshold]
    }
    pub fn recognize(self) -> [Option<usize>; 3] {
        std::array::from_fn(|i| {
            let mask = (0..7).fold(0u8, |m, j| m | ((self.ink(i, j) as u8) << j));
            DIGITS.iter().position(|&template| template == mask)
        })
    }
    pub fn correct(self) -> bool {
        self.recognize() == LABELS[self.sample].map(Some)
    }
}

/// A timing plan for a licensed synthetic voice. Keep the comma pause separate
/// from the speaking rate. No sound, personal recording or voice model is used.
#[derive(Clone, Copy)]
pub struct Voice {
    pub script: usize,
    pub expansion: usize,
    pub pause: usize,
    pub rate: usize,
}
impl Default for Voice {
    fn default() -> Self {
        Self {
            script: 0,
            expansion: 1,
            pause: 0,
            rate: 1,
        }
    }
}
impl Voice {
    pub const LIMIT: i32 = 2400;
    pub fn segments(self) -> [(&'static str, i32); 8] {
        let spoken = [("Doctor", 520), ("Drive", 370)][self.expansion];
        let mut line = if self.script == 0 {
            [
                spoken,
                ("Lee", 330),
                ("", 0),
                ("your", 300),
                ("taxi", 500),
                ("is", 145),
                ("here", 365),
                ("", 0),
            ]
        } else {
            [
                ("Pine", 340),
                spoken,
                ("", 0),
                ("change", 450),
                ("here", 365),
                ("for", 220),
                ("campus", 560),
                ("", 0),
            ]
        };
        let speed = [85, 100, 125][self.rate];
        for (_, ms) in &mut line {
            *ms = (*ms * 100 + speed / 2) / speed;
        }
        line[2].1 = [0, 200, 500][self.pause];
        line
    }
    pub fn duration(self) -> i32 {
        self.segments().iter().map(|s| s.1).sum()
    }
    pub fn meets_brief(self) -> bool {
        self.expansion == self.script && self.pause > 0 && self.duration() <= Self::LIMIT
    }
}

// Scores use two-dimensional vectors assigned by hand. A source can be close
// to a query yet out of date, or silent on the requested detail.
pub const SOURCES: [(&str, &str, [f32; 2]); 3] = [
    ("Archived", "Returns accepted within 30 days.", [10., 1.]),
    ("Current", "Send purchases back within 14 days.", [7., 2.]),
    ("Current", "Delivery takes three business days.", [1., 9.]),
];
pub const NO_EVIDENCE: usize = SOURCES.len();
pub struct Question {
    pub text: &'static str,
    vector: [f32; 2],
    pub answer: usize,
    pub explanation: &'static str,
}
pub const QUESTIONS: [Question; 3] = [
    Question {
        text: "How long do I have to return an order?",
        vector: [10., 1.],
        answer: 1,
        explanation: "The current policy says 14 days. The closest match uses older wording and the wrong deadline. Check dates before quoting a source.",
    },
    Question {
        text: "How soon will my parcel arrive?",
        vector: [0., 10.],
        answer: 2,
        explanation: "The delivery note supports three business days. Related meaning can bring a useful passage to the top even when the exact words differ.",
    },
    Question {
        text: "Where can I collect a parcel in person?",
        vector: [3., 8.],
        answer: NO_EVIDENCE,
        explanation: "The delivery note is a strong match but gives no pickup address. A grounded assistant should say it lacks that detail or request a better source.",
    },
];

#[derive(Default, Clone, Copy)]
pub struct Search {
    pub query: usize,
    pub citations: [Option<usize>; QUESTIONS.len()],
}
impl Search {
    pub fn ranking(self) -> [(usize, f32); SOURCES.len()] {
        let [x, y] = QUESTIONS[self.query].vector;
        let mut scores = std::array::from_fn(|i| {
            let [a, b] = SOURCES[i].2;
            (
                i,
                (a * x + b * y) / ((x * x + y * y).sqrt() * (a * a + b * b).sqrt()),
            )
        });
        scores.sort_by(|l, r| r.1.total_cmp(&l.1));
        scores
    }
    pub fn supported(self) -> bool {
        self.citations[self.query] == Some(QUESTIONS[self.query].answer)
    }
}

/// One forward diffusion sample and a one-step estimate of its clean input.
/// The player may subtract a multiple of the *known* noise. Real denoisers
/// must estimate it, and usually make several predictions during sampling.
#[derive(Default, Clone, Copy)]
pub struct Denoise {
    pub shot: usize,
    pub estimate: usize,
}
impl Denoise {
    fn noise_scale(self) -> f32 {
        [0.4, 0.8][self.shot]
    }
    fn subtraction(self) -> f32 {
        [0.2, 0.4, 0.6, 0.8][self.estimate]
    }
    pub fn residual(self) -> f32 {
        let sigma = self.noise_scale();
        (sigma - self.subtraction()) / (1. - sigma * sigma).sqrt()
    }
    pub fn sample(self, clean: f32, noise: f32) -> f32 {
        let sigma = self.noise_scale();
        (1. - sigma * sigma).sqrt() * clean + sigma * noise
    }
    pub fn recover(self, noisy: f32, noise: f32) -> f32 {
        let sigma = self.noise_scale();
        (noisy - self.subtraction() * noise) / (1. - sigma * sigma).sqrt()
    }
}

pub const TARGET: [&str; 8] = [
    "The", "store", "is", "open", "until", "six", "this", "evening",
];
const DRAFTS: [[&str; 8]; 3] = [
    TARGET,
    [
        "The", "store", "was", "open", "until", "five", "this", "evening",
    ],
    ["Our", "shop", "has", "closed", "at", "noon", "on", "Sunday"],
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    Direct,
    Accepted,
    Corrected,
    Bonus,
}

pub struct Decoded {
    pub tokens: [(&'static str, Origin); TARGET.len()],
    pub draft_ms: usize,
    pub target_ms: usize,
}
impl Decoded {
    pub const VERIFY_MS: usize = 12;
    pub const GUESS_MS: usize = 2;
    pub const BASELINE_MS: usize = Self::VERIFY_MS * TARGET.len();
    pub fn latency(&self) -> usize {
        self.draft_ms + self.target_ms
    }
}

/// Simplified greedy speculative decoding. Assume one target call can verify
/// a draft and offer one more token for 12 ms. Drafting costs 2 ms per token.
/// Ignore setup, memory movement, sampling and the cost of longer contexts.
#[derive(Default, Clone, Copy)]
pub struct Decoder {
    pub model: usize,
    pub lookahead: usize,
}
impl Decoder {
    pub fn decode(self) -> Decoded {
        use Origin::*;
        let draft = DRAFTS[self.model];
        let window = [0, 1, 2, 4][self.lookahead];
        let mut result = Decoded {
            tokens: TARGET.map(|t| (t, Direct)),
            draft_ms: 0,
            target_ms: 0,
        };
        let mut pos = 0;
        while pos < TARGET.len() {
            let end = (pos + window).min(TARGET.len());
            result.draft_ms += Decoded::GUESS_MS * (end - pos);
            result.target_ms += Decoded::VERIFY_MS;
            while pos < end && draft[pos] == TARGET[pos] {
                result.tokens[pos] = (draft[pos], Accepted);
                pos += 1;
            }
            if pos < TARGET.len() {
                let origin = if window == 0 {
                    Direct
                } else if pos < end {
                    Corrected
                } else {
                    Bonus
                };
                result.tokens[pos] = (TARGET[pos], origin);
                pos += 1;
            }
        }
        result
    }
    pub fn fastest(self) -> bool {
        let time = self.decode().latency();
        (0..4).all(|lookahead| time <= (Self { lookahead, ..self }).decode().latency())
    }
}

/// Each package is an inventory in a fictional scenario. The open case uses
/// a simplified interpretation of the Open Source AI Definition 1.0.
pub const COMPONENTS: [(&str, &str); 6] = [
    ("Paper", "Methods and results"),
    ("API access", "Call a hosted service"),
    ("Parameters", "Weights and settings"),
    ("Source code", "Training and inference"),
    ("Data details", "Sources and processing"),
    ("Open terms", "Use, study, modify, share"),
];
pub const REQUESTS: [(&str, &str, &str); 4] = [
    (
        "Paper",
        "A reviewer only needs a written account of the methods and results.",
        "A paper explains what happened. Readers still need other resources to run or change the system.",
    ),
    (
        "Online",
        "A client wants to send requests to your hosted model. Keep the model in your lab.",
        "An API lets the client request answers while you run the model and pay the serving bill.",
    ),
    (
        "Offline",
        "A tester has the code and permission. Send only the learned parameters for offline use.",
        "Weights and settings let this tester run a local copy. Access to weights alone does not establish open-source status.",
    ),
    (
        "Open source",
        "Share a modifiable system with the materials and rights to study and reproduce it.",
        "This simplified package includes code, parameters, data information and open terms. Actual releases need a detailed rights and risk review.",
    ),
];

#[derive(Clone, Copy, Default)]
pub struct Package {
    pub client: usize,
    items: [u8; REQUESTS.len()],
}
impl Package {
    const REQUIRED: [u8; REQUESTS.len()] = [0b000001, 0b000010, 0b000100, 0b111100];
    pub fn toggle(&mut self, item: usize) {
        if item < COMPONENTS.len() {
            self.items[self.client] ^= 1 << item;
        }
    }
    pub fn has(self, item: usize) -> bool {
        self.items[self.client] & (1 << item) != 0
    }
    pub fn matches(self) -> bool {
        self.items[self.client] == Self::REQUIRED[self.client]
    }
    pub fn extras(self) -> bool {
        self.items[self.client] & !Self::REQUIRED[self.client] != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_plausible_reading_can_still_be_wrong() {
        let mut s = Scan::default();
        assert_eq!(s.recognize(), [5, 3, 2].map(Some));
        s.threshold = 2;
        assert!(s.correct());
        s.sample = 1;
        assert!(!s.correct());
        s.threshold = 0;
        assert!(s.correct());
    }
    #[test]
    fn voice_preserves_pause_and_selects_expansion_in_context() {
        let mut voice = Voice {
            script: 0,
            expansion: 0,
            rate: 1,
            pause: 1,
        };
        assert_eq!(voice.duration(), 2360);
        assert!(voice.meets_brief());
        voice.script = 1;
        voice.expansion = 1;
        assert!(voice.duration() > Voice::LIMIT);
        voice.rate = 2;
        assert_eq!(voice.segments()[2].1, 200);
        assert!(voice.meets_brief());
    }
    #[test]
    fn similar_documents_can_be_stale_or_irrelevant() {
        let mut s = Search::default();
        assert_eq!(s.ranking()[0].0, 0);
        assert_ne!(QUESTIONS[s.query].answer, 0);
        s.query = 2;
        let (source, score) = s.ranking()[0];
        assert!(score > 0.95 && source != QUESTIONS[s.query].answer);
    }
    #[test]
    fn known_noise_is_reversible_before_display_clipping() {
        for (shot, estimate) in [(0, 1), (1, 3)] {
            let d = Denoise { shot, estimate };
            for clean in [-0.8, 0., 0.9] {
                let noisy = d.sample(clean, 1.7);
                assert!((d.recover(noisy, 1.7) - clean).abs() < 1e-5);
                assert_eq!(d.residual(), 0.);
            }
        }
    }
    #[test]
    fn drafts_preserve_output_and_change_latency() {
        for (model, optimal) in [3, 2, 0].into_iter().enumerate() {
            for lookahead in 0..4 {
                let d = Decoder { model, lookahead };
                assert_eq!(d.decode().tokens.map(|t| t.0), TARGET);
                assert_eq!(d.fastest(), lookahead == optimal);
            }
        }
        assert_eq!(Decoder::default().decode().latency(), 96);
        assert_eq!(
            Decoder {
                model: 0,
                lookahead: 3
            }
            .decode()
            .latency(),
            38
        );
    }
    #[test]
    fn an_open_package_needs_more_than_weights() {
        let mut kit = Package {
            client: 3,
            ..Default::default()
        };
        for i in 2..COMPONENTS.len() {
            assert!(!kit.matches());
            kit.toggle(i);
        }
        assert!(kit.matches());
        kit.client = 2;
        assert!(!kit.has(2));
        kit.toggle(2);
        assert!(kit.matches());
    }
}
