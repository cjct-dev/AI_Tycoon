//! Exercise the same public actions as the desktop client, including
//! scheduling, observed results, approval, and reuse inside the lab.
mod endpoints;
mod pilots;

use frontier_lab::{
    catalog::{BRIEFS, NAMES, TECH},
    development::{Assistant, Task, program},
    sim::{Game, Plan},
    training::TrialAdvice,
};

fn research_lab(kind: usize) -> Game {
    let mut g = Game {
        office: 2,
        cash: 15_000_000,
        science: 128,
        rigs: vec![6; 3],
        next_event: 10_000,
        tech: [true; TECH.len()],
        best: [99; BRIEFS.len()],
        cleared: [true; BRIEFS.len()],
        ..Game::default()
    };
    g.best[kind] = 0;
    for role in [1, 2, 3, 4, 1, 2, 3] {
        g.hire(role).unwrap();
    }
    for person in &mut g.team {
        person.level = 4;
    }
    g
}

fn pilot(g: &mut Game, kind: usize, staff: u32, method: usize) {
    let before = (g.day, g.cash);
    let progress = g.progress(kind).unwrap();
    let quote = g.pilot_quote(kind, staff, method).unwrap();
    g.start_pilot(kind, staff, method).unwrap();
    assert_eq!(before.1 - g.cash, quote.cost);
    assert!(g.valid_development());
    assert_eq!(g.development.active.unwrap().result.gains, quote.gains);
    for d in 0..quote.days {
        assert_eq!(g.development.active.unwrap().left, quote.days - d);
        assert!(g.valid_development());
        assert!(!g.paused());
        g.tick();
    }
    if g.pay_due().is_some() {
        g.match_all_offers().unwrap();
    }
    assert!(g.development.active.is_none());
    assert!(g.valid_development());
    assert_eq!(g.day, before.0 + quote.days);
    let after = g.progress(kind).unwrap();
    assert_eq!(after.step, progress.step + 1);
    assert_eq!(after.target, progress.target);
    let observed = after.last.unwrap();
    assert_eq!(observed.method, method);
    let correcting = progress.step >= program(kind).unwrap().studies.len();
    for i in 0..2 {
        assert!((observed.gains[i] - quote.gains[i]).abs() <= i32::from(!correcting));
        if correcting && observed.gains[i] > 0 {
            assert!(after.achieved[i] <= after.target[i]);
        }
    }
}

fn validate(g: &mut Game, kind: usize, arch: usize) {
    while g.needs_program(kind) {
        let crew = g.pilot_team(kind);
        let method = pilots::choose(g, kind, crew, arch);
        pilot(g, kind, crew, method);
    }
    assert_eq!(g.validated_design(kind), Some(arch));
}

#[test]
fn every_program_can_finish_on_every_design_and_reuses_its_evidence() {
    let mut studies = 0;
    for (kind, b) in BRIEFS.iter().enumerate() {
        let Some(program) = program(kind) else {
            continue;
        };
        studies += program.studies.len();
        let choices = program
            .studies
            .iter()
            .filter(|s| s.task == Task::Architecture)
            .count();
        assert_eq!(choices, 1, "{}", b.title);
        for arch in 0..3 {
            let mut g = research_lab(kind);
            let p = Plan {
                kind,
                arch,
                ..Plan::default()
            };
            let baseline = g.quality(p);
            assert!(g.program_ready(kind));
            assert!(g.start(p).is_err());
            validate(&mut g, kind, arch);
            assert_eq!(g.quality(p), (baseline + 3).min(99));
            assert!(!g.program_ready(kind));
            assert!(g.start_pilot(kind, 1, 0).is_err());
            let fee = g.setup(p);
            g.start(p).unwrap();
            let r = g.run.as_ref().unwrap();
            assert!(r.first_build && g.valid_development());
            assert_eq!(r.spent, fee);
            let mut invalid = g.clone();
            invalid.development.notebook.clear();
            assert!(!invalid.valid_development());
        }
    }
    assert_eq!(studies, 40);
}

