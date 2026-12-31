//! Small, isolated checks of each policy. The end-to-end campaign and 36
//! successive commissions in simulation.rs use ordinary player actions.
mod endpoints;
use frontier_lab::{
    catalog::BRIEFS,
    contracts::Requirement,
    sim::{Api, Game, Plan},
};
use std::collections::HashSet;

fn lab(cycle: i32) -> Game {
    let mut g = Game {
        won: true,
        deadline: 61,
        next_event: 999,
        cycle,
        wins: cycle,
        cash: 1_200_000,
        office: 2,
        rigs: vec![6; 2],
        ..Game::default()
    };
    g.tech[6] = true;
    g.tech[8] = true;
    g
}

fn endpoint(kind: usize) -> Api {
    endpoints::standard(kind, 99)
}

#[test]
fn every_client_checks_their_policy_and_a_full_day_of_service() {
    use Requirement::*;
    // After 12 blocks all orderings and candidate variants repeat.
    for block in 0..12 {
        let mut clients = HashSet::new();
        for cycle in block * 12..block * 12 + 12 {
            let mut g = lab(cycle);
            let (kind, score, days) = g.challenge();
            assert!(clients.insert(g.contract_name()));
            assert!(g.contract_name().len() <= 18);
            assert!(g.contract_condition().len() <= 40);
            assert!((BRIEFS[kind].target..=98).contains(&score));
            assert!((12..=41).contains(&days));
            assert!(!g.contract_ready());
            g.apis.push(endpoint(kind));
            let rule = g.contract_requirement();
            match rule {
                Standard => (),
                Budget => {
                    assert!(!g.contract_ready());
                    g.cycle_price(0).unwrap();
                    assert!(!g.contract_ready());
                    g.cycle_price(0).unwrap();
                }
                Student => {
                    assert!(BRIEFS[kind].phases.contains(&2));
                    assert!(!g.contract_ready());
                    g.apis[0].student = true;
                }
                CompactStudent => {
                    assert!(score <= 95 && BRIEFS[kind].phases.contains(&2));
                    g.toggle_compact(0).unwrap();
                    assert!(!g.contract_ready());
                    g.apis[0].student = true;
                    assert!(g.contract_ready());
                    g.toggle_compact(0).unwrap();
                    assert!(!g.contract_ready());
                    g.toggle_compact(0).unwrap();
                }
                Design(i) => {
                    let p = Plan {
                        kind,
                        arch: i,
                        ..Plan::default()
                    };
                    assert!(i < p.architectures().len());
                    assert!(g.contract_condition().contains(p.design().name));
                    assert!(!g.contract_ready());
                    g.apis[0].arch = i;
                }
                Partner(id) => {
                    assert_ne!(id, kind);
                    assert!(!g.contract_ready());
                    assert!(g.contract_status().contains(BRIEFS[id].title));
                    g.apis.push(endpoint(id));
                    g.apis[1].score = BRIEFS[id].target - 1;
                    assert!(!g.contract_ready());
                    g.apis[1].score += 1;
                    g.apis[1].age = 60;
                    assert!(!g.contract_ready());
                    g.apis[1].age = 0;
                }
                LoadLimit(limit) => {
                    assert!(!g.contract_ready());
                    g.apis[0].student = true;
                    g.toggle_compact(0).unwrap();
                    assert!(g.load() <= limit);
                }
                Performance(cap) => {
                    assert!(cycle >= 12);
                    assert!(g.contract_status().starts_with("Now "));
                    g.tech.fill(true);
                    if cap.is_some() {
                        assert_eq!(score, 95);
                        g.apis[0].student = true;
                        g.toggle_compact(0).unwrap();
                    }
                    assert!(!g.contract_ready());
                    // Each challenge has at least one solution with the original
                    // standard design. Check against the real switch rules.
                    let masks = (0..=u8::MAX)
                        .filter(|&mask| {
                            g.inference[kind] = mask;
                            g.valid_inference() && g.contract_ready()
                        })
                        .collect::<Vec<_>>();
                    assert!(masks.len() > 1, "{kind} {cap:?}");
                    g.inference[kind] = masks[0];
                }
                SpareCapacity => {
                    g.rigs = vec![if g.load() > 32 { 4 } else { 3 }];
                    assert_eq!(g.served(), g.load());
                    assert!(!g.contract_ready());
                    g.rigs.push(4);
                }
            }
            assert!(g.contract_ready(), "{rule:?} {}", g.contract_status());
            g.apis[0].score = score - 1;
            assert!(!g.contract_ready());
            g.apis[0].score = score;
            g.apis[0].age = 59;
            assert_eq!(g.contract_status(), "Qualifying today");
            g.tick();
            assert_eq!(g.reliable_days, 1);
            assert!(g.contract_status().contains("Refresh"));
            g.tick();
            assert_eq!(g.reliable_days, 1);
        }
    }
}

