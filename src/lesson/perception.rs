//! Edge detection and word-level caption alignment.
use std::sync::LazyLock;

/// A fixed three-by-three Sobel operator. Both photos use the same five-by-five
/// brightness samples, rotated a quarter turn to change the edge orientation.
#[derive(Clone, Copy)]
pub struct Edge {
    pub photo: usize,
    pub filter: usize,
    pub x: usize,
    pub y: usize,
}
impl Default for Edge {
    fn default() -> Self {
        Self {
            photo: 0,
            filter: 0,
            x: 2,
            y: 2,
        }
    }
}
impl Edge {
    pub const TARGET: f32 = 80.;
    pub fn brightness(self, x: usize, y: usize) -> i32 {
        let photo = [
            [14, 25, 56, 64, 70],
            [12, 22, 78, 80, 81],
            [4, 19, 98, 96, 94],
            [12, 22, 80, 80, 75],
            [17, 29, 54, 64, 65],
        ];
        if self.photo == 0 {
            photo[y][x]
        } else {
            photo[x][4 - y]
        }
    }
    pub fn weight(self, x: usize, y: usize) -> i32 {
        let weights = [[-1, 0, 1], [-2, 0, 2], [-1, 0, 1]];
        if self.filter == 0 {
            weights[y][x]
        } else {
            weights[x][y]
        }
    }
    pub fn contrast(self) -> f32 {
        let mut total = 0;
        for y in 0..3 {
            for x in 0..3 {
                total += self.weight(x, y) * self.brightness(self.x - 1 + x, self.y - 1 + y);
            }
        }
        total.abs() as f32 / 4.
    }
}

pub struct CaptionCase {
    pub reference: &'static str,
    pub candidates: [&'static str; 2],
    pub answer: usize,
    pub explanation: &'static str,
}
pub const CAPTIONS: [CaptionCase; 3] = [
    CaptionCase {
        reference: "deliver four crates to platform nine at noon",
        candidates: [
            "deliver four crates to platform five at noon",
            "please deliver four crates to platform nine at noon thanks",
        ],
        answer: 1,
        explanation: "One wrong number sends the driver to the wrong platform. Two extra polite words raise the error rate but keep the instructions intact.",
    },
    CaptionCase {
        reference: "do not switch the lights on before seven",
        candidates: [
            "please do not switch the lights on before seven",
            "do switch the lights on before eleven",
        ],
        answer: 0,
        explanation: "Dropping 'not' reverses the instruction and 'eleven' changes the time. Here the caption with fewer errors also preserves the meaning.",
    },
    CaptionCase {
        reference: "the red line will close at eight",
        candidates: [
            "the red line will close at nine",
            "red line will close at eight",
        ],
        answer: 1,
        explanation: "Both captions have one error. Losing 'the' matters less to a passenger than getting the closing time wrong. Inspect the kinds of mistakes too.",
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change<'a> {
    Replace(&'a str, &'a str),
    Insert(&'a str),
    Omit(&'a str),
}

#[derive(Default, Debug, PartialEq, Eq)]
pub struct Edits<'a> {
    pub wrong: usize,
    pub extra: usize,
    pub missing: usize,
    /// Token position in the caption. An omission is just before that index.
    pub details: Vec<(usize, Change<'a>)>,
}
impl Edits<'_> {
    pub fn count(&self) -> usize {
        self.details.len()
    }
}

/// Minimum word edits (Levenshtein distance), with equal costs. Keep the
/// small matrix to show *which* word changed as well as the total rate.
/// Break ties consistently, preferring a replacement and then an omission.
pub(super) fn align<'a>(reference: &'a str, hypothesis: &'a str) -> Edits<'a> {
    let expected = reference.split_whitespace().collect::<Vec<_>>();
    let heard = hypothesis.split_whitespace().collect::<Vec<_>>();
    let mut cost = vec![vec![0; heard.len() + 1]; expected.len() + 1];
    for (x, n) in cost[0].iter_mut().enumerate() {
        *n = x;
    }
    for (y, word) in expected.iter().enumerate() {
        cost[y + 1][0] = y + 1;
        for (x, guess) in heard.iter().enumerate() {
            let replacement = cost[y][x] + usize::from(word != guess);
            cost[y + 1][x + 1] = replacement.min(1 + cost[y][x + 1].min(cost[y + 1][x]));
        }
    }
    let (mut y, mut x) = (expected.len(), heard.len());
    let mut edits = Edits::default();
    while x > 0 || y > 0 {
        let score = cost[y][x];
        if x > 0
            && y > 0
            && score == cost[y - 1][x - 1] + usize::from(expected[y - 1] != heard[x - 1])
        {
            x -= 1;
            y -= 1;
            if expected[y] != heard[x] {
                edits.wrong += 1;
                edits
                    .details
                    .push((x, Change::Replace(expected[y], heard[x])));
            }
        } else if y > 0 && score == 1 + cost[y - 1][x] {
            y -= 1;
            edits.missing += 1;
            edits.details.push((x, Change::Omit(expected[y])));
        } else {
            x -= 1;
            edits.extra += 1;
            edits.details.push((x, Change::Insert(heard[x])));
        }
    }
    edits.details.reverse();
    edits
}

pub static EDITS: LazyLock<[[Edits<'static>; 2]; CAPTIONS.len()]> = LazyLock::new(|| {
    std::array::from_fn(|i| {
        CAPTIONS[i]
            .candidates
            .map(|words| align(CAPTIONS[i].reference, words))
    })
});
