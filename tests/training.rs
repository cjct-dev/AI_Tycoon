use frontier_lab::{
    catalog::{BRIEFS, ORDER, TECH},
    sim::{Game, Plan, Run},
};

/// A lab with enough equipment and clearances to inspect any single project.
/// No deployments, temporary boosts or incidents change its phase estimates.
fn lab() -> Game {
    let mut g = Game {
        office: 2,
        cash: 5_000_000,
        next_event: 1_000,
        rigs: vec![6, 6],
        tech: [true; TECH.len()],
        best: [99; BRIEFS.len()],
        cleared: [true; BRIEFS.len()],
        ..Default::default()
    };
    for role in [1, 2, 3, 4, 1, 2, 3] {
        g.hire(role).unwrap();
    }
    g.team[3].level = 2;
    g
}

fn project(kind: usize, recipe: usize) -> Plan {
    Plan {
        kind,
        recipe,
        curated: true,
        ..Default::default()
    }
}

fn complete(mut g: Game, p: Plan) -> Run {
    let start = g.day;
    let cash = g.cash;
    let days = g.estimate(p);
    g.start(p).unwrap();
    for _ in 0..200 {
        let r = g.run.as_ref().unwrap();
        if r.post_review {
            g.post_train(false).unwrap();
        } else if r.decision {
            g.review(!matches!(p.kind, 11 | 13) || r.round != 1)
                .unwrap();
        } else if r.phase() == 6 {
            if r.audit_required() {
                assert!(!g.can_host(r));
                g.audit().unwrap();
                let auditing = g.run.as_ref().unwrap();
                let original = Run {
                    plan: Plan { recipe: 0, ..p },
                    ..auditing.clone()
                };
                assert_eq!(auditing.phase(), 5);
                assert_eq!(auditing.work(), original.work());
                assert_eq!(auditing.phase_note(), original.phase_note());
            } else {
                assert_eq!(g.day - start, days, "{p:?}");
                assert_eq!(cash - g.cash, r.spent + days * g.expenses());
                return g.run.take().unwrap();
            }
        } else {
            g.tick();
        }
    }
    panic!("Run stalled for {p:?}");
}

#[test]
fn foundations_stay_simple_and_old_plans_keep_their_price() {
    let g = lab();
    for (position, kind) in ORDER.into_iter().enumerate() {
        let prior = serde_json::json!({"kind": kind, "curated": true, "deep": false});
        let p: Plan = serde_json::from_value(prior).unwrap();
        assert_eq!(p.recipe, 0);
        assert_eq!(p.recipes().len(), if position < 6 { 1 } else { 3 });
        for arch in 0..p.architectures().len() {
            let old = Plan { arch, ..p };
            let price = i64::from(BRIEFS[kind].budget) * 145 * i64::from(old.design().budget);
            assert_eq!(i64::from(old.cost()), price / 10_000);
            let baseline = complete(g.clone(), old);
            for recipe in 1..p.recipes().len() {
                let run = complete(g.clone(), Plan { recipe, ..old });
                assert_eq!(run.load(), baseline.load());
                assert_eq!(run.audit, baseline.audit);
                assert_eq!(run.revisions.len(), baseline.revisions.len());
                assert_eq!(run.spent - run.plan.cost(), baseline.spent - old.cost());
            }
        }
    }
}

#[test]
fn stale_recipe_is_safe_to_preview_and_cannot_start_or_charge() {
    let mut g = lab();
    for (kind, recipe) in [(0, 1), (15, 2), (5, 3), (13, usize::MAX)] {
        let p = project(kind, recipe);
        let base = project(kind, 0);
        assert_eq!(p.cost(), base.cost());
        assert_eq!(g.estimate(p), g.estimate(base));
        let cash = g.cash;
        assert!(g.start(p).is_err());
        assert_eq!(g.cash, cash);
        assert!(g.run.is_none());
    }
}

#[test]
fn lora_saves_time_on_adaptation_without_changing_pretraining_or_student_size() {
    let mut g = lab();
    g.rigs = vec![2, 2];
    g.tech[5] = false;
    let full = project(5, 0);
    let lora = project(5, 1);
    assert_eq!(lora.cost(), full.cost() * 9 / 10);
    assert_eq!(g.quality(lora), g.quality(full) - 3);
    assert_eq!(g.assurance(lora), g.assurance(full));
    assert!(g.estimate(lora) < g.estimate(full));
    assert_eq!(lora.load(true), full.load(true));
    assert!(lora.load(true) < lora.load(false));
    g.start(lora).unwrap();
    while !g.paused() {
        g.tick();
    }
    let json = serde_json::to_string(&g).unwrap();
    let mut restored: Game = serde_json::from_str(&json).unwrap();
    let r = restored.run.as_ref().unwrap();
    assert_eq!(r.plan.recipe, 1);
    assert!(r.post_review);
    let score = r.score();
    restored.post_train(true).unwrap();
    let mut adapter = restored.run.unwrap();
    assert_eq!(adapter.score(), score - 3);
    assert_eq!(adapter.load(), lora.load(true));
    for stage in 0..adapter.brief().phases.len() {
        adapter.stage = stage;
        let dense = Run {
            plan: full,
            ..adapter.clone()
        };
        if adapter.phase() == 3 {
            assert_eq!(adapter.work(), dense.work() * 0.45);
            assert!(adapter.phase_note().contains("LoRA"));
        } else {
            assert_eq!(adapter.work(), dense.work());
            assert_eq!(adapter.phase_note(), dense.phase_note());
        }
    }
}

