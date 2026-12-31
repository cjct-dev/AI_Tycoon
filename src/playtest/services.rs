use super::*;

fn with_service() -> Player {
    let mut p = Player::new();
    let g = &mut p.app.g;
    g.tutorial = 3;
    g.won = true;
    g.cash = 250_000;
    g.deadline = g.day + 60;
    g.next_event = g.deadline + 30;
    g.office = 2;
    g.rigs = vec![3];
    g.tech.fill(true);
    g.apis.push(frontier_lab::sim::Api {
        kind: g.challenge().0,
        score: 99,
        age: 0,
        arch: 0,
        compact: false,
        student: false,
        price: 1,
    });
    assert!(g.contract_ready());
    p
}

#[test]
fn waiting_preserves_payroll_age_and_the_contract_calendar() {
    let mut p = with_service();
    p.app.g.hire(1).unwrap();
    p.app.g.recognize();
    p.click(Show(Contract));
    let mut reference = App::new(p.app.g.clone());
    reference.speed = 1;
    for _ in 0..60 {
        reference.tick();
    }
    p.click(AwaitSettlement);
    assert_eq!(
        (p.app.g.wins, p.app.g.day, p.app.g.apis[0].age),
        (1, 61, 60)
    );
    assert_eq!(
        serde_json::to_vec(&p.app.g).unwrap(),
        serde_json::to_vec(&reference.g).unwrap()
    );
    assert_eq!(p.app.speed, 0);
    let balance = p.app.g.cash;
    p.app.act(AwaitSettlement);
    assert_eq!(p.app.g.cash, balance);
}

#[test]
fn waiting_stops_for_service_risk_and_never_decides_an_incident() {
    let mut p = with_service();
    p.app.g.apis[0].age = 59;
    p.click(Show(Contract));
    p.click(AwaitSettlement);
    assert_eq!((p.app.speed, p.app.g.day, p.app.g.reliable_days), (0, 2, 1));
    p.click(Show(Contract));
    p.app.act(AwaitSettlement);
    assert_eq!(p.app.g.day, 2);
    let mut p = with_service();
    p.app.g.next_event = 16;
    p.app.g.seed = 1;
    p.click(Show(Contract));
    p.click(AwaitSettlement);
    assert_eq!(p.app.g.day, 8);
    assert!(p.app.g.forecast_needs_attention());
    p.app.g.pending_event = Some(0);
    p.click(Show(Contract));
    p.click(AwaitSettlement);
    assert_eq!((p.app.g.day, p.app.page, p.app.speed), (16, Incident, 0));
    assert_eq!(p.app.g.event, Some(0));
}

#[test]
fn waiting_halts_before_negative_cash_and_when_a_lease_ends() {
    let mut p = with_service();
    p.app.g.apis.clear();
    p.app.g.reliable_days = p.app.g.challenge().2;
    p.app.g.cash = 4 * p.app.g.expenses();
    p.click(Show(Contract));
    p.click(AwaitSettlement);
    assert_eq!((p.app.g.day, p.app.g.cash), (5, 0));

    let mut p = with_service();
    p.app.g.lease(1).unwrap();
    p.click(Show(Contract));
    p.click(AwaitSettlement);
    assert_eq!((p.app.g.day, p.app.g.cloud()), (8, 0));
}

#[test]
fn waiting_does_not_pass_a_training_decision() {
    let mut p = with_service();
    p.app.g.start(frontier_lab::sim::Plan::default()).unwrap();
    p.app.act(Show(Contract));
    p.click(AwaitSettlement);
    assert_eq!(p.app.page, Report);
    assert!(p.app.g.run.as_ref().is_some_and(|r| r.decision));
    assert!(p.app.g.day < p.app.g.deadline);
}

