use super::*;

fn to_checkpoint(g: &mut Game) {
    for _ in 0..500 {
        if g.paused() {
            return;
        }
        g.tick();
    }
    panic!("Checkpoint never arrived");
}

fn hover(a: &mut App, c: &mut Canvas, action: Action) {
    a.mouse = (-1, -1);
    a.timer = 0.;
    a.draw(c, 0.);
    let Rect(x, y, w, h) = a.buttons.iter().find(|b| b.1 == action).unwrap().0;
    a.mouse = (x + w / 2, y + h / 2);
    a.draw(c, 0.);
    assert_eq!(a.hot, Some(action));
    for (j, (r, label)) in c.labels.iter().enumerate() {
        assert!(
            r.0 >= 0 && r.1 >= 0 && r.0 + r.2 <= W && r.1 + r.3 <= H,
            "Offscreen {label}"
        );
        for (other, prev) in &c.labels[..j] {
            let width = (r.0 + r.2).min(other.0 + other.2) - r.0.max(other.0);
            let height = (r.1 + r.3).min(other.1 + other.3) - r.1.max(other.1);
            assert!(
                width <= 1 || height <= 2,
                "Overlap between {prev:?} and {label:?}"
            );
        }
    }
}

fn visible(c: &Canvas, text: &str) -> bool {
    c.labels.iter().any(|(_, s)| s.contains(text))
}

fn inbox() -> Game {
    let mut g = Game {
        next_event: 1000,
        tutorial: 2,
        ..Game::default()
    };
    g.start(Plan {
        curated: true,
        ..Plan::default()
    })
    .unwrap();
    to_checkpoint(&mut g);
    g
}

#[test]
fn review_and_host_previews_match_actual_charges_and_daily_income() {
    let mut a = App::new(inbox());
    let mut c = Canvas::new(W, H);
    let state = serde_json::to_vec(&a.g).unwrap();
    for fund in [false, true] {
        let q = a.g.review_projection(fund).unwrap();
        hover(&mut a, &mut c, Review(fund));
        for v in [q.offer, -q.bills, -q.checks] {
            assert!(visible(&c, &money(v)));
        }
        assert!(visible(&c, &delta(q.net())));
    }
    assert_eq!(state, serde_json::to_vec(&a.g).unwrap());
    a.act(a.hot.unwrap());
    to_checkpoint(&mut a.g);
    a.act(Show(Home));
    let p = a.g.host_projection().unwrap();
    let state = serde_json::to_vec(&a.g).unwrap();
    hover(&mut a, &mut c, Ship(false));
    assert!(visible(&c, &money(p.license)));
    hover(&mut a, &mut c, Ship(true));
    assert!(visible(&c, &format!("{}/day vs license", delta(p.daily))));
    assert!(visible(&c, &money(p.upfront)));
    assert!(visible(&c, &format!("over {} days", p.term_days)));
    assert!(visible(&c, &delta(p.term_delta as i32)));
    assert_eq!(state, serde_json::to_vec(&a.g).unwrap());
    let cash = a.g.cash;
    a.act(a.hot.unwrap());
    assert_eq!(a.g.cash - cash, p.upfront);
    assert_eq!(a.g.income(), p.income);
}

#[test]
fn hosting_preview_warns_when_the_rented_gpus_go_back() {
    let mut g = inbox();
    g.review(true).unwrap();
    to_checkpoint(&mut g);
    g.release(true).unwrap();
    g.start(Plan {
        kind: 1,
        curated: true,
        ..Plan::default()
    })
    .unwrap();
    to_checkpoint(&mut g);
    g.review(true).unwrap();
    g.lease(1).unwrap();
    let expiry = g.day + g.market.lease_days;
    to_checkpoint(&mut g);
    let mut app = App::new(g);
    let mut canvas = Canvas::new(W, H);
    app.act(Show(Home));
    hover(&mut app, &mut canvas, Ship(true));
    assert!(visible(&canvas, &format!("On day {expiry}")));
    assert!(visible(&canvas, "the rental ends"));
    assert!(visible(&canvas, "No payback"));
}

fn council() -> Game {
    let mut g = inbox();
    g.tech[7] = true;
    g.cash = 1_000_000;
    let r = g.run.as_mut().unwrap();
    r.plan.kind = 13;
    r.stage = r.brief().phases.len() - 2;
    r.quality = 80;
    r.assurance = 90;
    r.spent = r.plan.cost();
    g
}

#[test]
fn council_displays_the_fees_of_the_only_viable_path() {
    let mut a = App::new(council());
    let mut c = Canvas::new(W, H);
    assert_eq!(a.g.review_outcomes(), Some([true, false]));
    let initial = a.g.run.as_ref().unwrap().spent;
    let mut future = a.g.clone();
    for pay in [false, true, true] {
        future.review(pay).unwrap();
        to_checkpoint(&mut future);
    }
    future.audit().unwrap();
    to_checkpoint(&mut future);
    let result = future.run.unwrap();
    assert!(result.passed());
    hover(&mut a, &mut c, Review(false));
    assert!(visible(&c, "Show outcomes"));
    assert!(!visible(&c, "Private report only"));
    a.act(ExplainApproval);
    hover(&mut a, &mut c, Review(false));
    assert!(visible(&c, "Private report only"));
    assert!(visible(&c, &money(result.spent - initial)));
    assert_eq!(a.g.cash, 1_000_000);
    a.act(a.hot.unwrap());
    assert_eq!(a.g.run.unwrap().revisions, vec![(85, 86)]);
}

