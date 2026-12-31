mod curated;
use frontier_lab::{
    catalog::BRIEFS,
    reputation::{BASE_REPUTATION, HISTORY_LIMIT, Reason},
    sim::Game,
};

fn ready(g: &mut Game, kind: usize) {
    g.next_event = 10_000;
    curated::train(g, kind);
    assert!(g.run.as_ref().unwrap().passed());
}

#[test]
fn changes_record_the_action_and_only_the_points_received() {
    let mut g = Game {
        rep: 97,
        ..Game::default()
    };
    ready(&mut g, 0);
    let mut failed = g.clone();
    failed.run.as_mut().unwrap().quality = 60;
    failed.release(false).unwrap();
    assert_eq!(failed.standing.changes[0].reason, Reason::BelowTarget(0));
    assert_eq!(failed.standing.changes[0].delta(), -5);
    assert!(failed.valid_reputation());

    g.release(false).unwrap();
    let gain = g.standing.changes[0];
    assert_eq!(gain.reason, Reason::Licensed(0));
    assert_eq!((gain.before, gain.after, gain.delta()), (97, 100, 3));
    g.open_archive(0).unwrap();
    assert_eq!(g.standing.changes.len(), 1);
    g.hire(1).unwrap();
    g.dismiss(1).unwrap();
    assert_eq!(g.standing.changes[0].reason, Reason::Dismissed(1));
    assert_eq!(g.rep, 97);
    assert!(g.valid_reputation());
}

#[test]
fn income_comparison_preserves_service_conditions_and_groups_only_consecutive_losses() {
    let mut g = Game::default();
    ready(&mut g, 0);
    g.release(true).unwrap();
    assert_eq!(g.standing.changes[0].reason, Reason::Hosted(0));
    g.cycle_price(0).unwrap();
    g.cycle_price(0).unwrap();
    assert!(g.served() < g.load());
    let mut reference = g.clone();
    reference.rep = BASE_REPUTATION;
    assert_eq!(g.reference_income(), reference.income());
    assert!(g.income() < reference.income());
    assert_eq!(reference.customer_spending(100.), 100.);
    assert_eq!(g.rep, 26);
    let start = g.day;
    for _ in 0..4 {
        g.tick();
    }
    let outage = g.standing.changes[0];
    assert_eq!(outage.reason, Reason::Unserved);
    assert_eq!((outage.first_day(), outage.day), (start, start + 3));
    assert_eq!(outage.delta(), -4);
    g.lease(1).unwrap();
    g.tick();
    g.lease(0).unwrap();
    g.tick();
    assert_eq!(g.standing.changes.len(), 3);
    assert_eq!(g.standing.changes[0].delta(), -1);
    assert!(g.valid_reputation());
}

#[test]
fn events_and_contracts_share_the_history_and_respect_the_floor() {
    let mut g = Game {
        rep: 1,
        cash: 1_000_000,
        ..Game::default()
    };
    for (event, pay, reason, change) in [
        (10, false, Reason::UptimePledge, -1),
        (4, true, Reason::Workshop, 8),
        (9, true, Reason::Benchmark, 5),
        (2, false, Reason::Drift, -6),
    ] {
        g.event = Some(event);
        g.resolve(pay).unwrap();
        let row = g.standing.changes[0];
        assert_eq!((row.reason, row.delta()), (reason, change));
    }
    g.won = true;
    g.deadline = g.day + 1;
    let (kind, _, days) = g.challenge();
    g.reliable_days = days;
    g.tick();
    assert_eq!(g.standing.changes[0].reason, Reason::ContractMet(kind));
    let next = g.challenge().0;
    g.deadline = g.day + 1;
    g.tick();
    assert_eq!(g.standing.changes[0].reason, Reason::ContractMissed(next));
    assert!(g.valid_reputation());
}

