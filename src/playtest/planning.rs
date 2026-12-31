use super::*;

#[test]
fn a_pinned_goal_guides_the_lab_without_replacing_the_open_project_draft() {
    let mut p = Player::new();
    p.app.g.tutorial = 2;
    p.click(Show(Projects));
    p.click(Select(1));
    p.click(Show(Roadmap));
    p.click(MapNode(13));
    let cash = p.app.g.cash;
    p.click(PinGoal(13));
    assert_eq!(p.app.g.pinned(), Some(13));
    assert_eq!(p.app.g.path_to(13).len(), 10);
    assert_eq!(p.app.g.goal(), 0);
    p.click(Show(Projects));
    assert_eq!(p.app.plan.kind, 1);
    p.click(Show(Home));
    p.click(Show(Roadmap));
    assert_eq!(p.app.map_node, 13);
    p.click(PinGoal(13));
    assert_eq!(p.app.g.pinned(), None);
    p.click(PinGoal(13));
    let restored: Game = serde_json::from_slice(&serde_json::to_vec(&p.app.g).unwrap()).unwrap();
    assert_eq!(restored.pinned(), Some(13));
    p.click(Show(Projects));
    p.click(Show(Home));
    p.click(Repeat(0));
    assert_eq!(p.app.plan.kind, 0);
    assert_eq!((p.app.g.cash, p.app.g.day), (cash, 1));
    p.click(Show(Roadmap));
    p.click(MapNode(0));
    p.click(PinGoal(0));
    p.click(Repeat(0));
    p.click(Start);
    while p.app.playing() {
        p.day();
    }
    p.click(Review(true));
    while p.app.playing() {
        p.day();
    }
    p.click(Ship(false));
    assert_eq!(p.app.g.company.target, None);
}

#[test]
fn an_early_goal_can_fund_research_and_still_preview_a_different_branch() {
    let mut p = Player::new();
    p.app.g.tutorial = 2;
    p.click(Show(Projects));
    p.click(Show(Roadmap));
    p.click(MapNode(9));
    p.click(PinGoal(9));
    p.click(Show(Projects));
    p.click(Show(Home));
    p.draw((1180, 376));
    let action = p.app.hot.unwrap();
    assert!(matches!(action, Repeat(0 | 1)));
    p.click(action);
    p.click(Show(Roadmap));
    p.click(MapNode(16));
    p.click(Repeat(16));
    p.click(Show(Roadmap));
    assert_eq!(p.app.map_node, 16);
    assert_eq!(p.app.g.pinned(), Some(9));
    p.click(MapNode(9));
    assert_eq!(p.app.map_node, 9);
}

#[test]
fn same_day_drafts_choose_the_nearest_winnable_race_and_wait_out_an_incident() {
    for incident in [false, true] {
        let mut lab = Game {
            cash: 90_000,
            day: 37,
            science: 20,
            tutorial: 2,
            next_event: if incident { 38 } else { 100 },
            pending_event: incident.then_some(3),
            ..Default::default()
        };
        lab.expand().unwrap();
        lab.hire(1).unwrap();
        lab.hire(2).unwrap();
        // Parallel training was started first, Decision policies already
        // lost priority, and Transfer learning can still be first on day 38.
        for (slot, id) in [3, 9, 0].into_iter().enumerate() {
            lab.begin_paper(id, 1 << slot).unwrap();
        }
        for s in &mut lab.papers.active {
            s.left = 1;
        }
        assert!(lab.valid_papers());
        let mut p = Player::new();
        p.app = App::new(lab);
        p.app.speed = 8;
        p.app.tick();
        assert_eq!(p.app.g.draft_count(), 3);
        assert_eq!(p.app.g.next_draft(), Some(0));
        if incident {
            assert_eq!(p.app.page, Incident);
            // A reload at the interruption should preserve the pause.
            let data = serde_json::to_vec(&p.app.g).unwrap();
            p.app = App::new(serde_json::from_slice(&data).unwrap());
            p.click(Resolve(false));
        } else {
            assert!(p.app.toast.contains("3 drafts") && p.app.toast.contains("Transfer learning"));
        }
        assert_eq!((p.app.page, p.app.speed, p.app.g.day), (Home, 0, 38));
        p.click(Show(Paper(0)));
        p.click(PublishPaper(0));
        assert!(p.app.g.paper_first(0));
        assert_eq!(p.app.g.next_draft(), Some(3));
    }
}

