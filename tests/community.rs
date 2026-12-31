mod curated;
mod endpoints;
use frontier_lab::{catalog::*, sim::Game};

#[test]
fn a_community_grant_has_its_own_receipt_and_permanent_perks() {
    let mut g = Game::default();
    curated::train(&mut g, 0);
    let grant = g.open_grant(g.run.as_ref().unwrap());
    let initial = g.cash;
    let rp = g.reward(0);
    g.share().unwrap();
    assert_eq!(g.cash, initial + grant);
    assert_eq!(g.science, rp + 3);
    assert_eq!(g.rep, 32);
    assert!(g.library.valid(&g));
    assert_eq!(g.library.latest(0).unwrap().number, 1);
    assert_eq!(g.library.fitting_bonus(1), 5);
    assert_eq!(g.library.fitting_bonus(2), 0);
    assert!(g.library.open_receipts[0] && !g.publications[0]);
    assert!(g.open_archive(0).is_err());
    let api = endpoints::standard(0, 80);
    let mut private = g.clone();
    private.library = Default::default();
    assert_eq!(api.value(&g), api.value(&private) * 85 / 100);
    for _ in 0..92 {
        if g.event.is_some() {
            g.resolve(false).unwrap();
        }
        g.tick()
    }
    assert!(g.library.downloads() > 500);
    assert_eq!(g.science, rp + 4);
    assert!(g.library.valid(&g));
}
#[test]
fn study_rights_differ_from_redistribution_and_updates_keep_counters() {
    let mut g = Game::default();
    curated::train(&mut g, 0);
    g.release(false).unwrap();
    curated::train(&mut g, 1);
    g.publish().unwrap();
    assert!(g.published[1] && g.library.public(1).is_none());
    assert!(g.library.valid(&g));
    let cash = g.cash;
    let receipts = g.records.clone();
    let royalty = g.archive_royalty(1);
    assert!(royalty > 0);
    g.open_archive(1).unwrap();
    assert_eq!(g.records, receipts);
    assert_eq!(cash - g.cash, BRIEFS[1].budget / 2 + royalty);
    assert_eq!(g.archive_royalty(1), 0);
    assert_eq!(g.library.latest(1).unwrap().number, 1);
    curated::train(&mut g, 1);
    assert!(g.share().is_err());
    g.release(false).unwrap();
    assert_eq!(g.library.latest(1).unwrap().number, 2);
    let (usage, research) = (g.library.downloads(), g.science);
    g.open_archive(1).unwrap();
    assert_eq!(g.library.downloads(), usage);
    assert_eq!(g.library.public(1).unwrap().model.number, 2);
    assert_eq!(g.science, research);
    assert!(g.library.valid(&g));
}

#[test]
fn failed_reviews_cannot_open_new_checkpoints_or_erase_the_prior_one() {
    let mut g = Game::default();
    curated::train(&mut g, 0);
    g.release(false).unwrap();
    curated::train(&mut g, 0);
    g.run.as_mut().unwrap().quality = 60;
    assert!(g.share().is_err());
    g.release(false).unwrap();
    assert_eq!(g.library.latest(0).unwrap().number, 1);
    g.open_archive(0).unwrap();
    let mut f = Game::default();
    curated::train(&mut f, 0);
    let r = f.run.as_mut().unwrap();
    r.plan.kind = 13;
    r.stage = BRIEFS[13].phases.len() - 1;
    r.quality = 99;
    r.assurance = 88;
    r.audit = true;
    let before = f.cash;
    assert!(f.share().is_err());
    assert_eq!(f.cash, before);
    f.release(false).unwrap();
    assert!(f.library.latest(13).is_none());
    assert!(f.open_archive(13).is_err());
}
