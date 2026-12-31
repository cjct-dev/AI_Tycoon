use super::*;

#[test]
fn a_pilot_proposal_survives_borrowing_and_other_experiments() {
    let mut a = App::new(crate::tests::program_lab(10));
    let mut c = Canvas::new(W, H);
    a.act(Repeat(5));
    a.act(Pilot(Open(10)));
    a.act(Pilot(Propose(2)));
    a.act(Pilot(Seat(a.bench.staff.trailing_zeros() as usize)));
    let staff = a.bench.staff;
    assert_eq!(staff.count_ones(), 1);
    a.g.cash = 1;
    a.draw(&mut c, 0.);
    assert!(a.buttons.iter().any(|b| b.1 == Show(Ledger)));
    a.act(Show(Ledger));
    a.draw(&mut c, 0.);
    let q = a.g.pilot_quote(10, staff, 2).unwrap();
    let text = c
        .labels
        .iter()
        .map(|(_, s)| s.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    assert!(text.contains(&format!("Research agent pilot {}", money(q.cost))));
    assert!(text.contains(&format!("Proposed pilot ({}d)", q.days)));
    assert!(!text.contains("Full run needs"));
    a.act(Loan);
    a.act(Show(History(0)));
    a.key(27);
    assert_eq!(a.page, Ledger);
    a.key(27);
    assert_eq!(a.page, Experiments);
    assert!(a.g.debt > 0);
    assert_eq!((a.bench.method, a.bench.staff), (2, staff));

    a.key(27);
    assert_eq!(a.plan.kind, 5);
    a.act(Show(Ledger));
    a.draw(&mut c, 0.);
    assert!(c.labels.iter().any(|(_, s)| s.contains("Full run needs")));
    a.key(27);
    a.act(Pilot(Open(13)));
    a.act(Pilot(Propose(1)));
    a.act(Pilot(Open(10)));
    assert_eq!((a.bench.method, a.bench.staff), (2, staff));
    a.act(Pilot(Launch));
    let live = a.g.development.active.unwrap();
    assert_eq!(
        (live.result.kind, live.result.method, live.staff),
        (10, 2, staff)
    );
}

#[test]
fn a_proposed_pilot_keeps_other_runs_review_fees_in_the_ledger() {
    let mut lab = crate::tests::program_lab(10);
    lab.selection = Some(1 << lab.idle_staff().trailing_zeros());
    lab.start(TrainingPlan::default()).unwrap();
    let checks = lab.run.as_ref().unwrap().checks_left();
    assert!(checks > 0);
    let mut a = App::new(lab);
    let mut c = Canvas::new(W, H);
    a.act(Pilot(Open(10)));
    let q = a.g.pilot_quote(10, a.bench.staff, a.bench.method).unwrap();
    a.g.cash = q.cost - 1;
    a.act(Show(Ledger));
    a.draw(&mut c, 0.);
    let expected = format!("Cash left {}", money(-1 - checks));
    assert!(c.labels.iter().any(
        |(_, s)| s.contains(&expected) && s.contains(&format!("All checks {}", money(checks)))
    ));
}

#[test]
fn reopening_a_pilot_never_silently_replaces_a_busy_specialist() {
    let mut a = App::new(crate::tests::program_lab(10));
    a.act(Pilot(Open(10)));
    a.act(Pilot(Propose(2)));
    let staff = a.bench.staff;
    a.act(Show(Home));
    let away = staff.trailing_zeros() as usize;
    a.g.team.iter_mut().find(|p| p.name == away).unwrap().course = 1;
    a.act(Pilot(Open(10)));
    assert_eq!(a.bench.method, 2);
    assert_eq!(a.bench.staff, staff & !(1 << away));
    assert!(a.toast.contains("unavailable"));
}

#[test]
fn a_background_pilot_does_not_replace_another_brief_or_borrow_its_team() {
    for incident in [false, true] {
        let mut a = App::new(crate::tests::program_lab(10));
        a.act(Repeat(10));
        a.act(Architecture(2));
        a.act(Method(1));
        let pilot_plan = a.plan;
        a.act(Pilot(Open(10)));
        a.act(Pilot(Propose(1)));
        a.act(Pilot(Launch));
        a.act(Repeat(5));
        a.act(Architecture(1));
        a.act(Method(2));
        a.act(Deep(true));
        let draft = a.plan;
        let crew = a.g.idle_staff();
        let crew = crew & (crew - 1);
        a.act(Show(Crew(None)));
        a.act(ChooseTeam(crew));
        a.act(UseTeam);
        a.act(Show(Home));
        a.act(Pilot(Open(10)));
        assert_eq!(a.bench.plan, pilot_plan);
        assert_eq!(a.plan, draft);
        a.g.development.active.as_mut().unwrap().left = 1;
        if incident {
            a.g.next_event = a.g.day + 1;
            a.g.pending_event = Some(3);
        }
        a.act(Pilot(Advance));
        if incident {
            assert_eq!(a.page, Incident);
            a.act(Resolve(false));
        }
        if a.page == PayReview {
            a.act(KeepAll);
        }
        assert_eq!(a.page, Experiments);
        assert_eq!(a.bench.plan, pilot_plan);
        assert_eq!(a.bench.method, pilot_plan.arch);
        assert_eq!(a.bench.staff, a.g.pilot_team(10));
        a.act(Show(Guide));
        assert_eq!(a.lesson.topic, crate::lesson::Topic::Agents);
        a.key(27);
        a.act(Show(Assistants));
        let mut c = Canvas::new(W, H);
        a.draw(&mut c, 0.);
        assert!(
            c.labels
                .iter()
                .any(|(_, s)| s.contains("Forecast for Research agent"))
        );
        a.key(27);
        a.key(27);
        assert_eq!((a.page, a.plan, a.chapter), (Projects, draft, chapter(5)));
        assert_eq!(a.g.planning_team(), crew);

        crate::tests::prove_design(&mut a.g, 10, 1);
        a.bench.ready = Some(10);
        a.act(Pilot(Open(10)));
        assert_eq!(a.plan, draft);
        if incident {
            a.act(Era(origins::Command::Project(10)));
            a.act(Repeat(10));
        } else {
            a.act(Pilot(Plan));
        }
        assert_eq!((a.page, a.plan.kind, a.plan.arch), (Projects, 10, 1));
        assert_eq!(a.plan.recipe, pilot_plan.recipe);
        assert_eq!(a.g.planning_team(), a.g.idle_staff());
    }
}

#[test]
fn reopening_a_notebook_never_changes_the_draft() {
    let mut a = App::new(crate::tests::late_lab());
    a.act(Repeat(13));
    assert_eq!(a.plan.arch, 1);
    a.act(Architecture(2));
    a.act(Method(1));
    let draft = a.plan;
    assert_eq!(draft.arch, 2);
    a.act(Pilot(Open(13)));
    a.act(Show(Assistants));
    a.key(27);
    assert_eq!(a.page, Experiments);
    a.act(Pilot(Plan));
    assert_eq!(a.page, Projects);
    assert_eq!(a.plan, draft);

    a.act(Pilot(Open(13)));
    a.act(Era(origins::Command::Project(13)));
    assert_eq!(a.page, Origins);
    a.act(Repeat(13));
    assert_eq!(a.plan, draft);
    a.act(Show(Roadmap));
    a.act(Repeat(13));
    assert_eq!(a.plan, draft);
    a.act(Select(10));
    assert_eq!(a.plan.recipe, 0);
}

#[test]
fn a_long_notebook_keeps_the_first_result_and_prior_selections() {
    let mut lab = crate::tests::late_lab();
    lab.development = Default::default();
    lab.seed = 6;
    lab.best[12] = 0;
    lab.apis.clear();
    lab.next_event = 9999;
    lab.cash = 10_000_000;
    let mut a = App::new(lab);
    let mut c = Canvas::new(W, H);
    a.act(Pilot(Open(12)));
    for method in [2, 2, 1, 2, 0, 1, 1] {
        let team = a.g.pilot_team(12);
        a.g.start_pilot(12, team, method).unwrap();
        while a.g.development.active.is_some() {
            assert!(!a.g.paused());
            a.g.tick();
        }
        if a.g.pay_due().is_some() {
            a.g.match_all_offers().unwrap();
        }
    }
    assert!(a.g.needs_program(12));
    a.act(Pilot(Open(12)));
    a.act(Pilot(Propose(2)));
    let team = a.bench.staff;
    a.act(Pilot(Notebook(6)));
    a.draw(&mut c, 0.);
    assert!(a.buttons.iter().any(|b| b.1 == Pilot(Notebook(5))));
    a.act(Pilot(Notebook(5)));
    a.draw(&mut c, 0.);
    assert!(a.buttons.iter().any(|b| b.1 == Pilot(Notebook(0))));
    assert!(a.buttons.iter().any(|b| b.1 == Pilot(Notebook(6))));
    a.act(Pilot(Continue));
    assert_eq!(
        (a.bench.staff, a.bench.method, a.bench.review),
        (team, 2, None)
    );
}

#[test]
fn a_pilot_can_be_affordable_today_and_run_out_of_cash_tomorrow() {
    let mut a = App::new(crate::tests::program_lab(10));
    a.g.apis.clear();
    a.act(Pilot(Open(10)));
    let mut c = Canvas::new(W, H);
    let q = a.g.pilot_quote(10, a.bench.staff, a.bench.method).unwrap();
    a.g.cash = q.cost;
    a.draw(&mut c, 0.);
    assert!(c.labels.iter().any(|(_, s)| s.contains("Cash runs out")));
    assert!(a.buttons.iter().any(|b| b.1 == Pilot(Launch)));
    a.g.cash += 1_000_000;
    a.draw(&mut c, 0.);
    assert!(c.labels.iter().any(|(_, s)| s.contains("minimum cash")));
    a.act(Show(Assistants));
    a.draw(&mut c, 0.);
    for label in [
        "Baseline",
        "Save ",
        "fee (+6%)",
        "fee (+14%)",
        "12d practice",
        "11d practice",
    ] {
        assert!(c.labels.iter().any(|(_, s)| s.contains(label)), "{label}");
    }
}

#[test]
fn hovering_a_different_test_labels_the_preview_and_keeps_the_launch_quote() {
    let mut app = App::new(crate::tests::program_lab(10));
    let mut canvas = Canvas::new(W, H);
    app.act(Pilot(Open(10)));
    app.act(Pilot(Propose(0)));
    let selected = app.g.pilot_quote(10, app.bench.staff, 0).unwrap();
    app.mouse = (596, 346);
    app.draw(&mut canvas, 0.);
    assert_eq!(app.hot, Some(Pilot(Propose(1))));
    assert_eq!(app.bench.method, 0);
    let shows = |c: &Canvas, line: &str| c.labels.iter().any(|(_, s)| s == line);
    assert!(shows(&canvas, "Preview only. Click the test to select it."));
    assert!(shows(
        &canvas,
        &format!(
            "Run pilot   /   {}   /   {}d",
            money(selected.cost),
            selected.days
        )
    ));
    app.act(Pilot(Propose(1)));
    canvas.labels.clear();
    app.draw(&mut canvas, 0.);
    assert!(canvas.labels.iter().all(|(_, s)| !s.starts_with("Preview")));
    app.act(Pilot(Launch));
    assert_eq!(app.g.development.active.unwrap().result.method, 1);
}

#[test]
fn the_two_scaling_pilots_open_the_same_dense_budget_without_changing_a_bid() {
    use origins::Command as History;
    for kind in [4, 7] {
        let mut a = App::new(crate::tests::program_lab(kind));
        let mut c = Canvas::new(W, H);
        if kind == 4 {
            a.g.start_pilot(4, a.g.pilot_team(4), 0).unwrap();
            while a.g.development.active.is_some() {
                assert!(!a.g.paused());
                a.g.tick();
            }
        }
        a.act(Pilot(Open(kind)));
        a.act(Pilot(Propose(2)));
        let crew = a.bench.staff;
        a.draw(&mut c, 0.);
        let exercise = Era(History::Practice(kind));
        assert!(a.buttons.iter().any(|b| b.1 == exercise));
        a.act(exercise);
        a.draw(&mut c, 0.);
        assert!(a.buttons.iter().any(|b| b.1 == Era(History::Choose(1))));
        a.act(Era(History::Choose(1)));
        a.key(27);
        assert_eq!(
            (a.page, a.bench.staff, a.bench.method),
            (Experiments, crew, 2)
        );
    }
}
