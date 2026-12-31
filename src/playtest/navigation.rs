use super::*;

#[test]
fn buying_a_tower_does_not_trade_the_other_desktop_on_double_click() {
    let mut p = Player::new();
    p.click(Show(Compute));
    p.draw((1111, 271));
    assert_eq!(p.app.hot, Some(Buy(1)));
    p.app.act(Buy(1));
    let remaining = p.app.g.cash;
    assert_eq!(p.app.slot, 1);
    p.draw((1111, 271));
    if let Some(action) = p.app.hot {
        p.app.act(action)
    }
    assert_eq!(p.app.g.cash, remaining);
    assert_eq!(p.app.g.rigs, [0, 1]);
}

#[test]
fn checkpoint_menu_keeps_each_decision_paused_through_settings_and_saving() {
    let mut review = Game::default();
    review.start(Default::default()).unwrap();
    while !review.paused() {
        review.tick();
    }
    let mut release = review.clone();
    release.review(true).unwrap();
    while !release.paused() {
        release.tick();
    }
    let mut p = Player::new();
    for (g, decision) in [
        (review, Report),
        (release, Report),
        (crate::tests::review_week(), PayReview),
        (
            Game {
                event: Some(0),
                ..Default::default()
            },
            Incident,
        ),
        (
            Game {
                cash: -1,
                ..Default::default()
            },
            Broke,
        ),
    ] {
        p.app = App::new(g);
        p.app.speed = 8;
        let before = serde_json::to_vec(&p.app.g).unwrap();
        assert_eq!(p.app.page, decision);
        p.click(Show(Menu));
        p.click(Screen);
        assert!(!p.app.screen);
        p.app.key(49); // No project shortcut through a mandatory choice.
        p.app.key(32);
        p.app.tick();
        assert_eq!(p.app.page, Menu);
        assert!(p.app.buttons.iter().all(|&(_, a)| matches!(
            a,
            Show(Home | Saves) | Save | Motion | Sound | Screen | Quit
        )));
        p.click(Save);
        assert!(p.app.save);
        p.app.key(27);
        assert_eq!(p.app.page, decision);
        assert!(!p.app.playing());
        p.app.key(27);
        p.click(Show(Home));
        assert_eq!(p.app.page, decision);
        p.click(Show(Menu));
        p.click(Quit);
        assert!(p.app.quit);
        assert_eq!(serde_json::to_vec(&p.app.g).unwrap(), before);
        p.reload(decision);
        assert_eq!(serde_json::to_vec(&p.app.g).unwrap(), before);
    }
}

#[test]
fn founder_editor_does_not_trigger_hotkeys_or_change_a_lab_on_cancel() {
    let mut p = Player::new();
    p.click(Show(Profile));
    p.click(Rename);
    p.app.key(115);
    assert!(!p.app.save);
    p.app.text_input("SM 2.0");
    p.click(Emblem(3));
    p.click(Founder(2));
    p.app.key(27);
    assert_eq!(p.app.g.company.name, "Frontier Lab");
    p.click(Show(Profile));
    p.click(Founder(1));
    p.click(Emblem(4));
    p.click(Rename);
    p.app.text_input("Ma");
    p.app.key(1073741892); // F11 changes the display without leaving the field.
    assert!(!p.app.screen && p.app.typing());
    p.app.key(109);
    assert!(p.app.sound);
    p.app.text_input("ple AI");
    p.app.key(13);
    assert_eq!(p.app.page, Home);
    assert_eq!(p.app.g.company.name, "Maple AI");
    assert_eq!(p.app.g.team[0].name, 1);
    p.visit(Team, &[Show(Applicants(1)), Hire(1)]);
    // The founder holds Mei's portrait. Ivy covers the Data opening.
    assert_eq!(p.app.g.team[1].name, 5);
    p.click(Show(Profile));
    p.draw((-1, -1));
    assert!(!p.app.buttons.iter().any(|&(_, a)| matches!(a, Founder(_))));
}

