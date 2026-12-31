//! Compare projected scores and deployment days to every review branch.
//! Keep incidents and staff changes out of this fixture.
use super::late_lab;
use frontier_lab::sim::{Game, Plan};

fn advance(g: &mut Game) {
    for _ in 0..100 {
        if g.paused() {
            break;
        }
        g.tick();
    }
    assert!(
        g.run.as_ref().unwrap().awaiting_input(),
        "Expected a project decision"
    );
}

fn review_tree(mut g: Game, target: i32, checked: &mut usize) -> Option<i32> {
    advance(&mut g);
    let r = g.run.as_ref().unwrap();
    if r.decision {
        let expected = g.review_for_score(target).unwrap();
        let actual = [false, true].map(|fund| {
            let mut branch = g.clone();
            branch.review(fund).unwrap();
            review_tree(branch, target, checked)
        });
        assert_eq!(
            expected,
            actual.map(|day| day.is_some()),
            "{:?} target {target}",
            r.plan
        );
        *checked += 1;
        return actual.into_iter().flatten().min();
    }
    if r.passed() && r.score() >= target {
        return Some(g.day);
    }
    if r.needs_or_benefits_from_audit() && g.tech[7] {
        g.audit().unwrap();
        return review_tree(g, target, checked);
    }
    None
}

#[test]
fn service_forecasts_match_all_client_variants_and_review_paths() {
    let mut g = late_lab();
    g.won = true;
    g.apis.clear();
    g.next_event = 10_000;
    g.deadline = g.day + 60;
    let (mut plans, mut checkpoints, mut reviews) = (0, 0, 0);
    // The ordering and the brief chosen by each client repeat after 12 seasons.
    for cycle in 0..144 {
        g.cycle = cycle;
        g.wins = cycle;
        let mut plan = Plan {
            kind: g.goal(),
            ..Plan::default()
        };
        for arch in 0..plan.architectures().len() {
            plan.arch = arch;
            let targets = g.contract_targets(plan).unwrap();
            for (curated, deep) in [(false, false), (false, true), (true, false), (true, true)] {
                plan.curated = curated;
                plan.deep = deep;
                for recipe in 0..plan.recipes().len() {
                    plan.recipe = recipe;
                    let paths = g.planned_service_options(plan, targets);
                    let estimate = g.earliest_service(plan, targets);
                    let mut dates = [None; 2];
                    let mut lab = g.clone();
                    lab.start(plan).unwrap();
                    plans += 1;
                    advance(&mut lab);
                    if lab.run.as_ref().unwrap().post_review {
                        assert_eq!(lab.checkpoint_outcomes(Some(targets)), Some(paths));
                        checkpoints += 1;
                        for student in [false, true] {
                            let mut branch = lab.clone();
                            branch.post_train(student).unwrap();
                            dates[student as usize] = targets
                                .for_model(student)
                                .and_then(|q| review_tree(branch, q, &mut reviews));
                        }
                    } else {
                        dates[0] = targets.full.and_then(|q| review_tree(lab, q, &mut reviews));
                    }
                    assert_eq!(
                        paths,
                        dates.map(|day| day.is_some()),
                        "Term {cycle}, {plan:?}"
                    );
                    assert_eq!(
                        estimate.map(|e| e.day),
                        dates.into_iter().flatten().min(),
                        "Term {cycle}, {plan:?}"
                    );
                    if let Some(e) = estimate {
                        assert_eq!(Some(e.day), dates[e.student as usize]);
                    }
                }
            }
        }
    }
    println!("Verified {plans} plans, {checkpoints} distillation choices and {reviews} reviews.");
}

#[test]
fn a_student_that_needs_an_extra_audit_can_miss_the_launch_window() {
    let mut g = late_lab();
    g.won = true;
    g.apis.clear();
    g.next_event = 10_000;
    g.deadline = g.day + 49;
    g.cycle = 18;
    g.wins = 12;
    let p = Plan {
        kind: 9,
        curated: true,
        recipe: 2,
        ..Default::default()
    };
    let t = g.contract_targets(p).unwrap();
    let longer = Plan { deep: true, ..p };
    assert_eq!(g.forecast(p).days, g.forecast(longer).days);
    let audited = g.earliest_service(p, t).unwrap();
    let earlier = g.earliest_service(longer, t).unwrap();
    assert!(audited.student && audited.audit);
    assert!(earlier.student && !earlier.audit);
    let last = g.deadline - g.challenge().2;
    assert_eq!((audited.day - g.day, earlier.day - g.day), (21, 17));
    assert!(audited.day > last);
    assert_eq!(earlier.day, last);
    g.start(p).unwrap();
    advance(&mut g);
    g.post_train(true).unwrap();
    advance(&mut g);
    let qualified = g.review_for_score(t.student.unwrap()).unwrap();
    assert_eq!(g.review_outcomes(), Some([true, true]));
    assert_eq!(qualified, [false, true]);
}
