use super::*;

fn click(app: &mut App, c: &mut Canvas, action: Action) {
    app.mouse = (-1, -1);
    app.draw(c, 1.);
    let (r, _) = app
        .buttons
        .iter()
        .find(|(_, a)| *a == action)
        .unwrap_or_else(|| panic!("Missing {action:?} on {:?}", app.page));
    app.mouse = (r.0 + r.2 / 2, r.1 + r.3 / 2);
    app.draw(c, 1.);
    assert_eq!(app.hot, Some(action));
    app.act(action);
}

#[test]
fn the_client_offer_links_the_live_price_to_the_right_targets() {
    let mut g = Game {
        tutorial: 2,
        rigs: vec![2],
        office: 1,
        apis: vec![Api {
            kind: 5,
            score: 91,
            student: false,
            compact: false,
            arch: 0,
            price: 1,
            age: 0,
        }],
        ..Game::default()
    };
    g.tech.fill(true);
    g.toggle_optimization(0, 5).unwrap();
    let mut app = App::new(g);
    let mut c = Canvas::new(W, H);
    app.open(Serving);
    let mut preview = app.g.clone();
    let (_, note) = preview_change(&mut preview, Price(0)).unwrap();
    assert!(note.contains("+45%"));
    click(&mut app, &mut c, Price(0));
    assert_eq!(app.g.income(), preview.income());
    app.mouse = (266, 319);
    app.draw(&mut c, 0.);
    assert_eq!(app.hot, Some(Show(Benchmarks(5))));
    app.act(app.hot.unwrap());
    app.draw(&mut c, 0.);
    assert!(c.labels.iter().any(|(_, s)| s.contains("Earning bonus")));
    assert!(c.labels.iter().any(|(_, s)| s.contains("270 ms max")));
    app.g.apis[0].age = 59;
    app.draw(&mut c, 0.);
    assert!(c.labels.iter().any(|(_, s)| s.contains("Refresh needed")));
    assert!(c.labels.iter().any(|(_, s)| s.contains("Earning bonus")));
    click(&mut app, &mut c, Show(Inference(0)));
    assert_eq!(app.page, Inference(0));
}

#[test]
fn tuning_switches_only_change_the_selected_service() {
    let mut g = Game {
        tutorial: 2,
        rigs: vec![3, 2],
        apis: [17, 5]
            .map(|kind| Api {
                kind,
                score: 91,
                student: false,
                compact: false,
                arch: 0,
                price: 1,
                age: 0,
            })
            .into(),
        ..Game::default()
    };
    g.tech.fill(true);
    let mut app = App::new(g);
    let mut c = Canvas::new(W, H);
    app.open(Serving);
    let image = app.g.inference_stats(0).unwrap();
    let code = app.g.inference_stats(1).unwrap();
    click(&mut app, &mut c, Show(Inference(1)));
    click(&mut app, &mut c, Optimization(1, 2));
    click(&mut app, &mut c, Optimization(1, 3));
    assert_eq!(app.page, Inference(1));
    let cached = app.g.inference_stats(1).unwrap();
    assert!(cached.rate > code.rate && cached.load < code.load);
    assert_eq!(app.g.inference_stats(0), Some(image));
    click(&mut app, &mut c, Show(Serving));
    click(&mut app, &mut c, Show(Inference(0)));
    click(&mut app, &mut c, Optimization(0, 7));
    assert!(app.g.inference_stats(0).unwrap().first_ms < image.first_ms);
    app.key(27);
    assert_eq!(app.page, Serving);
    assert_eq!(app.g.inference_stats(1), Some(cached));
    assert!(app.g.valid_inference());
}

#[test]
fn full_api_roster_can_be_managed_mid_release() {
    let mut g = Game {
        tutorial: 2,
        next_event: 1000,
        ..Game::default()
    };
    g.start(Plan {
        curated: true,
        ..Plan::default()
    })
    .unwrap();
    while !g.paused() {
        g.tick();
    }
    g.review(true).unwrap();
    while !g.paused() {
        g.tick();
    }
    // This late-game fixture hosts the largest deployed checkpoints.
    g.office = 2;
    g.rigs = vec![6, 6];
    g.tech[4] = true;
    g.apis = (1..=API_LIMIT)
        .map(|kind| Api {
            kind,
            score: 91,
            student: false,
            compact: false,
            arch: 0,
            price: 1,
            age: 13,
        })
        .collect();
    g.tech[6] = true;
    let mut app = App::new(g);
    let mut c = Canvas::new(W, H);
    click(&mut app, &mut c, Show(Serving));
    for i in 0..API_LIMIT {
        click(&mut app, &mut c, Price(i));
        assert_eq!(app.g.apis[i].price, 2);
        click(&mut app, &mut c, Compact(i));
        assert_eq!(app.g.apis[i].score, 87);
        click(&mut app, &mut c, Compact(i));
        assert_eq!(app.g.apis[i].score, 91);
    }
    click(&mut app, &mut c, Priority);
    assert!(app.g.priority);
    click(&mut app, &mut c, Show(Retire(API_LIMIT - 1)));
    click(&mut app, &mut c, Drop(API_LIMIT - 1));
    assert_eq!(app.page, Serving);
    assert_eq!(app.g.apis.len(), API_LIMIT - 1);
    click(&mut app, &mut c, Show(Home));
    assert_eq!(app.page, Report);
    click(&mut app, &mut c, Ship(true));
    assert_eq!(app.g.apis.len(), API_LIMIT);
    assert_eq!(app.page, Home);
}