#[test]
fn an_empty_research_budget_points_to_an_available_repeat() {
    let mut p = Player::new();
    p.app.g.best[0] = 80;
    p.app.g.best[1] = 80;
    p.app.g.best[8] = 80;
    p.app.g.tech[9] = true;
    p.app.g.tutorial = 3;
    p.app.g.rigs = vec![1];
    p.app.g.hire(1).unwrap();
    p.draw((1200, 375));
    let action = p.app.hot.expect("next milestone");
    assert!(matches!(action, Repeat(0 | 1 | 8)));
    p.click(action);
    assert_eq!(p.app.page, Projects);
    assert!(p.app.g.passed(p.app.plan.kind));
    p.click(Start);
    assert!(p.app.playing());
}

/// The plans board, simulation and title bar should agree across a mouse trip
/// through finance, infrastructure and service settings.
#[test]
fn a_draft_survives_a_hardware_and_service_detour_and_can_run_beside_another() {
    let mut p = Player::new();
    p.app.g.cash = 30_000;
    p.app.g.tutorial = 2;
    p.app.g.hire(1).unwrap();
    p.click(Show(Reputation));
    assert_eq!(p.app.page, Reputation);
    p.click(Show(Home));
    p.click(Show(Projects));
    p.click(Select(0));
    p.click(Data(false));
    p.click(Deep(true));
    p.click(Show(Crew(None)));
    p.click(TogglePerson(p.app.g.team[1].name));
    p.click(UseTeam);
    assert_eq!(p.app.g.planning_team(), 1);
    p.click(Show(Home));
    p.visit(Serving, &[Priority]);
    p.click(Show(Compute));
    p.click(Show(Cards(0)));
    p.click(Bay(1));
    p.click(FitCard(1));
    assert_eq!(p.app.g.raw(), 3);
    p.click(Show(Home));
    p.click(Show(Projects));
    assert!(!p.app.plan.curated && p.app.plan.deep && p.app.g.priority);
    assert_eq!(p.app.g.planning_team(), 1);
    p.click(Start);
    p.click(Show(Projects));
    assert_eq!(p.app.page, Work);
    p.click(Show(Projects));
    assert_ne!(p.app.plan.kind, 0);
    p.click(Select(1));
    p.click(Start);
    assert_eq!(p.app.g.jobs().count(), 2);
    assert_eq!(p.app.g.idle_staff(), 0);
    assert!(p.app.g.valid_rosters());
    p.click(Show(Projects));
    p.click(Show(Crew(Some(0))));
    assert_eq!(p.app.squad, 1);
    p.click(UseTeam);
    p.click(Show(Home));
    for _ in 0..60 {
        if p.app.playing() {
            p.day();
            continue;
        }
        assert_eq!(p.app.page, Report);
        let r = p.app.g.run.as_ref().unwrap();
        if r.decision {
            let kind = r.plan.kind;
            let day = p.app.g.day;
            p.click(Show(Guide));
            assert_eq!(
                p.app.lesson.topic,
                if kind == 0 {
                    lesson::Topic::Spam
                } else {
                    lesson::Topic::Stock
                }
            );
            p.app.tick();
            if kind == 0 {
                p.app.key(27);
            } else {
                p.click(Show(Report));
            }
            assert_eq!((p.app.page, p.app.g.day), (Report, day));
            assert_eq!(kind, p.app.g.run.as_ref().unwrap().plan.kind);
            p.click(Review(true));
        } else {
            p.click(Ship(false));
            if p.app.g.run.is_none() {
                break;
            }
            if p.app.page == Home {
                p.click(Speed(1));
            }
        }
    }
    assert_eq!(&p.app.g.shipped[..2], &[1, 1]);
}

#[test]
fn public_research_reminder_reopens_the_paper_after_a_restart() {
    use frontier_lab::papers::TOPICS;
    let mut p = Player::new();
    p.app.g.next_event = 1000;
    p.click(Show(Research));
    p.click(Show(Paper(0)));
    p.click(WaitPaper(0));
    assert!(p.app.playing());
    p.app = App::new(serde_json::from_slice(&serde_json::to_vec(&p.app.g).unwrap()).unwrap());
    p.click(Speed(1));
    while p.app.playing() && p.app.g.day <= TOPICS[0].rival {
        p.day()
    }
    assert_eq!((p.app.page, p.app.g.day), (Paper(0), TOPICS[0].rival));
    p.click(ReadPaper(0));
    assert!(p.app.g.tech[0] && p.app.g.papers.watching.is_none());
}
