//! Compare the board's quotes with live actions and actual daily billing.
//! No new incidents, unquoted audits, distillation or contract awards.
mod endpoints;
use frontier_lab::{
    catalog::{BRIEFS, ORDER, TECH},
    sim::{Api, Game, Plan},
};

fn variants(kind: usize) -> [Plan; 4] {
    [(false, false), (false, true), (true, false), (true, true)].map(|(curated, deep)| Plan {
        kind,
        curated,
        deep,
        ..Default::default()
    })
}

fn campus() -> Game {
    let mut g = Game {
        day: 344,
        office: 2,
        cash: 10_000_000,
        next_event: 100_000,
        rigs: vec![6, 6],
        tech: [true; TECH.len()],
        best: [99; BRIEFS.len()],
        cleared: [true; BRIEFS.len()],
        ..Default::default()
    };
    g.migrate_machines();
    for role in [1, 2, 3, 4, 1, 3, 2] {
        g.hire(role).unwrap();
    }
    for (person, level) in g.team.iter_mut().zip([4, 4, 4, 4, 4, 4, 3, 2]) {
        person.level = level;
    }
    g
}

#[test]
fn the_four_plans_serve_different_business_goals() {
    let mut g = Game::default();
    let margin = |g: &Game, p: Plan| g.forecast(p).net();
    // A small historical sample makes more epochs poor value.
    let [basic, longer, curated, both] = variants(1);
    for p in [longer, curated, both] {
        assert!(margin(&g, basic) > margin(&g, p));
    }
    // Dispatch already has reliable outcome labels. More fitting is both
    // cheaper and higher-scoring than manually checking every route.
    g.hire(1).unwrap();
    g.buy(1, 0).unwrap();
    let [_, longer, curated, _] = variants(8);
    assert!(longer.cost() < curated.cost());
    assert!(g.quality(longer) > g.quality(curated));
    assert!(margin(&g, longer) > margin(&g, curated));
    // A small product catalog can overfit. New feedback restores the
    // value of additional epochs without changing serving load.
    let mut g = campus();
    g.team.truncate(4);
    g.team.iter_mut().for_each(|p| p.level = 3);
    let [_, _, curated, both] = variants(17);
    assert!(g.forecast(curated).can_pass && !g.forecast(both).can_pass);
    assert!(g.estimate(curated) <= g.estimate(both));
    for recipe in [1, 2] {
        let long = Plan { recipe, ..both };
        let short = Plan { recipe, ..curated };
        assert!(g.quality(long) > g.quality(short));
        assert!(g.forecast(long).can_pass);
        assert_eq!(long.load(false), short.load(false));
    }
    // A new team needs both coverage and time to learn from rare scenes.
    g.hire(4).unwrap();
    let [basic, longer, curated, both] = variants(6);
    for p in [basic, longer, curated] {
        assert!(!g.forecast(p).can_pass);
    }
    assert!(g.forecast(both).can_pass);
}

#[test]
fn first_run_quote_includes_bills_and_no_unearned_rewards() {
    let g = Game::default();
    let p = variants(0)[2];
    let q = g.forecast(p);
    assert_eq!(
        (p.cost(), q.checks, q.bills, q.reserve),
        (261, 90, 242, 593)
    );
    assert_eq!(
        (q.days, q.fitting_days, q.score, q.offer),
        (11, 4, 80, 1996)
    );
}

