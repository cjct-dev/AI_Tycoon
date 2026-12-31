//! Fit the inbox classifier and compare training and validation loss.
use super::Lesson;
use std::sync::LazyLock;

type Email = (i32, i32, bool); // Link count, flagged word count, spam label.
const SAMPLES: [Email; 16] = [
    (0, 0, false),
    (1, 0, false),
    (0, 1, false),
    (1, 1, false),
    (2, 0, false),
    (0, 2, false),
    (3, 0, false),
    (2, 1, false),
    (1, 2, true),
    (0, 3, true),
    (2, 2, true),
    (3, 2, true),
    (3, 3, true),
    (2, 3, true),
    (1, 3, true),
    (3, 1, true),
];

/// This is *validation* data, since the player uses it to choose a cutoff.
/// Two messages have different labels from examples with identical features.
pub const VALIDATION: [Email; 6] = [
    (1, 0, false),
    (2, 2, false),
    (3, 0, false),
    (0, 1, true),
    (1, 3, true),
    (3, 2, true),
];

impl Lesson {
    pub fn move_cutoff(&mut self, delta: i32) {
        self.threshold = self.threshold.saturating_add(delta).clamp(10, 90);
        self.record();
    }
    pub fn rewind(&mut self) {
        self.weights = [0.; 3];
        self.epoch = 0;
        self.threshold = 50;
    }
    pub fn predict(&self, x: i32, y: i32) -> f32 {
        let [a, b, c] = self.weights;
        let z = a * (x as f32 - 1.5) + b * (y as f32 - 1.5) + c;
        1. / (1. + (-z).exp())
    }
    pub fn step(&mut self) {
        self.train();
        self.record();
    }
    /// Full-batch gradient descent on mean binary cross entropy, learning rate 1.
    fn train(&mut self) {
        let mut gradient = [0.; 3];
        for (x, y, label) in SAMPLES {
            let error = self.predict(x, y) - label as u8 as f32;
            gradient[0] += error * (x as f32 - 1.5);
            gradient[1] += error * (y as f32 - 1.5);
            gradient[2] += error;
        }
        for (w, d) in self.weights.iter_mut().zip(gradient) {
            *w -= d / SAMPLES.len() as f32
        }
        self.epoch += 1;
    }
    fn log_loss(&self, rows: &[Email]) -> f32 {
        rows.iter()
            .map(|&(x, y, spam)| {
                let p = self.predict(x, y);
                let likelihood = if spam { p } else { 1. - p };
                -likelihood.max(1e-6).ln()
            })
            .sum::<f32>()
            / rows.len() as f32
    }
    pub fn loss(&self) -> f32 {
        self.log_loss(&SAMPLES)
    }
    pub fn classify(&self, x: i32, y: i32) -> (f32, bool) {
        let score = self.predict(x, y);
        (score, score * 100. >= self.threshold as f32)
    }
    pub fn errors(&self) -> (usize, usize) {
        let mut false_alarms = 0;
        let mut missed = 0;
        for (x, y, spam) in VALIDATION {
            let (_, block) = self.classify(x, y);
            false_alarms += usize::from(block && !spam);
            missed += usize::from(!block && spam);
        }
        (false_alarms, missed)
    }
}

/// A fresh, independent classifier trained once for the checkpoint explorer.
/// This curve is computed from the same examples the mail screen uses.
pub static CURVE: LazyLock<[(f32, f32); 21]> = LazyLock::new(|| {
    let mut model = Lesson::default();
    std::array::from_fn(|_| {
        let point = (model.loss(), model.log_loss(&VALIDATION));
        model.train();
        point
    })
});
pub static BEST_CHECKPOINT: LazyLock<usize> = LazyLock::new(|| {
    CURVE
        .iter()
        .enumerate()
        .min_by(|a, b| a.1.1.total_cmp(&b.1.1))
        .unwrap()
        .0
});
