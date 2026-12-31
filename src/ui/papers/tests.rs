use super::*;

fn screen(a: &mut App, c: &mut Canvas, page: Page) {
    a.act(Show(page));
    c.labels.clear();
    a.buttons.clear();
    a.modal(c, 0.);
    let overlap = |a: Rect, b: Rect| {
        (a.0 + a.2).min(b.0 + b.2) - a.0.max(b.0) > 1
            && (a.1 + a.3).min(b.1 + b.3) - a.1.max(b.1) > 2
    };
    for (i, (r, label)) in c.labels.iter().enumerate() {
        assert!(
            r.0 >= 140 && r.0 + r.2 <= 1300 && r.1 >= 60 && r.1 + r.3 <= 740,
            "{page:?}: {label}"
        );
        for (other, previous) in &c.labels[..i] {
            assert!(!overlap(*r, *other), "{page:?}: {previous} / {label}");
        }
    }
    for (i, (r, action)) in a.buttons.iter().enumerate() {
        for (other, previous) in &a.buttons[..i] {
            assert!(!overlap(*r, *other), "{page:?}: {previous:?} / {action:?}");
        }
    }
}

fn offers(a: &App, action: Action) -> bool {
    a.buttons.iter().any(|&(_, s)| s == action)
}

#[test]
fn paper_boards_link_every_topic_and_offer_the_right_actions() {
    let mut c = Canvas::new(W, H);
    let mut a = App::new(Game::default());
    for page in [Research, InferenceTech] {
        screen(&mut a, &mut c, page);
        assert!(offers(&a, Show(Roadmap)));
        for i in (0..TECH.len()).filter(|&i| folder(i) == page) {
            assert!(offers(&a, Show(Paper(i))));
        }
    }
    for (i, topic) in TOPICS.iter().enumerate() {
        a.g = Game::default();
        screen(&mut a, &mut c, Paper(i));
        assert!(!offers(&a, Study(i)));
        if let Some(p) = TECH[i].parent {
            assert!(offers(&a, Show(Paper(p))));
            assert!(!offers(&a, WaitPaper(i)));
            assert!(a.g.reminder_lock(i).is_some());
            a.g.tech[p] = true;
        }
        a.g.science = 30;
        screen(&mut a, &mut c, Paper(i));
        assert!(offers(&a, PaperStaff(0)) && offers(&a, WaitPaper(i)));
        assert!(topic.projects.iter().all(|&kind| offers(&a, Repeat(kind))));
        a.g.day = topic.rival;
        screen(&mut a, &mut c, Paper(i));
        assert!(offers(&a, ReadPaper(i)) && !offers(&a, WaitPaper(i)));
        a.g.papers.ready[i] = a.g.day;
        screen(&mut a, &mut c, Paper(i));
        assert!(offers(&a, PublishPaper(i)) && !offers(&a, ReadPaper(i)));
        a.g.publish_paper(i).unwrap();
        screen(&mut a, &mut c, Paper(i));
        assert!(topic.projects.iter().all(|&kind| offers(&a, Repeat(kind))));
    }
}

#[test]
fn authors_follow_people_across_slots_and_stopping_needs_confirmation() {
    let mut g = Game {
        cash: 160_000,
        science: 20,
        ..Game::default()
    };
    g.expand().unwrap();
    g.expand().unwrap();
    for role in [1, 2, 3, 4, 2, 1, 2] {
        g.hire(role).unwrap();
    }
    g.team.swap(1, 7);
    g.team[2].course = 2;
    g.selection = Some(1 << g.team[6].name);
    g.start(Plan::default()).unwrap();
    let mut a = App::new(g);
    let mut c = Canvas::new(W, H);
    screen(&mut a, &mut c, Paper(0));
    assert!(!offers(&a, PaperStaff(2)));
    assert!(!offers(&a, PaperStaff(6)));
    for slot in [0, 1, 2, 3, 4] {
        a.act(PaperStaff(slot));
    }
    let authors = [0, 1, 3]
        .iter()
        .fold(0, |mask, &i| mask | (1 << a.g.team[i].name));
    assert_eq!(a.paper_crew, authors);
    assert!(a.g.paper_days(0, a.paper_crew) < TOPICS[0].days);
    c.labels.clear();
    a.buttons.clear();
    a.modal(&mut c, 0.);
    assert!(offers(&a, Study(0)));
    a.act(Study(0));
    assert_eq!(a.g.paper_study(0).unwrap().staff, authors);
    screen(&mut a, &mut c, Paper(0));
    assert!(offers(&a, Show(StopPaper(0))) && !offers(&a, CancelPaper(0)));
    screen(&mut a, &mut c, StopPaper(0));
    assert!(offers(&a, CancelPaper(0)) && offers(&a, Show(Paper(0))));
    screen(&mut a, &mut c, Paper(3));
    for slot in [0, 1, 2, 3] {
        assert!(!offers(&a, PaperStaff(slot)));
    }
    assert!(offers(&a, PaperStaff(4)));
    a.act(PaperStaff(4));
    a.act(Study(3));
    assert_eq!(a.g.papers.active.len(), 2);
    assert_eq!(a.g.model_job(a.g.team[6].name), Some(0));
    assert_eq!(a.g.paper_assignment(4), Some(3));
}

