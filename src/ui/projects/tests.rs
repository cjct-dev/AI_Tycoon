use super::*;

#[test]
fn project_board_routes_lock_reasons_and_committed_teams() {
    let mut app = App::new(Game::default());
    let mut c = Canvas::new(W, H);
    app.act(Show(Projects));
    let primary = |app: &mut App, c: &mut Canvas, id: usize| {
        app.act(Select(id));
        app.draw(c, 0.);
        app.buttons
            .iter()
            .find(|(r, _)| r.0 == 945 && r.1 == 640)
            .unwrap()
            .1
    };
    // Support accepts more than one precedent. The model map exposes
    // both options. Inspection goes straight to its transfer paper.
    assert_eq!(primary(&mut app, &mut c, 4), Show(Roadmap));
    assert_eq!(primary(&mut app, &mut c, 2), Show(Paper(0)));
    app.g.hire(1).unwrap();
    app.g.selection = Some(0);
    assert_eq!(primary(&mut app, &mut c, 0), Show(Crew(None)));
    app.g.selection = None;
    app.g.start(Plan::default()).unwrap();
    assert_eq!(primary(&mut app, &mut c, 1), Show(Work));
    assert_eq!(primary(&mut app, &mut c, 0), Inspect(0));
    assert!(
        !app.buttons
            .iter()
            .any(|b| b.1 == Start || b.1 == Show(ComparePlans))
    );
    assert!(app.buttons.iter().any(|b| b.1 == Show(Crew(Some(0)))));
}

#[test]
fn a_memory_blocked_run_offers_help_until_the_lab_can_shard_it() {
    let mut g = Game {
        cash: 100_000,
        office: 1,
        rigs: vec![2, 2],
        ..Default::default()
    };
    g.tech[1] = true;
    g.best[4] = BRIEFS[4].target;
    for role in [1, 2, 3] {
        g.hire(role).unwrap();
    }
    crate::tests::prove_design(&mut g, 5, 0);
    assert_eq!(g.lock(5), None);
    let mut app = App::new(g);
    let mut c = Canvas::new(W, H);
    app.act(Show(Projects));
    app.act(Select(5));
    app.act(Architecture(2));
    assert!(!app.g.training_fit(&app.plan).fits());
    for page in [Projects, ComparePlans] {
        app.act(Show(page));
        app.draw(&mut c, 0.);
        assert!(app.buttons.iter().any(|b| b.1 == Show(Memory)));
        assert!(!app.buttons.iter().any(|b| b.1 == Start));
        assert!(
            !c.labels
                .iter()
                .any(|(_, s)| s == "Affordable" || s == "On time")
        );
    }
    app.act(Show(Projects));
    app.g.tech[3] = true;
    app.draw(&mut c, 0.);
    let fit = app.g.training_fit(&app.plan);
    assert!(fit.fits() && fit.shards > 1);
    assert!(app.buttons.iter().any(|b| b.1 == Start));
}

#[test]
fn selecting_a_comparison_row_keeps_the_recipe_and_only_changes_the_draft() {
    let mut app = App::new(Game::default());
    let mut c = Canvas::new(W, H);
    app.act(Show(Projects));
    app.act(Select(17));
    app.act(Architecture(2));
    app.act(Show(Training));
    app.act(Method(1));
    app.act(Show(Projects));
    let initial = serde_json::to_vec(&app.g).unwrap();
    for data in [false, true] {
        for extended in [false, true] {
            app.act(Show(ComparePlans));
            app.draw(&mut c, 0.);
            let choice = ChoosePlan(data, extended);
            let Rect(x, y, w, h) = app.buttons.iter().find(|b| b.1 == choice).unwrap().0;
            app.mouse = (x + w / 2, y + h / 2);
            app.draw(&mut c, 0.);
            assert_eq!(app.hot, Some(choice));
            app.act(choice);
            assert_eq!(app.page, Projects);
            assert_eq!((app.plan.kind, app.plan.arch, app.plan.recipe), (17, 2, 1));
            assert_eq!((app.plan.curated, app.plan.deep), (data, extended));
        }
    }
    assert_eq!(initial, serde_json::to_vec(&app.g).unwrap());
}

fn hover(app: &mut App, c: &mut Canvas, action: Action) {
    app.mouse = (-1, -1);
    app.draw(c, 0.);
    let Rect(x, y, w, h) = app.buttons.iter().find(|b| b.1 == action).unwrap().0;
    app.mouse = (x + w / 2, y + h / 2);
    app.draw(c, 0.);
    assert_eq!(app.hot, Some(action));
}