fn play(g: &Game, p: Plan, votes: usize) -> bool {
    let initial = serde_json::to_vec(g).unwrap();
    let q = g.forecast(p);
    assert_eq!(initial, serde_json::to_vec(g).unwrap());
    let mut lab = g.clone();
    lab.start(p).unwrap();
    let mut lowest = lab.cash;
    let (mut fit, mut missed, mut bills) = (0, 0, 0);
    let mut lost = 0_i64;
    for _ in 0..500 {
        let r = lab.run.as_ref().unwrap();
        if lab.pay_due().is_some() {
            lab.match_all_offers().unwrap();
        } else if r.post_review {
            lab.post_train(false).unwrap();
        } else if r.decision {
            lab.review(votes & (1 << r.round) != 0).unwrap();
        } else if r.phase() == 6 {
            if r.audit_required() || (q.rescue.is_some() && !r.audit) {
                if let Some(audit) = q.rescue {
                    assert_eq!(audit.fee, r.audit_cost());
                }
                lab.audit().unwrap();
            } else {
                assert_eq!(lab.day - g.day, q.days, "{p:?}");
                assert_eq!(
                    (fit, missed, bills),
                    (q.fitting_days, q.short_days, q.bills)
                );
                assert_eq!(lost, q.missed_sales);
                let paid_all = votes == (1 << r.rounds()) - 1;
                let budgeted = q.rescue.map_or(paid_all, |a| {
                    let (_, paid, free) = r.review_text();
                    a.review == if paid_all { paid } else { free }
                });
                if budgeted {
                    assert_eq!(r.spent - g.setup(p), q.checks);
                    assert_eq!(i64::from(g.cash - lowest), q.reserve);
                    if r.brief().safety == 0 || !q.can_pass {
                        assert_eq!(lab.payout(r) + lab.grant(r), q.offer);
                        assert_eq!(r.passed(), q.can_pass);
                    }
                }
                return r.passed();
            }
        } else {
            assert!(!lab.paused());
            fit += i32::from(lab.fitting());
            missed += i32::from(lab.served() < lab.load());
            for bill in lab.api_bills() {
                lost += i64::from(bill.potential - bill.earned);
            }
            bills += lab.expenses();
            lab.tick();
        }
        lowest = lowest.min(lab.cash);
    }
    panic!("Stalled for {p:?}");
}

#[test]
fn forecast_follows_lease_course_and_slowdown_expiry_without_changing_the_save() {
    let mut g = Game {
        cash: 20_000,
        next_event: 999,
        throttle: 6,
        tired: 5,
        ..Default::default()
    };
    g.hire(1).unwrap();
    g.teach(1).unwrap();
    g.lease(1).unwrap();
    g.apis.push(Api {
        age: 72,
        ..endpoints::standard(0, 85)
    });
    let p = variants(0)[3];
    let q = g.forecast(p);
    assert!(q.days > g.market.lease_days);
    assert!(q.short_days > 0 && q.missed_sales > 0);
    play(&g, p, 1);
    // Demand expires mid-run. The endpoint still consumes capacity.
    g.apis[0].age = g.paying_term(0) - 6;
    play(&g, p, 1);
}

#[test]
fn budget_for_a_specialist_coming_back_from_school_during_a_run() {
    let mut g = Game {
        next_event: 999,
        ..Default::default()
    };
    g.hire(1).unwrap();
    g.teach(1).unwrap();
    for _ in 0..g.course_days() {
        g.tick();
    }
    g.teach(1).unwrap();
    let plan = variants(1)[2];
    let old_rate = g.expenses();
    let q = g.forecast(plan);
    let away = g.course_days();
    play(&g, plan, 1);
    assert_eq!(g.team[1].course, away);
    assert!(q.days > away);
    for _ in 0..away {
        g.tick();
    }
    g.match_all_offers().unwrap();
    assert!(g.expenses() > old_rate);
    assert_eq!(q.bills, old_rate * away + g.expenses() * (q.days - away));
}

#[test]
fn quotes_follow_rival_dates_repeated_reviews_and_audits() {
    let base = campus();
    for id in ORDER {
        let mut g = base.clone();
        if BRIEFS[id].people < g.team.len() {
            g.assign(1).unwrap();
        }
        // A first caption sale includes the grant. Other briefs may require it.
        g.best[3] = if id == 3 { 0 } else { 99 };
        // The final trial takes the entire campus. A side project can
        // finish on the same team before launch but cannot double-book it.
        if BRIEFS[id].people == 8 && g.assignments.active.is_some() {
            assert!(g.lock(id).is_some());
            g.cancel_assignment().unwrap();
        }
        for p in variants(id) {
            if BRIEFS[id].safety == 0 {
                play(&g, p, 1);
            } else {
                let rounds = match id {
                    10 => 1,
                    12 => 2,
                    _ => 3,
                };
                let mut possible = false;
                for votes in 0..(1 << rounds) {
                    possible |= play(&g, p, votes);
                }
                assert_eq!(g.forecast(p).can_pass, possible, "{p:?}");
            }
        }
    }
}