#[test]
fn local_and_rented_benches_reserve_staff_and_only_local_consumes_cu() {
    let mut g = research_lab(4);
    let staff = g.pilot_team(4);
    assert_eq!(staff.count_ones(), 2);
    let q = g.pilot_quote(4, staff, 0).unwrap();
    assert!(q.specialist && q.transfer && q.cu > 0);
    g.rigs = vec![0];
    assert!(g.start_pilot(4, staff, 0).unwrap_err().contains("rent"));
    g.development.rent = true;
    let cloud = g.pilot_quote(4, staff, 0).unwrap();
    assert!(cloud.cost > q.cost && cloud.cu == 0);
    assert_eq!(cloud.gains, q.gains);
    for invalid in [0, 7, 1 << 31] {
        assert!(g.start_pilot(4, invalid, 1).is_err());
    }
    assert!(g.start_pilot(4, staff, 3).is_err());
    assert!(g.start_pilot(999, staff, 0).is_err());
    g.cash = cloud.cost - 1;
    assert!(g.start_pilot(4, staff, 0).is_err());
    g.cash += 1;
    g.start_pilot(4, staff, 0).unwrap();
    assert_eq!(g.cash, 0);
    assert_eq!(g.idle_staff() & staff, 0);
    assert_eq!(g.pilot_cu(), 0);
    assert!(g.valid_development());
    assert!(g.pilot_assignment(usize::MAX).is_none());
    assert!(g.pilot_assignment(NAMES.len()).is_none());
}

#[test]
fn simultaneous_jobs_never_borrow_each_others_people() {
    let mut g = research_lab(4);
    let lead = g.team[1].name;
    let author = 1 << g.team[2].name;
    g.tech[0] = false;
    g.begin_paper(0, author).unwrap();
    assert!(g.start_pilot(4, author, 0).is_err());
    g.start_pilot(4, 1 << lead, 0).unwrap();
    assert_eq!(g.pilot_assignment(lead), Some(4));
    assert!(g.dismiss(1).is_err() && g.teach(1).is_err() && g.assign(1).is_err());
    assert!(g.start_pilot(4, 1, 1).is_err());
    assert!(g.begin_paper(0, 1 << lead).is_err());
    g.assign(3).unwrap();
    g.start(Plan::default()).unwrap();
    let r = g.run.as_ref().unwrap();
    assert_eq!(r.staff & (1 << lead | author | 1 << g.team[3].name), 0);
    assert!(g.valid_development() && g.valid_papers() && g.valid_rosters());
    let before = (
        r.done,
        g.development.active.unwrap().left,
        g.paper_study(0).unwrap().left,
    );
    g.tick();
    let r = g.run.as_ref().unwrap();
    assert!(r.stage > 0 || r.done > before.0);
    assert_eq!(g.development.active.unwrap().left, before.1 - 1);
    assert_eq!(g.paper_study(0).unwrap().left, before.2 - 1);
}

#[test]
fn a_rental_can_still_cost_requests_when_a_systems_engineer_leaves() {
    let mut g = research_lab(5);
    g.rigs = vec![1];
    g.apis.push(endpoints::standard(4, 92));
    assert_eq!(g.served(), g.load());
    let staff = 1 << g.team[4].name;
    for rented in [true, false] {
        g.development.rent = rented;
        let (served, lost) = g.pilot_projection(5, staff, 1).unwrap().shortfall.unwrap();
        let mut launched = g.clone();
        launched.start_pilot(5, staff, 1).unwrap();
        assert!(served < g.served() && lost > 0);
        let usage = g.pilot_capacity(staff, launched.pilot_cu());
        assert!(usage.systems_loss > 0);
        assert_eq!(usage.bench_loss, launched.pilot_cu());
        assert_eq!(
            g.capacity() - usage.systems_loss - usage.bench_loss,
            usage.remaining
        );
        assert_eq!(usage.remaining, launched.capacity());
        assert_eq!(usage, launched.pilot_capacity(staff, launched.pilot_cu()));
        assert_eq!(served, launched.served());
        assert_eq!(lost, g.income() - launched.income());
        if rented {
            assert!(g.pilot_projection(5, 1, 1).unwrap().shortfall.is_none());
        }
    }
}