#[test]
fn tuning_trials_allow_multiple_switches_and_undo_without_touching_live_settings() {
    let mut p = with_service();
    p.click(Show(Serving));
    p.click(Show(Inference(0)));
    let live = serde_json::to_vec(&p.app.g).unwrap();
    p.click(Show(TestSetup(0)));
    p.draw((-1, -1));
    assert!(p.canvas.labels.iter().any(|(_, s)| s == "Award speeds"));
    assert!(
        p.canvas
            .labels
            .iter()
            .any(|(_, s)| s.contains("Award speeds are optional"))
    );
    p.click(TrialSwitch(3)); // Paging needs a cache.
    assert!(p.app.toast.contains("cache"));
    for i in [1, 0, 2, 5] {
        p.click(TrialSwitch(i));
    }
    p.click(TrialUndo);
    assert_eq!(serde_json::to_vec(&p.app.g).unwrap(), live);
    p.click(Show(Inference(0)));
    assert_eq!(serde_json::to_vec(&p.app.g).unwrap(), live);
    p.click(Show(TestSetup(0)));
    p.click(TrialSwitch(2));
    p.app.key(27);
    assert_eq!(p.app.page, Inference(0));
    assert_eq!(serde_json::to_vec(&p.app.g).unwrap(), live);
    p.click(Show(TestSetup(0)));
    p.click(TrialSwitch(2));
    p.click(Show(TestSetup(0)));
    p.draw((-1, -1));
    assert!(!p.app.buttons.iter().any(|b| b.1 == TrialApply));
    for i in [1, 0, 2, 5, 6] {
        p.click(TrialSwitch(i));
    }
    p.click(TrialUndo);
    assert_eq!(serde_json::to_vec(&p.app.g).unwrap(), live);
    p.click(TrialApply);
    assert_eq!(p.app.page, Inference(0));
    assert!(p.app.save && p.app.g.valid_inference());
    let a = p.app.g.inference_stats(0).unwrap();
    assert_eq!((a.first_ms, a.rate, a.load), (262, 143, 8));
    assert!(p.app.g.benchmark_ready(0));
}

#[test]
fn bronze_speed_trial_returns_to_the_correct_contract_after_applying_or_discarding() {
    let mut p = with_service();
    p.app.g.cycle = 18;
    p.app.g.wins = 12;
    assert_eq!(p.app.g.challenge().0, 9);
    let a = &mut p.app.g.apis[0];
    a.kind = 9;
    a.student = true;
    assert!(!p.app.g.contract_ready());
    p.click(Show(Contract));
    p.click(Show(TestSetup(0)));
    p.click(TrialSwitch(1));
    assert!(p.canvas.labels.iter().any(|(_, s)| s == "Contract speeds"));
    assert!(p.canvas.labels.iter().any(|(_, s)| s.contains("11 CU max")));
    p.click(TrialPrice);
    p.click(TrialPrecision);
    p.click(Show(Contract));
    assert_eq!(p.app.g.inference[9], 0);
    assert_eq!(p.app.g.apis[0].price, 1);
    assert!(!p.app.g.apis[0].compact);
    p.click(Show(TestSetup(0)));
    p.click(TrialPrecision);
    p.click(TrialPrice);
    p.click(TrialUndo);
    for i in [1, 5] {
        p.click(TrialSwitch(i));
    }
    p.click(TrialApply);
    assert_eq!(p.app.page, Contract);
    assert!(p.app.g.contract_ready());
    let days = p.app.g.challenge().2;
    p.app.g.reliable_days = days - 1;
    p.click(AwaitSettlement);
    assert_eq!(p.app.g.wins, 13);
}

#[test]
fn price_and_precision_trials_respect_research_locks_and_leave_live_scores_alone() {
    let mut p = with_service();
    p.app.g.tech[6] = false;
    p.click(Show(Serving));
    p.click(Show(Inference(0)));
    p.click(Show(TestSetup(0)));
    p.click(TrialPrecision);
    assert!(p.app.toast.contains("Quantization"));
    p.draw((-1, -1));
    assert!(!p.app.buttons.iter().any(|b| b.1 == TrialApply));
    p.click(TrialPrice);
    p.click(TrialApply);
    assert_eq!(p.app.g.apis[0].price, 2);
    assert_eq!(p.app.g.apis[0].score, 99);
    p.app.g.tech[6] = true;
    p.click(Show(TestSetup(0)));
    let before = serde_json::to_vec(&p.app.g).unwrap();
    p.click(TrialPrecision);
    p.click(TrialPrice);
    p.click(TrialSwitch(1));
    p.click(TrialUndo);
    assert_eq!(serde_json::to_vec(&p.app.g).unwrap(), before);
    p.click(TrialApply);
    let api = &p.app.g.apis[0];
    assert_eq!((api.score, api.compact, api.price), (95, true, 0));
    assert_eq!(p.app.g.inference[api.kind], 0);
    p.click(Show(TestSetup(0)));
    p.click(TrialPrecision);
    p.click(TrialApply);
    assert_eq!(p.app.g.apis[0].score, 99);
}