#[test]
fn waiting_resumes_the_clock_without_spending_or_skipping_days() {
    let mut a = App::new(Game::default());
    let before = (a.g.cash, a.g.day, a.g.science);
    a.speed = 0;
    a.act(Show(Paper(0)));
    a.act(WaitPaper(0));
    assert_eq!((a.page, a.g.papers.watching, a.speed), (Home, Some(0), 1));
    assert_eq!((a.g.cash, a.g.day, a.g.science), before);
    a.act(Show(Paper(0)));
    a.act(WaitPaper(0));
    assert_eq!(a.g.papers.watching, None);
    assert_eq!(a.page, Paper(0));
}

#[test]
fn publication_and_free_reading_unlock_the_method_on_different_terms() {
    let mut c = Canvas::new(W, H);
    let mut writer = App::new(Game {
        science: TECH[0].price,
        next_event: 1000,
        ..Game::default()
    });
    screen(&mut writer, &mut c, Paper(0));
    writer.act(PaperStaff(0));
    writer.act(Study(0));
    assert!(writer.playing() && writer.g.staff_busy(0));
    let days = writer.g.paper_study(0).unwrap().days;
    for _ in 0..days {
        writer.tick();
    }
    assert!(!writer.g.staff_busy(0) && !writer.g.tech[0]);
    screen(&mut writer, &mut c, Paper(0));
    assert!(offers(&writer, PublishPaper(0)));
    writer.act(PublishPaper(0));
    assert!(writer.g.tech[0] && writer.g.paper_first(0));
    assert_eq!(writer.g.paper_bonus(TOPICS[0].projects[0]), FIRST_BONUS);

    let mut reader = App::new(Game {
        next_event: 1000,
        ..Game::default()
    });
    reader.act(Show(Paper(0)));
    reader.act(WaitPaper(0));
    reader.act(Show(Projects));
    reader.tick();
    assert_eq!(reader.g.day, 1);
    reader.act(Show(Home));
    for _ in 1..TOPICS[0].rival {
        reader.tick();
    }
    assert_eq!(reader.g.day, TOPICS[0].rival);
    assert!(!reader.playing() && !reader.g.tech[0]);
    assert_eq!(reader.g.papers.watching, None);
    screen(&mut reader, &mut c, Paper(0));
    assert!(offers(&reader, ReadPaper(0)));
    reader.act(ReadPaper(0));
    assert!(reader.g.tech[0] && !reader.g.paper_first(0));
    assert_eq!(reader.g.science, 0);
    assert_eq!(reader.g.paper_bonus(TOPICS[0].projects[0]), 0);
}

fn point(a: &mut App, c: &mut Canvas, rect: Rect, action: Action) {
    a.mouse = (rect.0 + rect.2 / 2, rect.1 + rect.3 / 2);
    a.draw(c, 0.);
    assert_eq!(a.hot, Some(action));
}

fn recommendation(a: &mut App, c: &mut Canvas, expected: Action) {
    screen(a, c, Research);
    let &(rect, action) = a
        .buttons
        .iter()
        .find(|b| (155..259).contains(&b.0.1))
        .expect("next action");
    assert_eq!(action, expected);
    point(a, c, rect, action);
}

#[test]
fn paper_previews_are_passive_and_a_first_delivery_is_one_click_away() {
    let mut a = App::new(Game::default());
    let mut c = Canvas::new(W, H);
    let state = serde_json::to_vec(&a.g).unwrap();
    for page in [Research, InferenceTech] {
        screen(&mut a, &mut c, page);
        for i in (0..TECH.len()).filter(|&i| folder(i) == page) {
            let rect = a
                .buttons
                .iter()
                .find(|(r, action)| r.1 >= 330 && *action == Show(Paper(i)))
                .unwrap()
                .0;
            point(&mut a, &mut c, rect, Show(Paper(i)));
            assert!(
                c.labels
                    .iter()
                    .any(|(r, text)| r.0 >= 915 && text == TECH[i].name)
            );
        }
    }
    recommendation(&mut a, &mut c, Repeat(0));
    assert_eq!(state, serde_json::to_vec(&a.g).unwrap());
    a.act(a.hot.unwrap());
    assert_eq!((a.page, a.plan.kind), (Projects, 0));
}