#[test]
fn first_approval_unlocks_private_tools_and_tool_choices_are_snapshotted() {
    let mut g = research_lab(7);
    for (i, helper) in [(5, Assistant::Code), (10, Assistant::Agent)] {
        g.best[i] = BRIEFS[i].target - 1;
        assert!(g.set_helper(helper).is_err());
        g.best[i] += 1;
        if i == 10 {
            g.cleared[i] = false;
            assert!(g.set_helper(helper).is_err());
            g.cleared[i] = true;
        }
        g.set_helper(helper).unwrap();
        assert_eq!(g.development.helper, helper);
    }
    let staff = g.pilot_team(7);
    let mut quotes = Vec::new();
    for helper in Assistant::ALL {
        g.set_helper(helper).unwrap();
        quotes.push(g.pilot_quote(7, staff, 2).unwrap());
        assert_eq!(helper.savings(Task::Replication, 18), 0);
    }
    assert_eq!(Assistant::Code.savings(Task::Evaluation, 18), -1);
    assert!(quotes[0].days > quotes[1].days && quotes[1].days > quotes[2].days);
    assert!(quotes[0].cost < quotes[1].cost && quotes[1].cost < quotes[2].cost);
    g.start_pilot(7, staff, 2).unwrap();
    g.set_helper(Assistant::Off).unwrap();
    let snapshot = g.development.active.unwrap().result;
    assert_eq!(snapshot.helper, Assistant::Agent);
    assert_eq!(snapshot.days, quotes[2].days);
    assert_eq!(snapshot.fee, quotes[2].cost);
    assert!(g.valid_development());
    while g.development.active.is_some() {
        g.tick();
    }
    assert_eq!(g.development.notebook[0].helper, Assistant::Agent);
    validate(&mut g, 7, 2);
    let p = Plan {
        kind: 7,
        arch: 2,
        ..Plan::default()
    };
    let mut manual = g.clone();
    manual.start(p).unwrap();
    let normal = manual.run.as_mut().unwrap();
    g.set_helper(Assistant::Agent).unwrap();
    let cost = g.setup(p);
    g.start(p).unwrap();
    g.set_helper(Assistant::Off).unwrap();
    let assisted = g.run.as_mut().unwrap();
    assert_eq!(assisted.spent, cost);
    assert_eq!(assisted.helper, Assistant::Agent);
    assert!(cost > normal.spent);
    for i in 0..normal.brief().phases.len() - 1 {
        normal.stage = i;
        assisted.stage = i;
        if matches!(normal.phase(), 0 | 4) {
            assert!(assisted.work() < normal.work());
        } else {
            assert_eq!(assisted.work(), normal.work());
        }
    }
    normal.audit = true;
    assisted.audit = true;
    assert_eq!(assisted.work(), normal.work());
}

#[test]
fn every_validation_path_to_the_last_trial_has_a_way_forward() {
    for arch in 0..3 {
        let mut g = research_lab(13);
        validate(&mut g, 13, arch);
        let mut p = Plan {
            kind: 13,
            arch,
            ..Plan::default()
        };
        for _ in 0..6 {
            let before = (g.day, g.cash);
            let advice = g.trial_advice(p);
            assert_eq!((g.day, g.cash), before);
            match advice {
                None => break,
                Some(TrialAdvice::Draft(alt)) => p = alt,
                Some(TrialAdvice::Station) => {
                    g.construct(3).unwrap();
                }
                Some(choice @ (TrialAdvice::Labels | TrialAdvice::Preflight)) => {
                    let i = if choice == TrialAdvice::Labels { 1 } else { 3 };
                    g.assign(i).unwrap();
                    while g.assignments.active.is_some() {
                        g.tick();
                    }
                }
                other => panic!("Unexpected preparation {other:?}"),
            }
        }
        assert!(g.forecast(p).can_pass, "Design {arch} left the team stuck");
    }
}