#[test]
fn performance_terms_follow_wins_and_the_current_deployment() {
    let mut g = lab(18);
    let kind = g.challenge().0;
    assert_eq!(kind, 9);
    g.wins = 11;
    assert_eq!(g.contract_requirement(), Requirement::LoadLimit(11));
    g.wins += 1;
    assert_eq!(g.contract_requirement(), Requirement::Performance(Some(11)));
    g.tech.fill(true);
    g.apis.push(endpoint(kind));
    g.apis[0].student = true;
    g.toggle_compact(0).unwrap();
    g.streaks[kind] = frontier_lab::benchmarks::STREAK;
    // The historical badge alone does not count.
    assert!(!g.contract_ready());
    g.toggle_optimization(0, 1).unwrap();
    g.toggle_optimization(0, 5).unwrap();
    assert!(g.contract_ready());
    g.tick();
    // A nearby replica is faster, but exceeds the compute budget.
    g.toggle_optimization(0, 6).unwrap();
    assert!(g.benchmark_ready(0));
    assert!(!g.contract_ready());
    g.tick();
    assert_eq!(g.reliable_days, 1);
    g.toggle_optimization(0, 6).unwrap();
    assert!(g.contract_ready());
    g.tick();
    assert_eq!(g.reliable_days, 2);
}

#[test]
fn the_last_day_of_a_lease_can_still_fulfil_a_reserve_commitment() {
    let mut g = lab(5);
    assert_eq!(g.contract_requirement(), Requirement::SpareCapacity);
    g.rigs = vec![3, 3];
    g.apis.push(endpoint(g.challenge().0));
    assert_eq!(g.capacity(), g.load());
    g.lease(1).unwrap();
    assert_eq!(g.capacity(), 2 * g.load());
    for _ in 0..7 {
        g.tick()
    }
    assert_eq!(g.reliable_days, 7);
    assert_eq!(g.cloud(), 0);
    g.tick();
    assert_eq!(g.served(), g.load());
    assert_eq!(g.reliable_days, 7);
}

#[test]
fn each_medal_endowment_is_paid_once_and_only_on_a_win() {
    for (wins, bonus, medal, next) in [
        (11, 100_000, "Bronze", 24),
        (23, 250_000, "Silver", 36),
        (35, 500_000, "Gold", 36),
    ] {
        let mut g = lab(wins);
        g.day = 60;
        assert_eq!(g.service_goal(), wins + 1);
        let mut miss = g.clone();
        g.reliable_days = g.challenge().2;
        assert_eq!(g.contract_status(), "Target secured");
        let award = g.contract_award();
        let forecast = g.cash + g.net() + award;
        g.tick();
        assert_eq!(g.cash, forecast);
        assert_eq!(g.service_medal(), medal);
        assert_eq!(g.service_goal(), next);
        assert_eq!(g.wins, wins + 1);
        assert!(g.log[0].contains(medal));

        // The maximum penalty excludes the bonus. A missed target keeps
        // the medal available on the next commission.
        assert_eq!(miss.contract_status(), "Too few days left");
        assert_eq!(miss.contract_penalty() * 4, award - bonus);
        let forecast = miss.cash + miss.net() - miss.contract_penalty();
        miss.tick();
        assert_eq!(miss.cash, forecast);
        assert_eq!(miss.wins, wins);
        assert_eq!(miss.contract_award(), 4 * miss.contract_penalty() + bonus);
        assert_eq!(g.contract_award(), 4 * g.contract_penalty());
    }
}

#[test]
fn lost_contracts_leave_cash_to_recover() {
    let mut g = lab(18);
    g.day = 60;
    g.cash = g.expenses() + 1_000;
    let rep = g.rep;
    g.tick();
    assert_eq!(g.cash, 900);
    assert_eq!(g.rep, rep - 15);
    assert_eq!(g.deadline, 121);
    assert!(!g.paused());
}