#[test]
fn research_agent_only_quotes_an_extra_audit_when_no_ordinary_path_passes() {
    let mut g = campus();
    let mut quoted = 0;
    let mut direct = 0;
    let mut report = 0;
    for p in variants(10) {
        for arch in 0..p.architectures().len() {
            for recipe in 0..p.recipes().len() {
                let p = Plan { arch, recipe, ..p };
                let q = g.forecast(p);
                let paths = g.trial_paths(p, None);
                assert_eq!(paths.count > 0, q.can_pass, "{p:?}");
                if let Some(audit) = q.rescue {
                    quoted += 1;
                    assert!(q.can_pass);
                    assert_eq!(paths.fees, Some(q.checks));
                    let mut successful = 0;
                    for (choice, name) in ["Draft workspace", "Require approval"]
                        .into_iter()
                        .enumerate()
                    {
                        let passed = play(&g, p, choice);
                        successful += usize::from(passed);
                        assert!(passed || audit.review != name, "{p:?}");
                    }
                    assert_eq!(paths.count, successful);
                    g.tech[7] = false;
                    let ordinary = g.forecast(p);
                    assert!(ordinary.rescue.is_none() && !ordinary.can_pass);
                    assert!(ordinary.days < q.days && ordinary.offer < q.offer);
                    g.tech[7] = true;
                } else if q.can_pass {
                    direct += 1;
                    assert!(play(&g, p, 0) || play(&g, p, 1));
                } else {
                    report += 1;
                }
            }
        }
    }
    assert!(
        quoted > 0 && direct > 0 && report > 0,
        "{quoted} audits, {direct} ordinary passes, {report} reports"
    );
}

#[test]
fn a_neighbouring_run_shares_compute_then_frees_it() {
    for delay in [0, 2, 4] {
        let mut g = Game {
            cash: 30_000,
            next_event: 1_000,
            ..Game::default()
        };
        g.hire(1).unwrap();
        g.selection = Some(1 << g.team[0].name);
        g.start(variants(0)[0]).unwrap();
        for _ in 0..delay {
            g.tick();
        }
        let plan = variants(1)[3];
        let initial = serde_json::to_vec(&g).unwrap();
        let q = g.forecast(plan);
        assert_eq!(initial, serde_json::to_vec(&g).unwrap());
        let mut solo = g.clone();
        solo.selection = Some(g.planning_team());
        solo.run = None;
        let alone = solo.forecast(plan);
        // A late start can overlap data preparation only. Do not charge a
        // blanket slowdown just because another project is still running.
        if delay == 4 {
            assert_eq!(q.fitting_days, alone.fitting_days);
        } else {
            assert!(q.fitting_days > alone.fitting_days, "delay {delay}");
        }
        let start = g.day;
        g.start(plan).unwrap();
        let (mut days_shared, mut days_alone) = (0, 0);
        for _ in 0..60 {
            let r = g.run.as_ref().unwrap();
            if r.decision {
                g.review(true).unwrap();
            } else if r.phase() == 6 {
                if r.plan.kind == plan.kind {
                    assert_eq!(g.day - start, q.days, "delay {delay}");
                    assert!(days_alone > 0);
                    assert_eq!(days_shared > 0, delay != 4);
                    assert_eq!(days_shared + days_alone, q.fitting_days);
                    assert_eq!(g.payout(r), q.offer);
                    break;
                }
                g.release(false).unwrap();
            } else {
                if g.jobs().any(|r| r.plan.kind == plan.kind && r.fitting()) {
                    if g.jobs().filter(|r| r.fitting()).count() > 1 {
                        days_shared += 1;
                    } else {
                        days_alone += 1;
                    }
                }
                g.tick();
            }
        }
        assert_eq!(g.day - start, q.days);
    }
}