#[test]
fn unaffordable_checks_leave_free_routes_and_financing_available() {
    let mut g = inbox();
    g.cash = 0;
    let mut a = App::new(g);
    let mut c = Canvas::new(W, H);
    hover(&mut a, &mut c, Review(false));
    assert!(!a.buttons.iter().any(|b| b.1 == Review(true)));
    assert!(a.buttons.iter().any(|b| b.1 == Loan));
    a.act(a.hot.unwrap());
    assert!(!a.g.run.unwrap().decision);

    let mut g = council();
    g.cash = 0;
    let r = g.run.as_mut().unwrap();
    r.decision = false;
    r.stage += 1;
    r.quality = r.brief().target;
    r.assurance = r.brief().safety;
    let mut a = App::new(g);
    hover(&mut a, &mut c, Show(Withdraw));
    assert!(!a.buttons.iter().any(|b| b.1 == Audit));
    assert!(visible(&c, "Short $"));
    assert!(a.buttons.iter().any(|b| b.1 == Loan));
    a.act(a.hot.unwrap());
    assert_eq!(a.page, Withdraw);
    assert!(a.g.run.is_some());
}

#[test]
fn risky_student_and_recoverable_release_warn_before_spending() {
    let mut g = council();
    let r = g.run.as_mut().unwrap();
    r.post_review = true;
    r.decision = false;
    r.stage -= 1;
    assert_eq!(g.distillation_outcomes(), Some([true, false]));
    let mut a = App::new(g);
    let mut c = Canvas::new(W, H);
    hover(&mut a, &mut c, Distill(true));
    assert!(visible(&c, "Show outcomes") && !visible(&c, "Private report only"));
    a.act(ExplainApproval);
    hover(&mut a, &mut c, Distill(true));
    assert!(visible(&c, "Private report only"));
    assert!(visible(&c, "Required per GPU"));
    hover(&mut a, &mut c, Distill(false));
    a.act(a.hot.unwrap());
    assert!(!a.g.run.unwrap().student);

    let mut g = inbox();
    g.tech[7] = true;
    g.review(false).unwrap();
    to_checkpoint(&mut g);
    let r = g.run.as_mut().unwrap();
    r.quality = r.brief().target - 1;
    let (q, _) = g.audit_projection().unwrap();
    let mut a = App::new(g);
    hover(&mut a, &mut c, Audit);
    assert!(visible(&c, "An audit can reach the target"));
    assert!(visible(&c, &delta(q.net())));
    let cash = a.g.cash;
    a.act(a.hot.unwrap());
    assert_eq!(a.g.cash, cash - q.checks);
    to_checkpoint(&mut a.g);
    assert!(a.g.run.unwrap().passed());
}

#[test]
fn a_contract_audit_must_leave_enough_days_to_serve() {
    let mut g = inbox();
    g.tech[7] = true;
    g.won = true;
    g.cash = 1_000_000;
    g.cycle = 18;
    g.wins = 12;
    g.deadline = g.day + g.challenge().2;
    let r = g.run.as_mut().unwrap();
    r.plan.kind = 9;
    r.student = true;
    r.quality = 98;
    r.stage = r.brief().phases.len() - 1;
    r.decision = false;
    let plan = r.plan;
    assert_eq!(g.contract_targets(plan).unwrap().student, Some(99));
    let days = g.audit_projection().unwrap().0.days;
    let mut a = App::new(g);
    let mut c = Canvas::new(W, H);
    hover(&mut a, &mut c, Audit);
    assert!(visible(&c, "audit finishes too late"));
    a.g.deadline += days;
    hover(&mut a, &mut c, Audit);
    assert!(visible(&c, "An audit can reach the service contract score"));
}

#[test]
fn long_audit_offers_credit_for_the_bills_after_day_five() {
    let mut g = crate::tests::late_lab();
    g.apis.clear();
    let mut r = council().run.unwrap();
    r.staff = g.idle_staff();
    r.decision = false;
    r.stage += 1;
    r.quality = r.brief().target;
    r.assurance = r.brief().safety;
    r.round = r.rounds() - 1;
    g.run = Some(r);
    let q = g.audit_projection().unwrap().0;
    assert!(q.days > 5);
    g.cash = q.reserve as i32;
    assert!(!g.offer_bridge());
    g.cash -= 1;
    assert!(g.cash >= q.checks + 5 * g.expenses());
    let mut a = App::new(g);
    let mut c = Canvas::new(W, H);
    hover(&mut a, &mut c, Loan);
    assert!(visible(&c, "Short $1 including"));
    assert!(visible(&c, "1% / day"));
    a.act(Loan);
    assert_eq!(a.g.debt, 350_000);
    assert!(!a.g.offer_bridge());
    assert_eq!(a.g.audit_projection().unwrap().0.cash_gap(&a.g), 0);
}
