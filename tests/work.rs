//! Exercise every job on one company clock. Use stable staff IDs throughout.
use frontier_lab::{
    catalog::{BRIEFS, TECH},
    sim::{Game, Plan},
    work::Staff,
};

fn lab() -> Game {
    let mut g = Game {
        office: 2,
        cash: 180_000,
        science: 100,
        next_event: 1000,
        ..Game::default()
    };
    // Leave both entry-level Systems candidates in the applicant pool.
    g.rebrand("Acorn", 0, 6).unwrap();
    g.hire(4).unwrap();
    g.hire(4).unwrap();
    g.hire(1).unwrap();
    g.recruit(2, 2).unwrap();
    g.recruit(2, 2).unwrap();
    g.hire(3).unwrap();
    g
}
fn bit(g: &Game, slot: usize) -> Staff {
    1 << g.team[slot].name
}
fn launch(g: &mut Game, kind: usize, crew: Staff) {
    g.selection = Some(crew);
    g.start(Plan {
        kind,
        curated: true,
        ..Default::default()
    })
    .unwrap();
    assert_eq!(g.run.as_ref().unwrap().staff, crew);
    assert!(g.selection.is_none() && g.valid_rosters());
}
fn reload(g: &mut Game) {
    assert!(g.valid_rosters() && g.valid_papers());
    *g = serde_json::from_slice(&serde_json::to_vec(g).unwrap()).unwrap();
    assert!(g.valid_rosters() && g.valid_papers());
}

#[test]
fn two_reviews_and_two_releases_can_share_one_calendar_day() {
    let mut g = lab();
    // Two equally skilled apprentices, each doing exactly half the fitting.
    assert_eq!(g.team[1].salary(), g.team[2].salary());
    let (a, b) = (bit(&g, 1), bit(&g, 2));
    launch(&mut g, 0, a);
    launch(&mut g, 1, b);
    assert!(g.start(Plan::default()).is_err());
    let mut shared = false;
    while !g.paused() {
        let (cash, net, day) = (g.cash, g.net(), g.day);
        if g.fitting() {
            shared = true;
            assert!(g.jobs().all(|r| g.fit_share(r) == 0.5));
        }
        g.tick();
        assert_eq!((g.cash, g.day), (cash + net, day + 1));
        assert!(g.day < 40);
    }
    assert!(shared);
    assert!(g.jobs().all(|r| r.decision));
    reload(&mut g);
    let now = g.day;
    let first = g.run.as_ref().unwrap().plan.kind;
    g.review(true).unwrap();
    assert!(g.paused() && g.focus_run(first).is_err());
    g.tick();
    assert_eq!(g.day, now);
    reload(&mut g);
    g.review(true).unwrap();
    g.focus_run(1).unwrap();
    while !g.paused() {
        g.tick()
    }
    assert!(g.jobs().all(|r| r.phase() == 6));
    reload(&mut g);
    let day = g.day;
    let mut study = g.clone();
    study.tech[7] = true;
    study.publish().unwrap();
    assert_eq!(study.audit_projection().unwrap().0.checks, 87);
    let cash = study.cash;
    study.audit().unwrap();
    assert_eq!((study.day, cash - study.cash), (day, 87));

    g.release(false).unwrap();
    assert!(g.paused());
    g.release(false).unwrap();
    assert!(g.run.is_none() && g.parallel.is_empty());
    assert_eq!((g.shipped[0], g.shipped[1], g.day), (1, 1, day));
}

#[test]
fn publishing_a_study_reprices_a_same_day_review_before_the_next_tick() {
    let mut g = Game {
        next_event: 999,
        ..Default::default()
    };
    g.hire(1).unwrap();
    let founder = bit(&g, 0);
    launch(&mut g, 1, founder);
    g.start(Plan {
        curated: true,
        deep: true,
        ..Default::default()
    })
    .unwrap();
    g.focus_run(1).unwrap();
    while !g.paused() {
        g.tick();
    }
    g.review(true).unwrap();
    while !g.paused() {
        g.tick();
    }
    assert!(g.parallel[0].decision);
    assert_eq!(g.parallel[0].review_cost(), 90);
    let day = g.day;
    g.publish().unwrap();
    reload(&mut g);
    assert_eq!(g.review_projection(true).unwrap().checks, 87);
    let cash = g.cash;
    g.review(true).unwrap();
    assert_eq!((g.day, cash - g.cash), (day, 87));
    // Opening the same weights later is a separate community benefit.
    g.open_archive(1).unwrap();
    assert_eq!(g.discount(0), 3);
}