#[test]
fn paper_completion_returns_systems_capacity_during_the_run() {
    let mut g = Game {
        cash: 30_000,
        science: 12,
        next_event: 1_000,
        ..Default::default()
    };
    g.hire(4).unwrap();
    g.team[1].level = 4;
    g.buy(1, 0).unwrap();
    g.begin_paper(3, 1 << g.team[1].name).unwrap();
    let p = variants(1)[3];
    assert!(g.forecast(p).days > g.paper_study(3).unwrap().left);
    play(&g, p, 1);
}

#[test]
fn review_choices_quote_the_live_checkpoint_and_remaining_bills() {
    let mut timelines = std::collections::BTreeSet::new();
    for kind in ORDER.into_iter().filter(|&kind| BRIEFS[kind].safety == 0) {
        for p in variants(kind) {
            let mut g = campus();
            // These are commission repeats. Vary staffing to exercise day rounding.
            if matches!(kind, 1 | 15) {
                g.team.truncate(3);
            }
            g.start(p).unwrap();
            while !g.run.as_ref().unwrap().decision {
                if g.run.as_ref().unwrap().post_review {
                    g.post_train(kind % 2 == 0).unwrap();
                } else {
                    g.tick();
                }
                assert!(g.day < 1000);
            }
            let mut days = [0; 2];
            for fund in [false, true] {
                let mut live = g.clone();
                let q = live.review_projection(fund).unwrap();
                days[usize::from(fund)] = q.days;
                live.review(fund).unwrap();
                assert!(live.review_projection(fund).is_none());
                while !live.paused() {
                    live.tick();
                }
                let r = live.run.as_ref().unwrap();
                assert_eq!(r.phase(), 6);
                assert_eq!(q.days, live.day - g.day, "{p:?} fund={fund}");
                assert_eq!(q.score, r.score());
                assert_eq!(q.can_pass, r.passed());
                assert_eq!(q.offer, live.payout(r) + live.grant(r));
                assert_eq!(q.net(), q.offer + live.cash - g.cash);
            }
            timelines.insert(days[0].cmp(&days[1]));
        }
    }
    assert_eq!(
        timelines.len(),
        3,
        "some commissions should speed up testing or extend it"
    );
}

#[test]
fn the_earlier_checkpoint_restores_validation_quality_when_extra_fitting_hurts() {
    let mut g = campus();
    let p = variants(2)[1];
    let earlier = variants(2)[0];
    assert_eq!(p.overfit_gap(), 2);
    assert_eq!(variants(2)[3].overfit_gap(), 0);
    let before = g.quality(earlier);
    g.start(p).unwrap();
    while !g.paused() {
        g.tick()
    }
    let r = g.run.as_ref().unwrap();
    assert!(r.decision && r.review_text().2.contains("Restore"));
    assert_eq!(r.loss.len(), 25);
    assert!(r.loss.windows(2).all(|pair| pair[0].0 > pair[1].0));
    assert!(r.loss[24].1 > r.loss[18].1);
    let cash = g.cash;
    g.review(false).unwrap();
    assert_eq!(cash, g.cash);
    assert_eq!(before, g.run.as_ref().unwrap().score());
}

