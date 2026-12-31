//! Personnel actions use the ordinary game clock and economy.
mod curated;
use frontier_lab::{
    careers::{SKILLS, Visit},
    catalog::{BRIEFS, NAMES},
    reputation::Reason,
    sim::{Game, Plan},
};
use std::collections::BTreeSet;

fn lab() -> Game {
    Game {
        office: 2,
        cash: 100_000,
        science: 50,
        next_event: 10_000,
        ..Game::default()
    }
}
fn days(g: &mut Game, d: i32) {
    let start = g.day;
    for _ in 0..d {
        g.tick()
    }
    assert_eq!(g.day, start + d);
}
fn finish(g: &mut Game, kind: usize) {
    curated::train(g, kind);
    g.release(false).unwrap();
}

#[test]
fn each_applicant_is_a_distinct_person_and_the_offer_is_binding() {
    for founder in 0..8 {
        let mut g = lab();
        g.rebrand("Lagoon", 0, founder).unwrap();
        let mut seen = BTreeSet::from([founder]);
        for role in 1..=4 {
            for slot in 0..3 {
                let a = g.applicant(role, slot).unwrap();
                assert!(seen.insert(a.person.name));
                assert_eq!(a.person.role, role);
                assert!(a.person.valid_career());
                let mut hire = g.clone();
                hire.recruit(role, slot).unwrap();
                assert_eq!(hire.team[1].name, a.person.name);
                assert_eq!(hire.payroll(), a.person.salary());
                assert_eq!(g.cash - hire.cash, a.fee);
                for s in 1..SKILLS.len() {
                    assert_eq!(hire.team[1].rank(s), a.person.rank(s));
                }
            }
        }
    }
}

#[test]
fn off_site_training_contributes_nothing_until_return_and_can_fill_a_skill_gap() {
    let mut g = lab();
    g.best.fill(99);
    g.cleared.fill(true);
    g.tech.fill(true);
    g.rigs = vec![3];
    for role in [1, 3, 4] {
        g.hire(role).unwrap();
    }
    let code = Plan {
        kind: 5,
        curated: true,
        ..Default::default()
    };
    assert!(g.lock(5).unwrap().contains("ML"));
    let before = g.quality(code);
    let mut baseline = g.clone();
    baseline.start(Plan::default()).unwrap();
    let mut run = baseline.run.unwrap();
    run.stage = 1;
    let estimate = g.pace(&run);
    g.train_skill(1, 2).unwrap();
    assert_eq!(g.skill(1), 0);
    assert_eq!(g.skill(2), 0);
    assert!(g.teach(1).is_err());
    assert!(g.begin_paper(1, 1 << g.team[1].name).is_err());
    assert_eq!(g.team[1].studying(), Some(2));
    let wages = g.payroll();
    let cash = g.cash;
    let expenses = g.expenses();
    days(&mut g, 5);
    assert_eq!(g.cash, cash - 5 * expenses);
    assert_eq!(g.payroll(), wages);
    assert_eq!(g.skill(2), 1);
    assert!(g.lock(5).is_none());
    assert!(g.quality(code) > before);
    assert!(g.pace(&run) > estimate);
    g.start(code).unwrap();
    assert!(g.teach(1).is_err());
    assert!(g.visit(Visit::Conference).is_err());
}

#[test]
fn learning_on_the_job_discounts_classes_and_triggers_explicit_pay_reviews() {
    let mut g = lab();
    g.hire(1).unwrap();
    let p = &g.team[1];
    let name = p.name;
    let (xp, price) = (p.experience(1).0, p.course_price(1).unwrap());
    finish(&mut g, 0);
    assert!(g.team[1].experience(1).0 > xp);
    assert!(g.team[1].course_price(1).unwrap() < price);
    for _ in 0..12 {
        if g.team[1].level >= 2 {
            break;
        }
        finish(&mut g, 1);
    }
    assert_eq!(g.team[1].level, 2);
    assert!(g.pay_due().is_none());
    g.teach(1).unwrap();
    days(&mut g, 5);
    let (before, today) = (g.payroll(), g.day);
    assert_eq!(g.pay_due(), Some(1));
    assert!(g.staff_busy(name));
    g.tick();
    assert_eq!(g.day, today);
    assert!(g.start(Plan::default()).is_err());
    assert!(g.begin_paper(3, 1 << name).is_err());
    let mut decline = g.clone();
    let increase = g.team[1].requested_raise().unwrap();
    g.settle_pay(1, true).unwrap();
    assert_eq!(g.payroll(), before + increase);
    assert_eq!(g.team[1].until_review(), Some(3));
    assert!(!g.paused());
    let rep = decline.rep;
    decline.settle_pay(1, false).unwrap();
    assert_eq!(decline.team.len(), 1);
    assert_eq!(decline.rep, rep);
    assert_eq!(decline.payroll(), 0);
    assert!(decline.valid_alumni());
    assert!(!decline.can_change_founder());
    assert!(decline.rebrand("New Lab", 1, name).is_err());
    decline.rebrand("New Lab", 1, decline.team[0].name).unwrap();
    assert_eq!(decline.alumni.len(), 1);
    days(&mut decline, 29);
    assert!((0..3).all(|i| {
        decline
            .applicant(1, i)
            .is_none_or(|a| a.person.name != name)
    }));
    days(&mut decline, 1);
    let returning = decline.applicant(1, 0).unwrap();
    assert!(returning.returning);
    assert_eq!(returning.person.name, name);
    assert_eq!(returning.person.salary(), before + increase);
    decline.hire(1).unwrap();
    assert!(decline.alumni.is_empty());
    assert_eq!(decline.team[1].level, 3);
    assert_eq!(decline.team[1].until_review(), Some(3));
}