#[test]
fn negotiate_one_course_then_match_the_remaining_offers() {
    let mut p = Player::new();
    p.app = App::new(crate::tests::review_week());
    assert_eq!(p.app.page, PayReview);
    let worker = &p.app.g.team[2];
    let offer = worker.course_offer().unwrap();
    let pay = worker.salary();
    let rank = worker.rank(offer.skill);
    let cash = p.app.g.cash;
    p.click(Show(Offer(2)));
    p.click(Show(PayReview));
    assert_eq!(p.app.g.cash, cash);
    p.click(Show(Offer(2)));
    p.click(Sponsor(2));
    p.reload(PayReview);
    assert_eq!(p.app.g.team[2].salary(), pay + offer.raise);
    assert_eq!(p.app.g.team[2].course, p.app.g.course_days());
    assert_eq!(p.app.g.cash, cash - offer.fee);
    p.click(KeepAll);
    p.reload(Home);
    assert_eq!(p.app.g.pay_due(), None);
    assert_eq!(p.app.g.team[2].rank(offer.skill), rank);
    for _ in 0..p.app.g.course_days() {
        p.app.g.tick();
    }
    assert_eq!(p.app.g.team[2].rank(offer.skill), rank + 1);
    p.reload(Home);
}

#[test]
fn tour_buttons_choose_the_promised_model_even_after_previewing_others() {
    let mut p = Player::new();
    p.click(Show(Projects));
    p.click(Select(1));
    p.click(Show(Home));
    p.click(Tutorial(1));
    assert_eq!((p.app.page, p.app.plan.kind), (Projects, 0));
    p.deliver(0, false);
    p.click(Show(Projects));
    p.click(Select(2));
    p.click(Show(Home));
    p.click(Show(Projects));
    assert_eq!(p.app.plan.kind, 2, "Ordinary browsing must keep a draft.");
    p.click(Show(Home));
    p.click(Repeat(1));
    assert_eq!((p.app.page, p.app.plan.kind), (Projects, 1));
}

#[test]
fn profile_and_medals_allow_a_round_trip_without_losing_unapplied_edits() {
    let mut p = Player::new();
    p.click(Show(Profile));
    p.click(Rename);
    p.app.text_input("New dawn");
    p.click(Show(Trophies));
    p.click(Show(Challenges));
    p.click(Show(Trophies));
    p.click(Show(Profile));
    p.click(ApplyProfile);
    assert_eq!(p.app.g.company.name, "New dawn");
}

#[test]
fn goals_open_the_recommended_design_even_after_a_detour() {
    let mut p = Player::new();
    p.click(Tutorial(2));
    p.click(Show(Projects));
    p.click(Select(2));
    p.click(Show(Home));
    p.click(Repeat(0));
    assert_eq!((p.app.page, p.app.plan.kind), (Projects, 0));
    p.click(Show(Home));
    p.click(Show(Menu));
    p.click(Tutorial(1));
    p.deliver(0, false);
    p.deliver(1, false);
    p.research(9);
    p.click(Show(Projects));
    p.click(Select(2));
    p.click(Show(Home));
    p.visit(Team, &[Show(Applicants(1)), Hire(1)]);
    p.upgrade(0, 1);
    p.click(Repeat(8));
    assert_eq!((p.app.page, p.app.plan.kind), (Projects, 8));
}

