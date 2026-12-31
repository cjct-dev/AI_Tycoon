//! A fresh hosted API on the standard design and price tier.
use frontier_lab::sim::Api;

pub fn standard(kind: usize, score: i32) -> Api {
    Api {
        kind,
        score,
        student: false,
        compact: false,
        price: 1,
        arch: 0,
        age: 0,
    }
}
