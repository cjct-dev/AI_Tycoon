//! A reproducible player's strategy based only on the visible forecast.
use frontier_lab::{
    development::{Task, program},
    sim::Game,
    work::Staff,
};

pub fn choose(g: &Game, kind: usize, staff: Staff, design: usize) -> usize {
    let p = program(kind).unwrap();
    let state = g.progress(kind).unwrap();
    if state.study(p).task == Task::Architecture {
        return design;
    }
    (0..3)
        .filter_map(|m| {
            let q = g.pilot_quote(kind, staff, m)?;
            let [x, y] = [0, 1].map(|i| (state.target[i] - state.achieved[i] - q.gains[i]).max(0));
            // Given two passing final options, prefer one that also
            // clears the target if both observations come in a point low.
            let fragile = state.step + 1 == p.studies.len()
                && (0..2).any(|i| state.achieved[i] + q.gains[i] <= state.target[i]);
            (q.gains != [0, 0]).then_some((x.max(y), x + y, fragile, q.days, q.cost, m))
        })
        .min()
        .unwrap()
        .5
}