#[test]
fn real_audits_match_the_projected_cost_finish_date_and_approval() {
    for kind in ORDER {
        let mut g = campus();
        g.next_event = 10_000;
        let plan = variants(kind)[2];
        g.start(plan).unwrap();
        for _ in 0..150 {
            let r = g.run.as_ref().unwrap();
            if r.phase() == 6 {
                break;
            }
            assert!(g.audit_projection().is_none());
            if r.decision {
                let expected = r.reviewed_scores(true);
                g.review(true).unwrap();
                let r = g.run.as_ref().unwrap();
                assert_eq!(expected, (r.score(), r.assurance));
            } else if r.post_review {
                g.post_train(false).unwrap();
            } else {
                g.tick();
            }
        }
        // Exercise a close decision at the deadline and one that cannot
        // clear the gate, even after spending the independent audit fee.
        for (score, assurance) in [(97, 95), (42, 60), (99, 99)] {
            let mut live = g.clone();
            let r = live.run.as_mut().unwrap();
            assert_eq!(r.phase(), 6);
            r.quality = score;
            r.assurance = assurance;
            r.due = live.day;
            let before = serde_json::to_vec(&live).unwrap();
            let estimate = live.audit_projection();
            assert_eq!(before, serde_json::to_vec(&live).unwrap());
            if score == 99 && !live.run.as_ref().unwrap().audit_required() {
                assert!(estimate.is_none());
                assert!(live.audit().is_err());
                assert_eq!(before, serde_json::to_vec(&live).unwrap());
                continue;
            }
            let (q, evidence) = estimate.unwrap();
            live.audit().unwrap();
            for _ in 0..100 {
                if live.paused() {
                    break;
                }
                live.tick()
            }
            let r = live.run.as_ref().unwrap();
            assert_eq!((r.phase(), r.score(), r.assurance), (6, q.score, evidence));
            assert_eq!(q.can_pass, r.passed());
            assert_eq!(live.day, g.day + q.days);
            assert_eq!(g.cash - live.cash, q.checks + q.bills);
            assert_eq!(q.offer, live.payout(r) + live.grant(r));
            assert!(live.audit_projection().is_none());
            live.release(false).unwrap();
            assert_eq!(live.cash - g.cash, q.net());
        }
    }
}

#[test]
fn a_new_project_can_make_an_existing_client_late_even_without_swapping() {
    let mut g = Game {
        day: 45,
        cash: 50_000,
        office: 1,
        next_event: 500,
        ..Game::default()
    };
    g.tech[0] = true;
    g.buy(1, 0).unwrap();
    for role in [1, 3, 2] {
        g.recruit(role, 1).unwrap();
    }
    g.team[1].level = 2;
    g.apis.push(endpoints::standard(2, 86));
    g.selection = Some((1 << g.team[0].name) | (1 << g.team[1].name));
    g.start(Plan {
        kind: 2,
        arch: 2,
        curated: true,
        ..Plan::default()
    })
    .unwrap();
    let line = Plan {
        kind: 15,
        arch: 1,
        curated: true,
        ..Plan::default()
    };
    let q = g.forecast(line);
    assert_eq!(q.swapping_days, 0);
    assert!(g.day + q.days <= g.due(line));
    let first = g.project_delay(line).unwrap();
    assert_eq!(
        (first.kind, first.before, first.after, first.due),
        (2, 60, 66, 63)
    );
    assert!(first.misses_deadline());

    // Repeat part-way through data preparation, then part-way through fitting.
    // Every estimate must credit the already completed work on the old job.
    for elapsed in 0..10 {
        let before = serde_json::to_vec(&g).unwrap();
        let prediction = g.project_delay(line);
        assert_eq!(before, serde_json::to_vec(&g).unwrap());
        let finishes = [false, true].map(|launch| {
            let mut lab = g.clone();
            if launch {
                lab.start(line).unwrap();
            }
            for _ in 0..80 {
                let r = lab.run.as_ref().unwrap();
                if r.decision {
                    lab.review(true).unwrap();
                } else if r.phase() == 6 {
                    if r.plan.kind == 2 {
                        return lab.day;
                    }
                    lab.release(false).unwrap();
                } else {
                    lab.tick();
                }
            }
            panic!("inspector never finished")
        });
        assert_eq!(finishes[0], 60);
        assert_eq!(
            prediction.map(|d| [d.before, d.after]),
            (finishes[1] > finishes[0]).then_some(finishes),
            "day {}",
            g.day
        );
        g.tick();
        assert_eq!(g.day, 46 + elapsed);
    }
}