#[test]
fn a_draft_takes_priority_over_a_pin_and_survives_free_reading() {
    let mut a = App::new(Game {
        tutorial: 3,
        ..Game::default()
    });
    let mut c = Canvas::new(W, H);
    a.g.best[1] = BRIEFS[1].target;
    a.g.company.target = Some(8);
    recommendation(&mut a, &mut c, Show(Paper(9)));
    a.act(Repeat(4));
    a.act(Architecture(1));
    a.act(Method(1));
    let draft = a.plan;
    for i in [0, 1] {
        recommendation(&mut a, &mut c, Show(Paper(i)));
        a.g.day = a.g.paper_rival_day(i);
        recommendation(&mut a, &mut c, ReadPaper(i));
        a.act(a.hot.unwrap());
        assert_eq!((a.page, a.plan), (Projects, draft));
        assert!(a.g.tech[i]);
    }
    assert_eq!(a.g.pinned(), Some(8));
}

#[test]
fn publish_from_the_board_then_follow_any_of_five_linked_projects() {
    let mut a = App::new(Game::default());
    let mut c = Canvas::new(W, H);
    a.g.tech[0] = true;
    a.g.papers.ready[1] = a.g.day;
    recommendation(&mut a, &mut c, PublishPaper(1));
    a.act(a.hot.unwrap());
    assert!(a.g.tech[1]);
    assert_eq!(a.page, Research);
    assert_eq!(TOPICS[1].projects.len(), 5);
    for &kind in TOPICS[1].projects {
        let mut lab = App::new(a.g.clone());
        screen(&mut lab, &mut c, Paper(1));
        let &(r, action) = lab
            .buttons
            .iter()
            .find(|(r, action)| r.1 < 600 && *action == Repeat(kind))
            .unwrap();
        point(&mut lab, &mut c, r, action);
        lab.act(action);
        assert_eq!((lab.page, lab.plan.kind), (Projects, kind));
    }
}

#[test]
fn locked_papers_link_to_the_first_missing_step_and_reminders_use_the_saved_calendar() {
    let mut a = App::new(Game::default());
    let mut c = Canvas::new(W, H);
    screen(&mut a, &mut c, Paper(14));
    for earlier in [0, 1, 11, 12, 13] {
        let action = Show(Paper(earlier));
        let &(r, _) = a.buttons.iter().find(|b| b.1 == action).unwrap();
        point(&mut a, &mut c, r, action);
    }
    a.g.tech[0] = true;
    a.g.tech[1] = true;
    a.g.papers.original_schedule = true;
    let day = a.g.paper_rival_day(2);
    screen(&mut a, &mut c, Paper(2));
    assert!(c.labels.iter().any(|(_, s)| s == &format!("Day {day}")));
    a.act(WaitPaper(2));
    assert!(a.toast.contains(&format!("day {day}")));
    screen(&mut a, &mut c, Research);
    assert!(
        c.labels
            .iter()
            .any(|(_, s)| s.contains(&format!("day {day}")))
    );
    a.g.day = day;
    screen(&mut a, &mut c, Paper(2));
    assert!(offers(&a, ReadPaper(2)));
}

#[test]
fn a_paper_blocking_a_draft_points_to_an_affordable_project_for_rp() {
    let mut a = App::new(Game::default());
    let mut c = Canvas::new(W, H);
    a.act(Repeat(2));
    assert_eq!(a.g.requires(a.plan.kind), Some(0));
    screen(&mut a, &mut c, Paper(0));
    let &(rect, action) = a
        .buttons
        .iter()
        .find(|b| matches!(b.1, PreviewPlan(_)))
        .unwrap();
    assert!(offers(&a, WaitPaper(0)));
    point(&mut a, &mut c, rect, action);
    a.act(action);
    assert_eq!(a.page, Projects);
    assert_eq!(a.plan.kind, 0);
    let q = a.g.forecast(a.plan);
    assert!(q.can_pass && q.reserve <= i64::from(a.g.cash));
    let project = a.plan;
    screen(&mut a, &mut c, Paper(0));
    assert!(offers(&a, Show(Projects)));
    a.act(Show(Projects));
    assert_eq!(a.plan, project);
}

#[test]
fn transformer_briefs_are_clickable_before_and_during_writing() {
    let mut lab = Game {
        science: TECH[1].price,
        ..Default::default()
    };
    lab.tech[0] = true;
    let mut c = Canvas::new(W, H);
    for writing in [false, true] {
        if writing {
            lab.begin_paper(1, 1 << lab.team[0].name).unwrap();
        }
        for &kind in TOPICS[1].projects {
            let mut a = App::new(lab.clone());
            screen(&mut a, &mut c, Paper(1));
            let action = Repeat(kind);
            let &(r, _) = a.buttons.iter().find(|b| b.1 == action).unwrap();
            point(&mut a, &mut c, r, action);
            a.act(action);
            assert_eq!((a.page, a.plan.kind), (Projects, kind));
            assert_eq!(a.g.paper_study(1).is_some(), writing);
        }
    }
}
