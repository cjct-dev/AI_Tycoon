//! Memory requirements, queue scheduling and stock decisions.
#[derive(Clone, Copy, Default)]
pub struct Memory {
    pub precision: usize,
    pub context: usize,
    pub users: usize,
}
#[derive(Clone, Copy, Default)]
pub struct Queue {
    pub traffic: usize,
    pub batch: usize,
    pub delay: usize,
}

impl Memory {
    pub const LIMIT_GB: f32 = 24.;
    pub fn full_load(self) -> bool {
        self.context == 2 && self.users == 2
    }
    pub fn fits(self) -> bool {
        self.components().iter().sum::<f32>() <= Self::LIMIT_GB
    }
    /// Decimal GB in an invented 8B-parameter inference deployment. 128,000
    /// bytes of KV cache per token per active user is an explicit assumption.
    pub fn components(self) -> [f32; 3] {
        let bits = [16., 8., 4.][self.precision];
        let tokens = [2_000., 8_000., 16_000.][self.context];
        let users = [1., 4., 8.][self.users];
        [8. * bits / 8., tokens * users * 128_000. / 1e9, 2.]
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Request {
    pub arrival: i32,
    pub start: i32,
    pub finish: i32,
}
impl Request {
    pub fn latency(self) -> i32 {
        self.finish - self.arrival
    }
}
impl Queue {
    pub fn limit(self) -> i32 {
        [26, 20][self.traffic]
    }
    pub fn on_time(self) -> bool {
        self.simulate().iter().all(|r| r.latency() <= self.limit())
    }
    /// One worker with FIFO admission. A batch launches when it is full or
    /// the oldest request reaches its wait limit, whichever happens first.
    /// A busy worker can cause actual waits to exceed that limit.
    pub fn simulate(self) -> [Request; 8] {
        let arrivals = if self.traffic == 0 {
            [0, 3, 6, 9, 12, 15, 18, 21]
        } else {
            [0, 1, 2, 3, 30, 31, 32, 33]
        };
        let batch = [1, 4, 8][self.batch];
        let delay = [0, 4, 12][self.delay];
        let mut requests = [Request::default(); 8];
        let (mut i, mut free) = (0, 0);
        while i < arrivals.len() {
            let full = arrivals.get(i + batch - 1).copied().unwrap_or(i32::MAX);
            let start = free.max(full.min(arrivals[i] + delay));
            let n = arrivals[i..]
                .iter()
                .take(batch)
                .take_while(|&&a| a <= start)
                .count();
            free = start + 8 + 2 * n as i32;
            for j in i..i + n {
                requests[j] = Request {
                    arrival: arrivals[j],
                    start,
                    finish: free,
                };
            }
            i += n;
        }
        requests
    }
}

pub const DEMAND: [[i32; 3]; 3] = [[70, 20, 10], [20, 50, 30], [5, 15, 80]];
pub const BOXES: [i32; 3] = [4, 8, 12];
pub fn profit(stock: i32, demand: i32) -> i32 {
    5 * stock.min(demand) - 3 * stock
}
/// Profit in cents, summed over three demand scenarios with integer percents.
pub fn expected_cents(demand: usize, stock: usize) -> i32 {
    BOXES
        .into_iter()
        .zip(DEMAND[demand])
        .map(|(d, p)| p * profit(BOXES[stock], d))
        .sum()
}
pub fn best_order(demand: usize) -> usize {
    (0..BOXES.len())
        .max_by_key(|&i| expected_cents(demand, i))
        .unwrap()
}