fn trial_result(mut lab: Game, votes: usize) -> bool {
    for _ in 0..100 {
        let r = lab.run.as_ref().unwrap();
        if r.decision {
            lab.review(votes & (1 << r.round) != 0).unwrap();
        } else if r.phase() == 6 {
            if !r.passed() && lab.tech[7] && r.needs_or_benefits_from_audit() {
                lab.audit().unwrap();
            } else {
                return r.passed();
            }
        } else {
            lab.tick();
        }
    }
    panic!("trial never finished")
}

#[test]
fn a_student_or_the_wrong_funded_review_can_end_the_only_approval_path() {
    let mut g = campus();
    assert_eq!(g.distillation_outcomes(), None);
    assert_eq!(g.review_outcomes(), None);
    g.start(Plan {
        kind: 13,
        ..Plan::default()
    })
    .unwrap();
    while !g.paused() {
        g.tick();
    }
    let r = g.run.as_mut().unwrap();
    assert!(r.post_review);
    r.quality = 80;
    r.assurance = 90;
    let check = serde_json::to_vec(&g).unwrap();
    let forecasts = g.distillation_outcomes().unwrap();
    assert_eq!(forecasts, [true, false]);
    assert_eq!(check, serde_json::to_vec(&g).unwrap());
    for (i, student) in [false, true].into_iter().enumerate() {
        let mut trial = g.clone();
        trial.post_train(student).unwrap();
        let passing: Vec<_> = (0..8)
            .filter(|&votes| trial_result(trial.clone(), votes))
            .collect();
        assert_eq!(forecasts[i], !passing.is_empty());
        if !student {
            assert_eq!(passing, vec![6]);
        }
        for round in 0..3 {
            while !trial.paused() {
                trial.tick();
            }
            assert_eq!(trial.run.as_ref().unwrap().round, round);
            let paths = [false, true].map(|paid| {
                let mut branch = trial.clone();
                branch.review(paid).unwrap();
                (0..8).any(|votes| trial_result(branch.clone(), votes))
            });
            assert_eq!(trial.review_outcomes(), Some(paths));
            trial.review(round != 0).unwrap();
        }
        while !trial.paused() {
            trial.tick();
        }
        assert_eq!(trial.audit_projection().unwrap().0.can_pass, !student);
    }
}

#[test]
fn live_timing_credits_completed_phases_and_reviews_across_every_brief() {
    for kind in ORDER {
        for (student, fund) in [(false, true), (true, false)] {
            let mut g = campus();
            let plan = variants(kind)[2];
            let mut finish = g.day + g.forecast(plan).days;
            g.start(plan).unwrap();
            let mut step = None;
            for _ in 0..240 {
                let r = g.run.as_ref().unwrap();
                let time = g.timing(r);
                assert_eq!(
                    finish,
                    time.finish,
                    "day {} {kind} stage {} round {}",
                    g.day,
                    r.phase(),
                    r.round
                );
                if r.post_review {
                    g.post_train(student).unwrap();
                    if student {
                        finish = g.timing(g.run.as_ref().unwrap()).finish;
                    }
                    step = None;
                } else if r.decision {
                    g.review(fund).unwrap();
                    if !fund {
                        finish = g.timing(g.run.as_ref().unwrap()).finish;
                    }
                    step = None;
                } else if r.phase() == 6 {
                    if r.audit_required() {
                        g.audit().unwrap();
                        step = None;
                    } else {
                        break;
                    }
                } else {
                    if let Some((phase, day)) = step
                        && r.phase() == phase
                    {
                        assert_eq!(g.day + time.phase_days, day);
                    }
                    step = Some((r.phase(), g.day + time.phase_days));
                    assert!(time.phase_days > 0 && g.day + time.phase_days <= finish);
                    g.tick();
                }
            }
            assert_eq!(g.day, finish);
            assert_eq!(g.run.as_ref().unwrap().phase(), 6);
        }
    }
}