#[test]
fn re_tests_use_fresh_evidence_and_tampered_notebooks_are_rejected() {
    let kind = 12;
    let mut g = research_lab(kind);
    g.seed = 6;
    // Deliberately cover familiar domains at the expense of transfer.
    for m in [2, 2, 1, 2, 0] {
        let staff = g.pilot_team(kind);
        pilot(&mut g, kind, staff, m);
    }
    let before = g.progress(kind).unwrap();
    assert!(g.needs_program(kind));
    assert_eq!(before.step, program(kind).unwrap().studies.len());
    assert!(before.achieved[0] >= before.target[0]);
    assert!(g.start_pilot(kind, 1, 0).is_err());
    while g.needs_program(kind) {
        pilot(&mut g, kind, 1, 1);
    }
    let after = g.progress(kind).unwrap();
    assert!(after.step > 6);
    assert_eq!(after.achieved[1], after.target[1]);
    let mut extra = after.last.unwrap();
    extra.step += 1;
    extra.gains = [0, 1];
    g.development.notebook.push(extra);
    assert!(!g.valid_development());
    g.development.notebook.pop();
    g.development.notebook.last_mut().unwrap().gains = [1, 0];
    assert!(!g.valid_development());
    g.development.notebook[1].step = usize::MAX;
    assert!(!g.valid_development());
    g.development.notebook[0].kind = usize::MAX;
    assert!(!g.valid_development());
}

#[test]
fn pilot_becomes_a_reusable_asset_only_after_finishing_all_studies() {
    let mut g = research_lab(4);
    let target = g.progress(4).unwrap().target;
    g.tick();
    g.seed = 123456;
    assert_eq!(g.progress(4).unwrap().target, target);
    let staff = g.pilot_team(4);
    g.start_pilot(4, staff, 2).unwrap();
    assert!(g.needs_program(4));
    let mut corrupt = g.clone();
    corrupt.development.active.as_mut().unwrap().left = 1;
    assert!(!corrupt.valid_development());
    corrupt = g.clone();
    corrupt.won = true;
    assert!(!corrupt.valid_development());
    let mut loaded: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
    while g.development.active.is_some() {
        g.tick();
        loaded.tick();
    }
    assert_eq!(
        g.progress(4).unwrap().achieved,
        loaded.progress(4).unwrap().achieved
    );
    assert!(loaded.valid_development());
    assert!(loaded.validated_design(4).is_none());
    assert!(loaded.pilot_assignment(g.team[1].name).is_none());
}

#[test]
fn budget_replays_scheduled_work_and_stops_before_unknown_choices() {
    for case in 0..4 {
        let mut g = research_lab(10);
        g.set_helper(Assistant::Code).unwrap();
        g.lease(1).unwrap();
        g.market.lease_days = 2;
        if case == 1 {
            g.apis.push(endpoints::standard(4, 96));
        }
        if case == 2 {
            g.selection = Some(1);
            g.start(Plan::default()).unwrap();
        }
        let staff = g.pilot_team(10);
        let quote = g.pilot_quote(10, staff, 2).unwrap();
        if case == 3 {
            g.cash = quote.cost + g.expenses();
        }
        let before = (g.day, g.cash, g.seed);
        let budget = g.pilot_projection(10, staff, 2).unwrap();
        assert_eq!((g.day, g.cash, g.seed), before);
        assert!(g.development.active.is_none());
        g.start_pilot(10, staff, 2).unwrap();
        let mut low = g.cash;
        while !g.paused() && g.development.active.is_some() {
            g.tick();
            low = low.min(g.cash);
        }
        assert_eq!(budget.low_cash, low);
        assert_eq!(budget.days, g.day - before.0);
        match case {
            2 => assert!(budget.days < quote.days && g.paused()),
            3 => assert!(budget.low_cash < 0 && budget.days == 2),
            _ => assert_eq!(budget.days, quote.days),
        }
    }
}

