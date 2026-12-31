//! Train a curated opening brief to release, paying for review and declining incidents.
use frontier_lab::sim::{Game, Plan};

pub fn train(g: &mut Game, kind: usize) {
    g.start(Plan {
        kind,
        curated: true,
        ..Default::default()
    })
    .unwrap();
    for _ in 0..200 {
        let r = g.run.as_ref().unwrap();
        if r.decision {
            g.review(true).unwrap();
        } else if r.post_review {
            g.post_train(false).unwrap();
        } else if r.phase() == 6 {
            return;
        } else if g.event.is_some() {
            g.resolve(false).unwrap();
        } else {
            g.tick()
        }
    }
    panic!("Curated project {kind} stalled before release")
}