#[test]
fn lesson_shortcuts_preserve_a_draft_and_a_paused_architecture_movie() {
    let mut p = Player::new();
    p.click(Show(Projects));
    p.click(Select(15));
    p.click(Deep(true));
    p.click(Show(Demo));
    p.click(DemoView(true));
    p.click(DemoPause);
    let check = serde_json::to_vec(&p.app.g).unwrap();
    p.click(Show(Guide));
    assert_eq!(p.app.lesson.topic, lesson::Topic::Ocr);
    assert!(p.app.lesson.preview[lesson::Topic::Ocr as usize]);
    p.click(Show(Demo));
    p.click(Show(Memory));
    p.click(Show(Guide));
    assert_eq!(p.app.lesson.topic, lesson::Topic::Memory);
    p.app.key(27);
    assert_eq!(p.app.page, Memory);
    p.click(Show(Demo));
    p.draw((-1, -1));
    assert!(p.canvas.labels.iter().any(|(_, s)| s == "Play"));
    assert!(
        p.canvas
            .labels
            .iter()
            .any(|(_, s)| s.contains("/   Architecture"))
    );
    p.click(Show(Projects));
    assert!(p.app.plan.deep && p.app.plan.kind == 15);
    assert_eq!(check, serde_json::to_vec(&p.app.g).unwrap());
}

#[test]
fn shopping_from_a_model_preserves_the_draft_and_previews_real_hardware() {
    let mut p = Player::new();
    p.click(Show(Projects));
    p.click(Select(15));
    p.click(Deep(true));
    p.click(Show(Demo));
    p.click(DemoView(true));
    p.click(DemoPause);
    p.click(Show(Memory));
    p.click(Show(Compute));
    let frozen = serde_json::to_vec(&p.app.g).unwrap();
    p.draw((1110, 268));
    assert_eq!(p.app.hot, Some(Buy(1)));
    for s in [
        "Document reader",
        "AFTER PURCHASE",
        "5 / 4 required",
        "1 x 11.6 GB   /   fits",
    ] {
        assert!(
            p.canvas.labels.iter().any(|(_, text)| text == s),
            "{s} missing"
        );
    }
    assert_eq!(frozen, serde_json::to_vec(&p.app.g).unwrap());
    p.click(Show(Cards(0)));
    p.draw((1120, 364));
    assert_eq!(p.app.hot, Some(FitCard(1)));
    assert!(
        p.canvas
            .labels
            .iter()
            .any(|(_, s)| s.contains("Document reader"))
    );
    assert_eq!(frozen, serde_json::to_vec(&p.app.g).unwrap());
    p.click(FitCard(1));
    assert_eq!(p.app.g.raw(), 3);
    assert_eq!(p.app.g.training_fit(&p.app.plan).speed, 100);
    p.click(Show(Memory));
    p.click(Show(Demo));
    p.draw((-1, -1));
    assert!(p.canvas.labels.iter().any(|(_, s)| s == "Play"));
    p.click(Show(Projects));
    assert_eq!(p.app.plan.kind, 15);
    assert!(p.app.plan.deep);
    p.click(Show(Home));
    p.click(Show(Compute));
    p.draw((1110, 268));
    assert!(!p.canvas.labels.iter().any(|(_, s)| s == "AFTER PURCHASE"));
    p.click(Show(Home));
    p.app.g.apis.push(frontier_lab::sim::Api {
        kind: 1,
        price: 1,
        age: 0,
        score: 85,
        compact: false,
        student: false,
        arch: 0,
    });
    p.click(Show(Serving));
    p.click(Show(Inference(0)));
    p.click(Show(ApiMemory(0)));
    p.click(Show(Compute));
    p.draw((1110, 268));
    for s in ["Demand forecast", "AFTER PURCHASE", "All APIs", "Traffic"] {
        assert!(
            p.canvas.labels.iter().any(|(_, text)| text == s),
            "{s} missing"
        );
    }
    for page in [ApiMemory(0), Inference(0), Serving, Home] {
        p.app.key(27);
        assert_eq!(p.app.page, page);
    }
}

