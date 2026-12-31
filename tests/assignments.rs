use frontier_lab::{
    assignments::{BENEFIT_DAYS, project},
    catalog::BRIEFS,
    sim::{Game, Plan},
};

fn lab() -> Game {
    let mut g = Game {
        cash: 500_000,
        office: 2,
        rigs: vec![3],
        next_event: 9_999,
        ..Game::default()
    };
    for role in [1, 2, 3, 4, 1] {
        g.hire(role).unwrap();
    }
    for i in [0, 1, 8] {
        g.shipped[i] = 1;
        g.best[i] = BRIEFS[i].target;
    }
    g
}
fn wait(g: &mut Game, days: i32) {
    for _ in 0..days {
        assert!(!g.paused());
        g.tick();
        assert!(g.assignments_valid());
    }
}
fn complete(g: &mut Game, i: usize) {
    let role = g.team[i].role;
    g.assign(i).unwrap();
    wait(g, g.assignment_duration(i));
    assert!(g.assignments.active.is_none());
    assert_eq!(g.benefit_days(role), BENEFIT_DAYS);
}

#[test]
fn only_one_specialist_can_leave_for_a_project_and_cancellation_spends_the_fee() {
    let mut g = lab();
    let initial = g.cash;
    let science = g.science;
    assert!(g.assign(0).is_err() && g.assign(99).is_err());
    g.best[8] = 0;
    g.shipped[0] = 17;
    assert!(g.assign(1).is_err());
    g.best[8] = 80;
    let cost = g.assignment_cost();
    g.cash = cost - 1;
    assert!(g.assign(1).is_err());
    g.cash = initial;
    let payroll = g.payroll();
    g.assign(1).unwrap();
    assert_eq!(g.assignment_days(1), 6);
    assert_eq!(g.payroll(), payroll);
    assert_eq!(g.skill(1), 1);
    assert!(g.assign(2).is_err());
    assert!(g.teach(1).is_err());
    assert!(g.dismiss(1).is_err());
    g.cancel_assignment().unwrap();
    assert!(g.cancel_assignment().is_err());
    assert_eq!(g.skill(1), 2);
    assert_eq!(g.cash, initial - cost);
    assert_eq!(g.science, science);
    assert_eq!(g.benefit_days(1), 0);
    g.teach(1).unwrap();
    assert!(g.assign(1).is_err());
}

#[test]
fn assignment_timers_follow_the_person_when_desks_change_and_on_reload() {
    let mut g = lab();
    g.team[4].level = 4;
    g.assign(4).unwrap();
    g.dismiss(1).unwrap();
    assert_eq!(g.assignment_days(3), 3);
    assert_eq!(g.skill(4), 0);
    g.event = Some(4);
    g.tick();
    assert_eq!(g.assignment_days(3), 3);
    g.resolve(false).unwrap();
    wait(&mut g, 1);
    let mut saved: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
    assert_eq!(saved.assignment_days(3), 2);
    wait(&mut saved, 2);
    assert_eq!(saved.benefit_days(4), 20);
    assert_eq!(saved.skill(4), 4);
}

#[test]
fn practice_matches_days_worked_in_the_assigned_skill_across_a_reload() {
    let mut g = lab();
    complete(&mut g, 1);
    // Six days in the specialist's own field earn six days plus half.
    assert_eq!(g.team[1].experience(1).0, 9);

    for _ in 0..3 {
        g.train_skill(0, 2).unwrap();
        wait(&mut g, 5);
    }
    g.assign_skill(0, 2).unwrap();
    assert_eq!(g.assignment_days(0), 4);
    wait(&mut g, 2);
    let mut saved: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
    wait(&mut saved, 2);
    assert_eq!(saved.team[0].experience(0).0, 4);
    assert_eq!(saved.team[0].experience(2).0, 2);
}

#[test]
fn data_and_safety_approvals_apply_at_start_and_expire_independently() {
    let mut g = lab();
    let p = Plan {
        curated: true,
        ..Plan::default()
    };
    let score = g.quality(p);
    let raw = g.quality(Plan::default());
    let confidence = g.assurance(p);
    complete(&mut g, 1);
    assert_eq!(g.quality(p), score + 3);
    assert_eq!(g.quality(Plan::default()), raw);
    assert!(g.assign(5).is_err());
    complete(&mut g, 3);
    assert_eq!(g.benefit_days(1), 14);
    assert_eq!(g.assurance(p), confidence + 4);
    wait(&mut g, 13);
    g.start(p).unwrap();
    wait(&mut g, 1);
    assert_eq!(g.run.as_ref().unwrap().score(), score + 3);
    assert_eq!(g.idle_staff(), 0);
    let mut future = g.clone();
    future.run = None;
    assert_eq!(future.quality(p), score);
    assert_eq!(g.benefit_days(3), 6);
}