#[test]
fn assisted_pilot_only_earns_practice_for_days_actually_worked() {
    use frontier_lab::careers::MAX_PRACTICE_DAYS;
    let results = Assistant::ALL.map(|helper| {
        let mut g = research_lab(17);
        g.team[0].level = 1;
        g.set_helper(helper).unwrap();
        let q = g.pilot_quote(17, 1, 0).unwrap();
        pilot(&mut g, 17, 1, 0);
        let credit = MAX_PRACTICE_DAYS.min(q.days as u16);
        assert_eq!(g.team[0].experience(0).0, credit);
        assert_eq!(g.team[0].experience(1).0, credit.div_ceil(2));
        (credit, g.development.notebook[0].gains)
    });
    assert!(results[0].0 > results[2].0);
    assert!(results.iter().all(|r| r.1 == results[0].1));
}

#[test]
fn linked_tests_only_reward_the_question_the_previous_study_raised() {
    use frontier_lab::development::FollowUp;
    for k in 11..=13 {
        let steps = program(k).unwrap().studies;
        let mut linked = 0;
        for (step, question) in steps.iter().enumerate() {
            for (choice, option) in question.methods.iter().enumerate() {
                let Some(link) = option.follow_up else {
                    continue;
                };
                linked += 1;
                let mut g = research_lab(k);
                for j in 0..=step {
                    let crew = g.pilot_team(k);
                    pilot(&mut g, k, crew, if j == step { choice } else { 0 });
                }
                let crew = g.pilot_team(k);
                assert_eq!(g.progress(k).unwrap().follow_up(), Some(link));
                assert!(link.method < 3 && link.axis < 2);
                for (method, trial) in steps[step + 1].methods.iter().enumerate() {
                    let quote = g.pilot_quote(k, crew, method).unwrap();
                    let mut expected = trial.gains.map(|v| v + i32::from(quote.specialist));
                    if method == link.method {
                        expected[link.axis] += FollowUp::BONUS;
                    }
                    assert_eq!(quote.gains, expected);
                }
                pilot(&mut g, k, crew, link.method);
                g.development.notebook.last_mut().unwrap().gains[link.axis] -= FollowUp::BONUS;
                assert!(!g.valid_development());
            }
        }
        assert_eq!(linked, 6);
    }
}

// Same staff, same design, same held-out tasks. Only the way to pick a
// non-architecture study varies. Run more cohorts for a release balance pass.
#[test]
fn late_trials_reward_using_the_measurements_before_scaling() {
    let n = std::env::var("FRONTIER_COHORTS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1024u32);
    for kind in [11, 12, 13] {
        let base = research_lab(kind);
        let p = program(kind).unwrap();
        let mut cleared = [0; 2];
        for seed in 0..n {
            for (strategy, count) in cleared.iter_mut().enumerate() {
                let mut g = base.clone();
                g.seed = seed;
                for study in p.studies {
                    let crew = g.pilot_team(kind);
                    let method = if strategy == 0 {
                        usize::from(study.task == Task::Architecture)
                    } else {
                        pilots::choose(&g, kind, crew, 1)
                    };
                    g.start_pilot(kind, crew, method).unwrap();
                    while g.development.active.is_some() {
                        assert!(!g.paused());
                        g.tick();
                    }
                    if g.pay_due().is_some() {
                        g.match_all_offers().unwrap();
                    }
                }
                *count += u32::from(!g.needs_program(kind));
            }
        }
        println!(
            "{} cleared without retests out of {n}. First option {}, evidence-led {}.",
            BRIEFS[kind].title, cleared[0], cleared[1]
        );
        if n >= 1024 {
            // Replication is an introduction to linked studies. The later
            // trials should need retests more often, even with specialists.
            assert!(cleared[1] > cleared[0] && cleared[1] < n);
            let rate = cleared[1] as f64 / n as f64;
            let range = [0.85..1.0, 0.65..0.85, 0.40..0.65][kind - 11].clone();
            assert!(range.contains(&rate), "kind {kind}, rate {rate}");
        }
    }
}