#[test]
fn publishing_then_opening_returns_the_study_premium_and_charges_packaging() {
    let mut g = Game::default();
    ready(&mut g, 0);
    g.release(false).unwrap();
    ready(&mut g, 1);
    let mut direct = g.clone();
    let royalty = g.study_royalty(g.run.as_ref().unwrap());
    direct.share().unwrap();
    assert_eq!(direct.standing.changes[0].reason, Reason::Shared(1));
    g.publish().unwrap();
    assert_eq!(g.standing.changes[0].reason, Reason::Study(1));
    assert_eq!(g.cash - direct.cash, royalty);
    assert_eq!(g.archive_royalty(1), royalty);
    assert!(g.library.valid(&g));
    let mut later: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
    assert_eq!(later.packaging_fee(1), royalty + BRIEFS[1].budget / 2);
    later.cash = later.packaging_fee(1) - 1;
    assert!(later.open_archive(1).is_err());
    assert_eq!(later.archive_royalty(1), royalty);
    assert_eq!(later.standing.changes, g.standing.changes);
    later.cash = g.cash;
    later.open_archive(1).unwrap();
    assert_eq!(direct.cash - later.cash, BRIEFS[1].budget / 2);
    assert_eq!(direct.science, later.science);
    assert_eq!(later.standing.changes[0].reason, Reason::Archive(1));
    assert_eq!(later.archive_royalty(1), 0);
    assert!(later.valid_reputation() && later.library.valid(&later));

    // A replacement checkpoint has its own terms. Failed runs keep the old one.
    ready(&mut g, 1);
    g.run.as_mut().unwrap().quality = 60;
    g.release(false).unwrap();
    assert_eq!(g.archive_royalty(1), royalty);
    ready(&mut g, 1);
    g.release(false).unwrap();
    assert_eq!(g.archive_royalty(1), 0);
    assert_eq!(g.packaging_fee(1), BRIEFS[1].budget / 2);
}

#[test]
fn old_saves_keep_their_score_and_terms_and_invalid_history_is_rejected() {
    let mut g = Game::default();
    ready(&mut g, 0);
    g.release(false).unwrap();
    ready(&mut g, 1);
    g.publish().unwrap();
    let mut legacy = serde_json::to_value(&g).unwrap();
    legacy.as_object_mut().unwrap().remove("standing");
    legacy["library"]
        .as_object_mut()
        .unwrap()
        .remove("royalties");
    let old: Game = serde_json::from_value(legacy).unwrap();
    assert_eq!(old.rep, g.rep);
    assert_eq!(old.archive_royalty(1), 0);
    assert!(old.standing.changes.is_empty());
    assert!(old.valid_reputation() && old.library.valid(&old));
    for _ in 0..HISTORY_LIMIT {
        g.event = Some(4);
        g.resolve(true).unwrap();
    }
    assert_eq!(g.standing.changes.len(), HISTORY_LIMIT);
    assert!(g.valid_reputation());
    let mut bad = g.clone();
    bad.standing.changes[0].reason = Reason::Licensed(BRIEFS.len());
    assert!(!bad.valid_reputation());
    let mut bad = g.clone();
    bad.standing.changes[1].day += 1;
    assert!(!bad.valid_reputation());
    g.standing.changes[0].after -= 1;
    assert!(!g.valid_reputation());
}

#[test]
fn channel_previews_match_the_awards_at_or_near_the_caps() {
    let mut base = Game::default();
    ready(&mut base, 1);
    for rep in [0, 88, 92, 97, 100] {
        for papers in [0, 7, 8, 10] {
            let mut g = base.clone();
            g.rep = rep;
            g.published[2..2 + papers].fill(true);
            let mut publication = g.clone();
            publication.publish().unwrap();
            assert_eq!(publication.rep - rep, g.reputation_change(Reason::Study(1)));
            assert_eq!(publication.discount(1), g.study_discount(true));
            assert_eq!(g.discount(1), g.study_discount(false));
            assert!(g.study_discount(true) <= 24);

            let mut public = g.clone();
            public.share().unwrap();
            assert_eq!(public.rep - rep, g.reputation_change(Reason::Shared(1)));
            assert_eq!(
                public.library.fitting_bonus(1),
                g.library.bonus_after_open(1)
            );
            assert_eq!(
                public.library.fitting_bonus(1),
                public.library.bonus_after_open(1)
            );

            let mut licensed = g.clone();
            licensed.release(false).unwrap();
            assert_eq!(licensed.rep - rep, g.reputation_change(Reason::Licensed(1)));
            let before = licensed.rep;
            let archive = licensed.reputation_change(Reason::Archive(1));
            licensed.open_archive(1).unwrap();
            assert_eq!(licensed.rep - before, archive);
        }
    }
}

#[test]
fn capped_changes_in_the_journal_use_the_actual_points_paid() {
    let mut g = Game {
        won: true,
        deadline: 2,
        rep: 98,
        next_event: 999,
        ..Game::default()
    };
    g.reliable_days = g.challenge().2;
    g.tick();
    assert_eq!(g.rep, 100);
    assert!(g.log[0].contains("+2 reputation"));
    let mut g = Game {
        rep: 1,
        won: true,
        deadline: 2,
        next_event: 999,
        ..Game::default()
    };
    g.tick();
    assert_eq!(g.rep, 0);
    assert!(g.log[0].contains("Reputation -1."));
    g.hire(1).unwrap();
    assert!(g.dismiss(1).unwrap().contains("Reputation +0."));
}