#[test]
fn time_limited_speedups_affect_the_relevant_phases_and_local_machines_only() {
    let mut g = lab();
    let reference = g.clone();
    complete(&mut g, 2);
    complete(&mut g, 3);
    complete(&mut g, 4);
    let local = g.capacity();
    assert_eq!(local, 41);
    g.lease(1).unwrap();
    assert_eq!(g.capacity(), local + g.cloud());
    g.lease(0).unwrap();
    g.start(Plan::default()).unwrap();
    let mut r = g.run.as_ref().unwrap().clone();
    assert_eq!(g.pace(&r), reference.pace(&r));
    r.stage = 1;
    let mut plain = g.clone();
    plain.assignments = Default::default();
    let expected = plain.pace(&r) * 1.25 * (41.0_f32 / 34.0).powf(0.92);
    assert!((g.pace(&r) - expected).abs() < 0.0001);
    r.stage = 2;
    assert_eq!(g.pace(&r), reference.pace(&r) * 1.25);
}

#[test]
fn a_completed_drill_can_prevent_a_forecast_cooling_outage() {
    let mut g = lab();
    g.pending_event = Some(0);
    g.next_event = g.day + g.assignment_duration(4);
    let mut unprepared = g.clone();
    complete(&mut g, 4);
    wait(&mut unprepared, 6);
    assert_eq!(unprepared.event, Some(0));
    assert!(g.event.is_none());
    assert!(g.log[0].contains("averted"));
}

#[test]
fn course_duration_is_fixed_on_enrollment_and_legacy_saves_are_supported() {
    let mut g = lab();
    g.teach(1).unwrap();
    g.construct(0).unwrap();
    g.teach(2).unwrap();
    wait(&mut g, 2);
    g.dismantle(0).unwrap();
    assert_eq!(g.course_length(1), 5);
    assert_eq!(g.course_length(2), 3);
    wait(&mut g, 1);
    assert_eq!(g.team[2].level, 2);
    assert!(g.dismiss(1).is_err());
    wait(&mut g, 2);
    g.dismiss(1).unwrap();
    assert!(g.assignments_valid());
    let mut state = serde_json::to_value(&g).unwrap();
    state.as_object_mut().unwrap().remove("assignments");
    let restored: Game = serde_json::from_value(state).unwrap();
    assert!(restored.assignments_valid());
}

#[test]
fn invalid_saved_assignments_are_detected() {
    let mut g = lab();
    g.assign(2).unwrap();
    let state = serde_json::to_value(&g).unwrap();
    for path in [
        "/assignments/active/role",
        "/assignments/active/person",
        "/assignments/active/days",
        "/assignments/benefits/1",
        "/assignments/courses/2",
    ] {
        let mut bad = state.clone();
        *bad.pointer_mut(path).unwrap() = 100.into();
        let invalid: Game = serde_json::from_value(bad).unwrap();
        assert!(!invalid.assignments_valid());
    }
    assert!(project(0).is_none());
    assert!(project(99).is_none());
}

#[test]
fn cross_training_allows_a_full_lab_to_cover_missing_specialists() {
    let mut g = lab();
    // Only engineers on staff. Train the founder in Data before the audit.
    g.team.retain(|p| matches!(p.role, 0 | 2 | 4));
    while g.team.len() < 8 {
        g.hire(2).unwrap();
    }
    assert!(g.assign_skill(0, 0).is_err());
    assert!(g.assign_skill(0, usize::MAX).is_err());
    assert!(g.assign_skill(99, 1).is_err());
    while g.team[0].rank(1) < 3 {
        assert!(g.assign_skill(0, 1).is_err());
        g.train_skill(0, 1).unwrap();
        let days = g.course_length(0);
        wait(&mut g, days);
    }
    g.assign_skill(0, 1).unwrap();
    assert_eq!(g.assignment_days(0), 4);
    assert!(g.assignments_valid());
    let mut restored: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
    assert!(restored.train_skill(0, 2).is_err());
    assert!(restored.assign_skill(1, 2).is_err());
    wait(&mut restored, 4);
    assert_eq!(restored.benefit_days(1), BENEFIT_DAYS);
    assert_eq!(restored.assignment_days(0), 0);
}