#[test]
fn installed_cards_pricing_and_unaffordable_previews_use_the_same_hardware() {
    let mut p = Player::new();
    p.click(Tutorial(2));
    p.click(Show(Compute));
    p.click(Show(Cards(0)));
    p.click(FitCard(1));
    p.click(Show(Compute));
    p.draw((663, 211));
    assert_eq!(p.app.g.raw(), 3);
    assert!(
        p.canvas
            .labels
            .iter()
            .any(|(_, s)| s.contains("$3.33 per CU"))
    );
    let mut p = Player::new();
    p.click(Tutorial(2));
    p.visit(Team, &[Show(Applicants(2)), Recruit(2, 2)]);
    p.click(Show(Projects));
    p.click(Select(15));
    p.click(Show(Memory));
    p.click(Show(Compute));
    let unchanged = serde_json::to_vec(&p.app.g).unwrap();
    p.draw((1110, 268));
    assert_eq!(p.app.hot, Some(Buy(1)));
    for text in ["5 / 4 required", "Need another $250", "Document reader"] {
        assert!(
            p.canvas.labels.iter().any(|(_, s)| s.contains(text)),
            "{text}"
        );
    }
    assert_eq!(unchanged, serde_json::to_vec(&p.app.g).unwrap());
    p.click(Buy(1));
    assert_eq!(p.app.g.raw(), 1);
    assert_eq!(p.app.g.cash, 1450);
    p.click(Show(Cards(0)));
    p.app.g.cash = 1;
    p.draw((1120, 364));
    assert_eq!(p.app.hot, Some(FitCard(1)));
    for text in ["Need another", "Document reader"] {
        assert!(
            p.canvas.labels.iter().any(|(_, s)| s.contains(text)),
            "{text}"
        );
    }
    assert_eq!(p.app.g.cash, 1);
    assert_eq!(p.app.g.raw(), 1);
}

#[test]
fn office_and_floor_plan_keep_a_live_model_inspection_paused() {
    let mut p = Player::new();
    p.click(Tutorial(2));
    p.click(Show(Projects));
    p.click(Start);
    assert!(p.app.playing());
    p.click(Show(Report));
    p.click(Show(Memory));
    p.click(Show(Compute));
    for escape in [true, false] {
        let before = serde_json::to_vec(&p.app.g).unwrap();
        p.click(Show(Build));
        p.click(Show(Arrange));
        if escape {
            p.app.key(27);
            p.app.key(27);
        } else {
            p.click(Show(Build));
            p.click(Show(Compute));
        }
        assert_eq!(p.app.page, Compute);
        assert!(!p.app.playing());
        p.app.tick();
        p.app.key(27);
        assert_eq!(p.app.page, Memory);
        p.app.key(27);
        assert_eq!(p.app.page, Report);
        assert_eq!(before, serde_json::to_vec(&p.app.g).unwrap());
        p.click(Show(Memory));
        p.click(Show(Compute));
    }
}

#[test]
fn capped_invites_and_idle_postgame_breaks_do_not_slow_the_clock() {
    let mut seen = [false; 12];
    for seed in 1..500 {
        let mut g = Game {
            seed,
            office: 2,
            rep: 100,
            tutorial: 2,
            next_event: 6,
            won: true,
            deadline: 100,
            ..Game::default()
        };
        g.tech.fill(true);
        g.shipped[0] = 2;
        g.hire(1).unwrap();
        let mut app = App::new(g);
        app.speed = 8;
        app.tick();
        let Some(e) = app.g.pending_event else {
            continue;
        };
        if e == 0 {
            assert_eq!(app.speed, 1);
        } else if matches!(e, 3 | 4 | 9) {
            assert_eq!(app.speed, 8);
            assert!(app.g.event_forecast().is_some());
            let mut changed = app.g.clone();
            changed.rep = 98;
            changed.won = false;
            assert!(changed.forecast_needs_attention());
            for _ in 0..4 {
                app.tick();
                changed.tick();
            }
            assert_eq!(app.g.day, 6);
            assert!(app.g.event.is_none());
            assert_eq!(changed.event, Some(e));
        }
        seen[e] = true;
    }
    assert!(seen[0] && seen[3] && seen[4] && seen[9], "{seen:?}");
}