#[test]
fn high_portrait_ids_do_not_alias_and_no_worker_can_be_double_booked() {
    let mut g = lab();
    let lead = bit(&g, 5);
    assert!(lead > u16::MAX as u32);
    let (paper, course, run) = (bit(&g, 4), bit(&g, 6), bit(&g, 3));
    g.begin_paper(0, paper).unwrap();
    g.teach(6).unwrap();
    launch(&mut g, 0, lead);
    launch(&mut g, 1, run);
    assert_eq!(g.idle_staff() & (paper | course | run | lead), 0);
    assert!(g.begin_paper(1, lead).is_err());
    assert!(g.begin_paper(1, course).is_err());
    assert!(g.reassign(1, run | paper).is_err());
    assert!(g.reassign(1, run | lead).is_err());
    assert!(g.teach(5).is_err());
    assert!(g.dismiss(5).is_err());
    assert!(g.assign(5).is_err());
    g.dismiss(1).unwrap();
    reload(&mut g);
    assert_eq!(g.model_job(lead.trailing_zeros() as usize), Some(0));
    assert_eq!(g.paper_assignment(paper.trailing_zeros() as usize), Some(0));
    let due = g.paper_study(0).unwrap().left;
    let start = g.day;
    while g.day < start + due.max(5) {
        if let Some(r) = &g.run
            && r.decision
        {
            g.review(true).unwrap();
        } else if let Some(r) = &g.run
            && r.phase() == 6
        {
            g.release(false).unwrap();
        } else {
            assert!(!g.paused());
            g.tick()
        }
    }
    assert_eq!(g.idle_staff() & (paper | course), paper | course);
    assert!(g.papers.ready[0] > 0 && !g.tech[0]);
    g.publish_paper(0).unwrap();
    assert!(g.tech[0]);
}

#[test]
fn switching_focus_cannot_redirect_a_data_incident() {
    let mut left = lab();
    let (a, b) = (bit(&left, 1), bit(&left, 3));
    launch(&mut left, 0, a);
    launch(&mut left, 1, b);
    let mut right = left.clone();
    right.focus_run(0).unwrap();
    let kind = left.incident_target(1).unwrap().plan.kind;
    let quality = |g: &Game, k| g.jobs().find(|r| r.plan.kind == k).unwrap().score();
    let before = [quality(&left, 0), quality(&left, 1)];
    for g in [&mut left, &mut right] {
        g.event = Some(1);
        g.resolve(false).unwrap();
        for (k, score) in before.iter().enumerate() {
            assert_eq!(quality(g, k), score - if k == kind { 4 } else { 0 });
        }
    }
}

#[test]
fn rotating_staff_preserves_work_without_minting_score_or_practice() {
    let mut g = lab();
    let (a, b) = (bit(&g, 0), bit(&g, 3));
    launch(&mut g, 0, a | b);
    let base = g.team[3].experience(1).0;
    let quality = g.run.as_ref().unwrap().score();
    g.tick();
    let mut expected = g.clone();
    g.reassign(0, a).unwrap();
    assert!(g.run.as_ref().unwrap().score() < quality);
    let xp = g.team[3].experience(1).0;
    for _ in 0..20 {
        g.reassign(0, a | b).unwrap();
        g.reassign(0, a).unwrap();
    }
    assert!(xp > base);
    assert_eq!(xp, g.team[3].experience(1).0);
    g.reassign(0, a | b).unwrap();
    assert_eq!(g.run.as_ref().unwrap().score(), quality);
    for _ in 0..3 {
        expected.tick();
        g.tick();
        g.reassign(0, a).unwrap();
        g.reassign(0, a | b).unwrap();
        reload(&mut g);
    }
    expected.reassign(0, a).unwrap();
    g.reassign(0, a).unwrap();
    assert_eq!(expected.team[3].experience(1), g.team[3].experience(1));
}

#[test]
fn four_teams_are_the_limit_even_if_another_person_is_free() {
    let mut g = lab();
    g.best = [99; BRIEFS.len()];
    g.tech = [true; TECH.len()];
    g.rigs = vec![6, 6];
    g.migrate_machines();
    for (kind, slots) in [(0, vec![0]), (1, vec![3]), (2, vec![2, 4]), (8, vec![1, 6])] {
        let crew = slots.into_iter().fold(0, |mask, i| mask | bit(&g, i));
        launch(&mut g, kind, crew);
    }
    assert_ne!(g.idle_staff(), 0);
    assert_eq!(g.jobs().count(), 4);
    assert_eq!(g.lock(3).as_deref(), Some("All project teams busy"));
    reload(&mut g);
}