#[test]
fn thin_reserves_warn_before_launch_and_show_the_cost_of_a_loan() {
    let mut app = App::new(crate::tests::late_lab());
    app.act(Repeat(13));
    app.act(Method(1));
    app.act(Deep(true));
    let q = app.g.forecast(app.plan);
    assert!(q.can_pass);
    let mut c = Canvas::new(W, H);
    app.g.cash = q.reserve as i32 + 50;
    app.draw(&mut c, 0.);
    assert!(
        c.labels
            .iter()
            .any(|(_, line)| line.contains("Only $50 spare"))
    );
    assert!(
        c.labels
            .iter()
            .any(|(_, line)| line.contains("1 of 8 review paths"))
    );
    assert!(app.buttons.iter().any(|(_, action)| *action == Start));
    app.act(Show(Ledger));
    app.draw(&mut c, 0.);
    let interest = money(app.g.bridge_interest() * q.days);
    assert!(c.labels.iter().any(|(_, line)| line.contains(&interest)));
    assert_eq!(app.g.debt, 0);
}

#[test]
fn budget_previews_keep_the_draft_and_distinguish_setup_from_reserve() {
    let mut app = App::new(Game::default());
    let mut c = Canvas::new(W, H);
    app.act(Tutorial(1));
    let state = serde_json::to_vec(&app.g).unwrap();
    let plan = app.plan;
    let current = app.g.forecast(plan);
    let other = app.g.forecast(Plan { deep: true, ..plan });
    assert_ne!(current.setup as i64, current.reserve);

    hover(&mut app, &mut c, Deep(true));
    let visible = |c: &Canvas, text: &str| c.labels.iter().any(|(_, s)| s == text);
    assert!(visible(&c, &reserve(&current)));
    assert!(visible(
        &c,
        &format!("{} / {}", current.score, BRIEFS[plan.kind].target)
    ));
    assert!(visible(&c, &format!("Starts at {}", app.g.quality(plan))));
    assert!(c.labels.iter().any(|(_, s)| {
        s.contains(&format!("Setup {}", delta(other.setup - current.setup)))
            && s.contains(&format!(
                "Net change {}",
                delta(other.net() - current.net())
            ))
    }));

    hover(&mut app, &mut c, Show(Memory));
    assert!(c.labels.iter().any(|(_, s)| s.contains("Serving load")));
    hover(&mut app, &mut c, Show(ComparePlans));
    app.act(app.hot.unwrap());
    hover(&mut app, &mut c, ChoosePlan(plan.curated, true));
    for cost in [-other.setup, -other.checks, -other.bills, other.offer] {
        assert!(visible(&c, &money(cost)));
    }
    assert!(visible(&c, "PREVIEW"));
    assert_eq!(app.plan, plan);
    app.key(27);
    assert_eq!(app.page, Projects);
    assert_eq!(app.plan, plan);
    assert_eq!(state, serde_json::to_vec(&app.g).unwrap());
}

#[test]
fn blocked_training_methods_keep_costs_and_hide_unavailable_dates_and_proceeds() {
    let mut app = App::new(Game::default());
    let mut c = Canvas::new(W, H);
    app.act(Show(Projects));
    app.act(Select(5));
    app.act(Architecture(2));
    hover(&mut app, &mut c, Show(Training));
    app.act(app.hot.unwrap());
    for recipe in 0..app.plan.recipes().len() {
        let candidate = Plan { recipe, ..app.plan };
        assert!(!app.g.training_fit(&candidate).fits());
        hover(&mut app, &mut c, Method(recipe));
        assert!(c.labels.iter().any(|(_, s)| s == &money(candidate.cost())));
        assert!(
            !c.labels
                .iter()
                .any(|(_, s)| s == "Net from start" || s == "Finish")
        );
    }
}

#[test]
fn every_recoverable_agent_plan_names_its_review_and_audit_cost() {
    let mut a = App::new(crate::tests::late_lab());
    let mut c = Canvas::new(W, H);
    let mut checked = 0;
    a.act(Repeat(10));
    a.mouse = (-1, -1);
    for arch in 0..3 {
        for recipe in 0..a.plan.recipes().len() {
            for curated in [false, true] {
                for deep in [false, true] {
                    a.plan = Plan {
                        kind: 10,
                        arch,
                        recipe,
                        curated,
                        deep,
                    };
                    let quote = a.g.forecast(a.plan);
                    let Some(audit) = quote.rescue else { continue };
                    checked += 1;
                    for page in [Projects, ComparePlans, Training] {
                        a.act(Show(page));
                        a.draw(&mut c, 0.);
                        let labels = |s: &str| c.labels.iter().any(|(_, l)| l.contains(s));
                        if page == Training {
                            assert!(labels("Needs audit"));
                        } else {
                            assert!(labels(audit.review), "{page:?} {:?}", a.plan);
                            assert!(labels(&money(audit.fee)));
                            assert!(labels(&format!("Day {}", a.g.day + quote.days)));
                            assert!(labels(&reserve(&quote)));
                        }
                        assert!(
                            !c.labels.iter().any(|(_, l)| l.ends_with("...")),
                            "{page:?}"
                        );
                    }
                }
            }
        }
    }
    assert!(checked > 0);
}