#[test]
fn tight_budget_suggestions_preview_a_real_plan_without_spending_or_borrowing() {
    use frontier_lab::sim::Plan;
    let mut p = Player::new();
    p.click(Tutorial(1));
    p.deliver(0, false);
    p.deliver(1, false);
    p.research(0);
    p.visit(Team, &[Show(Applicants(1)), Recruit(1, 2)]);
    p.upgrade(1, 1);
    let cheap = Plan {
        kind: 2,
        curated: true,
        ..Default::default()
    };
    let expensive = Plan {
        deep: true,
        ..cheap
    };
    p.app.plan = expensive;
    p.app.g.cash = p.app.g.forecast(cheap).reserve as i32 + p.app.g.cash_buffer();
    let initial = (p.app.g.day, p.app.g.cash);
    p.click(PreviewPlan(cheap));
    assert_eq!(p.app.plan, cheap);
    assert_eq!(p.app.page, Projects);
    assert_eq!(initial, (p.app.g.day, p.app.g.cash));

    p.click(Show(Home));
    // Leave too little for either standard plan but enough for a license.
    let minimum = Plan {
        curated: false,
        ..cheap
    };
    p.app.g.cash = p.app.g.forecast(minimum).reserve as i32 - 1;
    let (again, quote) = p.app.g.repeat_for_cash().expect("a viable repeat");
    assert!(p.app.g.passed(again.kind) && quote.net() > 0);
    assert!(quote.reserve + i64::from(p.app.g.cash_buffer()) <= i64::from(p.app.g.cash));
    let before = serde_json::to_vec(&p.app.g).unwrap();
    p.click(PreviewPlan(again));
    assert_eq!(p.app.plan, again);
    p.click(Show(Home));
    p.click(Show(Ledger));
    p.click(PreviewPlan(again));
    assert_eq!(p.app.plan, again);
    assert_eq!(before, serde_json::to_vec(&p.app.g).unwrap());
    p.click(Start);
    while p.app.playing() {
        p.day();
    }
    p.click(Review(true));
    while p.app.playing() {
        p.day();
    }
    p.click(Ship(false));
    p.retain_staff();
    assert_eq!(p.app.g.debt, 0);
    assert_eq!(p.app.g.completed(), 2);
    assert!(p.app.g.cash >= p.app.g.forecast(cheap).reserve as i32);
}

#[test]
fn a_forecast_exercise_returns_to_the_paused_model() {
    use ui::origins::Command as History;
    let mut p = Player::new();
    p.click(Show(Projects));
    p.click(Select(1));
    p.click(Show(Demo));
    p.click(DemoPause);
    p.click(Era(History::Practice(1)));
    p.click(Era(History::Choose(1)));
    p.click(Show(Demo));
    p.draw((-1, -1));
    assert!(p.canvas.labels.iter().any(|(_, s)| s == "Play"));
    assert_eq!(p.app.plan.kind, 1);
}

#[test]
fn power_history_and_its_lesson_preserve_the_design_under_comparison() {
    use ui::origins::Command as History;
    let mut p = Player::new();
    p.click(Show(Projects));
    p.click(Select(2));
    let original = p.app.plan;
    let next = (original.arch + 1) % original.architectures().len();
    p.click(Show(Demo));
    p.click(Architecture(next));
    p.click(Show(Memory));
    p.click(Show(Compute));
    p.click(Show(Power));
    p.click(Era(History::Start));
    p.click(Era(History::Try));
    assert_eq!(p.app.lesson.topic, lesson::Topic::Memory);
    for page in [Origins, Power, Compute, Memory, Demo] {
        p.app.key(27);
        assert_eq!(p.app.page, page);
        assert_eq!(p.app.plan, original);
    }
    p.click(UseDesign);
    assert_eq!(p.app.plan.arch, next);
    assert_eq!(p.app.page, Projects);
}