#[test]
fn pip_checks_the_cost_of_finishing_before_suggesting_a_start() {
    let mut p = Player::new();
    p.app.g.recruit(1, 2).unwrap();
    p.app.g.buy(1, 0).unwrap();
    p.click(Tutorial(1));
    p.draw((-1, -1));
    let g = &p.app.g;
    assert!(g.cash >= p.app.plan.cost());
    assert!(g.forecast(p.app.plan).reserve > i64::from(g.cash));
    assert!(
        p.canvas
            .labels
            .iter()
            .any(|(_, text)| text.contains("may run short"))
    );
    assert!(
        !p.canvas
            .labels
            .iter()
            .any(|(_, text)| text.contains("Start the run"))
    );
}

#[test]
fn paired_contract_routes_to_the_first_service_that_needs_replacing() {
    use frontier_lab::contracts::Requirement;
    for cycle in [4, 8] {
        let mut p = with_service();
        let g = &mut p.app.g;
        g.cycle = cycle;
        let main = g.challenge().0;
        g.apis[0].kind = main;
        let Requirement::Partner(partner) = g.contract_requirement() else {
            panic!("Expected two models")
        };
        p.click(Show(Contract));
        p.click(Repeat(partner));
        assert_eq!(p.app.plan.kind, partner);
        let g = &mut p.app.g;
        g.apis.push(frontier_lab::sim::Api {
            kind: partner,
            age: 60,
            ..g.apis[0].clone()
        });
        assert_eq!(g.contract_project(), partner);
        g.apis[1].age = 0;
        g.apis[1].score = 10;
        assert_eq!(g.contract_project(), partner);
        g.apis[0].age = 60;
        assert_eq!(g.contract_project(), main);
    }
}

#[test]
fn tuning_can_repair_the_score_but_cannot_turn_back_the_clock() {
    let mut p = with_service();
    p.app.g.cycle = 22;
    p.app.g.wins = 12;
    p.app.g.rigs = vec![4];
    p.app.g.apis[0].kind = 9;
    p.app.g.toggle_compact(0).unwrap();
    assert!(p.app.g.apis[0].score < p.app.g.challenge().1);
    assert!(
        p.app
            .g
            .performance_barrier(&p.app.g.apis[0])
            .unwrap()
            .contains("current price")
    );
    p.click(Show(Contract));
    p.click(Show(TestSetup(0)));
    p.click(TrialPrecision);
    for i in [0, 2, 4, 5] {
        p.click(TrialSwitch(i));
    }
    p.click(TrialApply);
    assert!(
        p.app.g.contract_ready(),
        "{} {} {:?}",
        p.app.g.contract_status(),
        p.app.toast,
        p.app.g.apis[0]
    );
    p.app.g.deadline = p.app.g.day + p.app.g.challenge().2;
    assert!(!p.app.g.contract_out_of_time());
    p.click(Show(TestSetup(0)));
    p.app.g.deadline -= 1;
    p.draw((-1, -1));
    assert!(p.app.g.contract_out_of_time());
    assert!(
        p.canvas
            .labels
            .iter()
            .any(|(_, s)| s.contains("Too few days"))
    );
    assert!(
        !p.canvas
            .labels
            .iter()
            .any(|(_, s)| s.contains("qualifies for the contract"))
    );
    p.click(Show(Contract));
    p.click(AwaitSettlement);
    assert_eq!((p.app.g.cycle, p.app.g.wins), (23, 12));
}