#[test]
fn task_feedback_spends_time_where_the_evidence_comes_from() {
    let g = lab();
    for (kind, phase, pct, score) in [
        (14, 3, 130, 3),
        (16, 3, 140, 4),
        (4, 4, 150, 3),
        (5, 4, 135, 4),
        (6, 4, 150, 3),
        (17, 4, 150, 3),
    ] {
        let p = project(kind, 2);
        let base = project(kind, 0);
        assert!(p.cost() > base.cost());
        assert_eq!(g.quality(p), g.quality(base) + score);
        let mut r = complete(g.clone(), p);
        r.stage = r.brief().phases.iter().position(|&id| id == phase).unwrap();
        let normal = Run {
            plan: base,
            ..r.clone()
        };
        assert_eq!(r.work(), normal.work() * (pct as f32 / 100.));
        assert_ne!(r.phase_note(), normal.phase_note());
    }
}

#[test]
fn a_lean_budget_can_pay_for_adaptation_only() {
    let mut g = lab();
    let lora = project(16, 1);
    let full = project(16, 0);
    assert_eq!(lora.cost(), full.cost() * 78 / 100);
    g.cash = lora.cost();
    assert!(g.start(full).is_err());
    assert!(g.runway_warning(full).unwrap().contains("setup"));
    let quote = g.forecast(lora);
    assert!(quote.checks > 0);
    let shortfall = quote.checks + quote.bills;
    assert_eq!(quote.cash_gap(&g), shortfall);
    let warning = g.runway_warning(lora).unwrap();
    assert!(warning.contains("reviews") && warning.contains(&format!("${shortfall}")));
    g.start(lora).unwrap();
    assert_eq!(g.cash, 0);
}

#[test]
fn a_small_transfer_job_can_pass_using_a_founder_and_one_data_scientist() {
    let mut g = lab();
    g.office = 0;
    g.team.truncate(2);
    g.rigs = vec![1, 1];
    g.tech[5] = false;
    for kind in [14, 16] {
        let lora = project(kind, 1);
        let full = project(kind, 0);
        assert_eq!(g.quality(lora), g.quality(full) - 2);
        assert!(g.estimate(lora) < g.estimate(full));
        let run = complete(g.clone(), lora);
        assert!(run.passed());
        if kind == 14 {
            assert_eq!((full.cost(), lora.cost()), (2_465, 1_922));
            assert_eq!((g.estimate(full), g.estimate(lora)), (14, 12));
            assert_eq!(
                (g.quality(full), g.quality(lora), run.score()),
                (76, 74, 80)
            );
        }
    }
}

#[test]
fn different_review_teams_can_close_different_gaps_without_skipping_the_audit() {
    // The joint policy scores well but leaves the reviewers short on evidence.
    // This repeat client supplies a reference procedure. Its next service
    // contract falls beyond the study, keeping the cash comparison isolated.
    let mut g = lab();
    g.won = true;
    g.deadline = 1000;
    for (person, level) in g.team.iter_mut().zip([4, 3, 3, 2, 3, 3, 3, 2]) {
        person.level = level;
    }
    let p = Plan {
        deep: true,
        arch: 2,
        ..project(13, 0)
    };
    let full = complete(g.clone(), p);
    let checks = complete(g.clone(), Plan { recipe: 2, ..p });
    assert!(full.score() >= full.brief().target && full.assurance < full.brief().safety);
    assert!(!full.passed() && checks.passed());
    assert_eq!(full.revisions.len(), 3);
    assert!(checks.audit && full.audit);
    assert!(checks.spent > full.spent);

    // This team has strong evidence but needs better answers.
    for (person, level) in g.team.iter_mut().zip([2, 3, 3, 3, 3, 3, 3, 3]) {
        person.level = level;
    }
    let p = Plan { arch: 0, ..p };
    let full = complete(g.clone(), p);
    let pairs = complete(g.clone(), Plan { recipe: 1, ..p });
    assert!(full.score() < full.brief().target && full.assurance >= full.brief().safety);
    assert!(!full.passed() && pairs.passed());
    assert_eq!(pairs.revisions.len(), 3);
    assert!(pairs.audit);
    assert!(pairs.revisions[0].1 < full.revisions[0].1);
}
