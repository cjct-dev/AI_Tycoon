//! Compare minimum starting cash with actual post-campaign service settlements.
mod endpoints;
use frontier_lab::{
    catalog::{BRIEFS, TECH},
    sim::{Game, Plan},
};

fn campus() -> Game {
    let mut lab = Game {
        won: true,
        day: 1059,
        deadline: 1060,
        next_event: 100_000,
        office: 2,
        debt: 350_000,
        cash: 100_000,
        rep: 75,
        rigs: vec![6, 6],
        tech: [true; TECH.len()],
        best: [99; BRIEFS.len()],
        cleared: [true; BRIEFS.len()],
        ..Default::default()
    };
    lab.migrate_machines();
    for role in [1, 2, 3, 4, 1, 3, 2] {
        lab.hire(role).unwrap();
    }
    lab.apis.push(endpoints::standard(5, 93));
    lab
}

fn inbox() -> Plan {
    Plan {
        curated: true,
        ..Default::default()
    }
}

fn play(mut lab: Game, plan: Plan, cash: i64) -> Game {
    lab.cash = cash.try_into().unwrap();
    lab.start(plan).unwrap();
    for _ in 0..200 {
        let run = lab.run.as_ref().unwrap();
        if lab.cash < 0 || run.phase() == 6 {
            return lab;
        }
        if run.post_review {
            lab.post_train(false).unwrap();
        } else if run.decision {
            lab.review(true).unwrap();
        } else {
            assert!(!lab.paused());
            lab.tick();
        }
    }
    panic!("Project stalled");
}

#[test]
fn a_missed_deadline_prices_the_cash_cap_and_reduced_api_rates() {
    let mut lab = campus();
    let before = serde_json::to_vec(&lab).unwrap();
    let quote = lab.forecast(inbox());
    assert_eq!(before, serde_json::to_vec(&lab).unwrap());
    let finished = play(lab.clone(), inbox(), quote.reserve);
    assert_eq!(finished.day, lab.day + quote.days);
    assert_eq!((finished.cycle, finished.rep), (1, 60));
    assert_eq!(finished.cash, 0);
    assert!(play(lab.clone(), inbox(), quote.reserve - 1).cash < 0);
    lab.cash = 0;
    assert_eq!(lab.forecast(inbox()).reserve, quote.reserve);
}

#[test]
fn last_qualifying_day_can_pay_the_bill_on_settlement_day() {
    let mut lab = campus();
    lab.apis[0].age = 59;
    lab.reliable_days = lab.challenge().2 - 1;
    let quote = lab.forecast(inbox());
    assert_eq!(quote.reserve, i64::from(quote.setup));
    let finished = play(lab, inbox(), quote.reserve);
    assert_eq!((finished.wins, finished.rep), (1, 85));
    assert!(finished.cash > 0);
}

#[test]
fn a_secured_award_cannot_fund_an_earlier_day_without_service_income() {
    let mut lab = campus();
    lab.apis.clear();
    lab.reliable_days = lab.challenge().2;
    lab.deadline = lab.day + 2;
    let quote = lab.forecast(inbox());
    assert_eq!(quote.reserve, i64::from(quote.setup + lab.expenses()));
    assert_eq!(play(lab.clone(), inbox(), quote.reserve).wins, 1);
    assert!(play(lab, inbox(), quote.reserve - 1).cash < 0);
}

#[test]
fn draft_fitting_can_cost_the_final_qualifying_day() {
    let mut lab = campus();
    lab.rigs = vec![2];
    lab.migrate_machines();
    lab.priority = true;
    lab.deadline = lab.day + 3;
    lab.reliable_days = lab.challenge().2 - 3;
    assert!(lab.contract_ready());
    let quote = lab.forecast(inbox());
    assert_eq!(quote.short_days, 1);
    let finished = play(lab, inbox(), quote.reserve);
    assert_eq!((finished.wins, finished.cash), (0, 0));
}

#[test]
fn a_long_fit_without_sales_can_cross_multiple_deadlines() {
    let mut lab = campus();
    lab.rigs = vec![2];
    lab.migrate_machines();
    lab.apis[0].price = 0;
    lab.apis[0].age = 180;
    assert_eq!(lab.income(), 0);
    let plan = Plan {
        kind: 4,
        deep: true,
        ..inbox()
    };
    let quote = lab.forecast(plan);
    let finished = play(lab.clone(), plan, quote.reserve);
    assert!(finished.cycle >= 2);
    assert_eq!(finished.cash, 0);
    assert!(play(lab, plan, quote.reserve - 1).cash < 0);
}