#[test]
fn competing_services_reduce_rates_after_asi_and_stale_models_can_be_retired() {
    let mut g = lab(0);
    g.apis.push(endpoint(10));
    let initial = g.income();
    for cycle in 0..24 {
        assert_eq!(g.cycle, cycle);
        assert_eq!(g.service_market(), (100 - 5 * cycle).max(40));
        assert_eq!(g.income(), initial * g.service_market() / 100);
        let next = g.service_market_next();
        g.cycle += 1;
        assert_eq!(g.service_market(), next);
    }
    g.apis[0].age = 153;
    assert!(g.income() > 0);
    g.apis[0].age = 154;
    assert_eq!(g.income(), 0);
    assert!(g.load() > 0);
    let mut earlier = g.clone();
    earlier.won = false;
    assert_eq!(earlier.service_market(), 100);
    assert!(earlier.income() > 0);
    g.retire(0).unwrap();
    assert_eq!(g.load(), 0);
}

#[test]
fn asi_release_warning_counts_only_newly_expired_endpoints() {
    for monitored in [false, true] {
        let mut lab = lab(0);
        lab.tech[8] = monitored;
        for kind in [0, 1, 5, 10, 11, 12] {
            let mut api = endpoint(kind);
            api.age = lab.paying_term(kind) - i32::from(kind == 0);
            lab.apis.push(api);
        }
        lab.apis[1].age = 1000;
        let mut earlier = lab.clone();
        earlier.won = false;
        // The inbox still has a day left. Forecast is long expired, and
        // RSI / AGI have their own short window both before and after ASI.
        assert_eq!(earlier.expiring_at_asi(), 2);
        assert_eq!(lab.expiring_at_asi(), 0);
        let paying = |g: &Game| g.apis.iter().filter(|a| a.paying_days(g) > 0).count();
        assert_eq!(paying(&earlier) - paying(&lab), earlier.expiring_at_asi());
    }
}

#[test]
fn performance_tips_distinguish_switches_from_an_incompatible_model() {
    let mut seen = std::collections::BTreeSet::new();
    for cycle in 12..48 {
        let g = lab(cycle);
        let Requirement::Performance(cap) = g.contract_requirement() else {
            continue;
        };
        let kind = g.challenge().0;
        let mut api = endpoint(kind);
        if cap.is_none() {
            seen.insert(kind);
            assert_eq!(g.performance_barrier(&api), None);
            api.arch = if kind == 10 { 1 } else { 2 };
            let hint = g.performance_barrier(&api).unwrap();
            assert!(hint.contains("Retrain"), "{kind} {hint}");
            api.student = true;
            assert_eq!(g.performance_barrier(&api), None, "{kind}");
        } else {
            api.compact = true;
            api.student = true;
            api.score = 95;
            assert_eq!(g.performance_barrier(&api), None);
        }
    }
    assert_eq!(seen, std::collections::BTreeSet::from([7, 9, 10]));
}

#[test]
fn contract_planning_identifies_rating_design_and_precision_constraints() {
    use Requirement::*;
    for cycle in 0..48 {
        let mut g = lab(cycle);
        let (kind, score, days) = g.challenge();
        let mut plan = Plan {
            kind,
            ..Default::default()
        };
        let mut viable = false;
        assert_eq!(g.contract_targets(Plan::default()), None);
        for (arch, design) in plan.architectures().iter().enumerate() {
            plan.arch = arch;
            let t = g.contract_targets(plan).unwrap();
            viable |= t.full.is_some() || t.student.is_some();
            for release in [t.full, t.student].into_iter().flatten() {
                assert!(release == score || release == score + 4);
                assert!(release <= 99);
            }
            match g.contract_requirement() {
                Design(a) => assert_eq!(t.full.is_some(), a == arch),
                Student => assert_eq!((t.full, t.student), (None, Some(score))),
                CompactStudent => assert_eq!((t.full, t.student), (None, Some(score + 4))),
                Performance(None) if arch == if kind == 10 { 1 } else { 2 } => {
                    assert_eq!((t.full, t.student), (None, Some(score)), "{kind}")
                }
                Performance(Some(_)) | LoadLimit(_) if arch == 0 => assert!(t.student.is_some()),
                _ => (),
            }
            if matches!(g.contract_requirement(), Performance(_) | LoadLimit(_)) {
                println!("term {cycle}, {kind} {} at {score} => {t:?}", design.name);
            }
        }
        assert!(viable, "No eligible model in term {cycle}");
        g.reliable_days = days;
        assert_eq!(g.contract_targets(plan), None);
    }
}