#[test]
fn a_conference_and_interview_reward_the_lab_on_return_only() {
    let mut g = lab();
    assert!(g.visit(Visit::Conference).is_err());
    for (kind, brief) in BRIEFS.iter().take(3).enumerate() {
        g.best[kind] = brief.target;
    }
    g.rebrand("Lagoon", 1, 6).unwrap();
    let (cash, rep, rp) = (g.cash, g.rep, g.science);
    g.visit(Visit::Conference).unwrap();
    assert_eq!(g.cash, cash - Visit::Conference.cost());
    assert_eq!(g.idle_staff(), 0);
    assert!(g.start(Plan::default()).is_err());
    assert!(g.begin_paper(1, 1 << 6).is_err());
    assert!(!g.can_change_founder());
    assert!(g.teach(0).is_err());
    assert_eq!(g.skill(0), 0);
    g.recruit(1, 2).unwrap();
    g.start(Plan::default()).unwrap();
    assert_eq!(g.run.as_ref().unwrap().staff, 1 << g.team[1].name);
    assert_ne!(g.run.as_ref().unwrap().staff, 1 << 6);
    days(&mut g, 3);
    assert_eq!((g.rep, g.science), (rep, rp));
    assert!(g.visit_lock(Visit::Press).is_some());
    let json = serde_json::to_vec(&g).unwrap();
    let mut g: Game = serde_json::from_slice(&json).unwrap();
    assert!(g.valid_rosters());
    days(&mut g, 1);
    assert_eq!(g.skill(0), 1);
    assert_eq!((g.rep, g.science), (rep + 9, rp + 1));
    assert_eq!(g.standing.changes[0].reason, Reason::Conference);
    assert!(g.visit(Visit::Press).is_err());
    g.run = None;
    days(&mut g, 26);
    g.visit(Visit::Press).unwrap();
    days(&mut g, 2);
    assert_eq!(g.standing.changes[0].reason, Reason::Interview);
    assert_eq!(g.rep, rep + 14);
    assert_eq!(g.science, rp + 1);
    assert!(g.valid_reputation());
}

#[test]
fn paid_classes_beyond_max_specialty_and_profile_edges_stay_valid() {
    let mut g = lab();
    g.team[0].level = 4;
    assert!(g.teach(0).is_err());
    assert!(g.train_skill(0, 17).is_err());
    g.train_skill(0, 3).unwrap();
    assert!(g.team[0].valid_career());
    days(&mut g, 5);
    assert_eq!(g.team[0].rank(3), 1);
    assert_eq!(g.team[0].level, 4);
    assert!(g.team[0].requested_raise().is_none());
    assert_eq!(NAMES.len(), 24);
}

#[test]
fn course_counteroffer_costs_cash_and_time_and_halves_the_raise() {
    for role in 1..=4 {
        for track in 0..=2 {
            let mut g = lab();
            g.recruit(role, track).unwrap();
            for _ in 0..2 {
                g.teach(1).unwrap();
                days(&mut g, 5);
            }
            let (cash, day, salary) = (g.cash, g.day, g.payroll());
            let person = &g.team[1];
            let offer = person.course_offer().unwrap();
            let rank = person.rank(offer.skill);
            assert_eq!(offer.raise * 2, person.requested_raise().unwrap());
            assert_eq!(offer.skill == role, person.level < 4);
            let mut broke = g.clone();
            broke.cash = offer.fee - 1;
            let before = serde_json::to_vec(&broke).unwrap();
            assert!(broke.sponsor_course(1).is_err());
            assert_eq!(serde_json::to_vec(&broke).unwrap(), before);

            g.sponsor_course(1).unwrap();
            assert_eq!(g.cash, cash - offer.fee);
            assert_eq!(g.payroll(), salary + offer.raise);
            assert!(g.pay_due().is_none() && !g.paused());
            assert!(g.sponsor_course(1).is_err());
            assert_eq!(g.idle_staff(), 1);
            assert_eq!(g.team[1].studying(), Some(offer.skill));
            days(&mut g, 5);
            assert_eq!(g.day, day + 5);
            assert_eq!(g.team[1].rank(offer.skill), rank + 1);
            assert_eq!(g.team[1].until_review(), Some(2));
            assert!(g.team[1].valid_career());
        }
    }
}
