use super::*;

fn click(app: &mut App, canvas: &mut Canvas, x: i32, y: i32) {
    app.mouse = (x, y);
    app.hot = None;
    app.guide(canvas);
    app.act(app.hot.expect("missing academy control"));
}
fn select(app: &mut App, c: &mut Canvas, i: usize) {
    let group = TOPICS[i].page();
    if app.lesson.topic.page() != group {
        click(app, c, 222 + 114 * group as i32, 211);
    }
    click(app, c, 225, row_y(i) + 17);
    assert_eq!(app.lesson.topic, TOPICS[i]);
    assert_eq!(app.lesson.topic as usize, i);
}

// Use the same screen-space controls as a player. Every task must be
// achievable without a prior save, research points or a running company.
fn solve(app: &mut App, c: &mut Canvas) {
    let moves: &[(i32, i32)] = match app.lesson.topic {
        Topic::Spam => &[(1010, 430), (1190, 520)],
        Topic::Validation => &[(562, 410)],
        Topic::Memory => &[(644, 318), (1220, 317)],
        Topic::Queues => &[(840, 317), (1121, 318), (625, 318)],
        Topic::Stock => &[(1052, 314), (478, 319), (914, 318), (751, 318), (1190, 318)],
        Topic::Vision => &[(510, 489), (642, 310), (1120, 310), (554, 527)],
        Topic::Ocr => &[(1205, 312), (741, 312), (906, 312)],
        Topic::Speech => &[
            (1150, 548),
            (865, 285),
            (1150, 440),
            (1120, 285),
            (1150, 548),
        ],
        Topic::Voice => &[(488, 407), (1129, 407), (1045, 285), (620, 407), (928, 407)],
        Topic::Retrieval => &[
            (1160, 487),
            (835, 283),
            (1160, 410),
            (1130, 286),
            (1160, 343),
        ],
        Topic::Tokens => &[(622, 310), (1024, 311)],
        Topic::Training => &[
            (998, 516),
            (730, 291),
            (633, 517),
            (944, 289),
            (1013, 573),
            (1174, 290),
            (643, 574),
        ],
        Topic::Diffusion => &[(1006, 310), (737, 310), (1220, 310)],
        Topic::Decoding => &[(1220, 310), (620, 310), (1110, 310), (757, 310), (906, 310)],
        Topic::Openness => &[
            (545, 435),
            (725, 285),
            (832, 431),
            (936, 285),
            (1130, 434),
            (1160, 281),
            (1130, 434),
            (555, 545),
            (832, 545),
            (1122, 545),
        ],
        Topic::Structure => &[(641, 313), (1225, 315)],
        Topic::Agents => &[(1204, 315)],
        Topic::Feedback => &[
            (620, 307),
            (730, 485), // DPO. Prefer checking the missing date.
            (990, 308),
            (500, 485),
            (750, 543), // Reward confidence too strongly.
            (1112, 308),
            (501, 411),
            (1193, 489), // Match the warranty to a source.
        ],
        Topic::Reliability => &[
            (925, 390),
            (1049, 580), // One useful draft. Wrong return value.
            (990, 307),
            (1141, 390),
            (1190, 580), // Late approval.
            (1104, 307),
            (1141, 390),
            (903, 580), // Consent first.
        ],
        Topic::Evidence => &[(599, 571), (825, 289), (1100, 571), (1123, 290), (610, 567)],
    };
    for &(x, y) in moves {
        click(app, c, x, y);
    }
    app.mouse = (-1, -1);
    app.guide(c);
    assert!(
        app.lesson.completed(app.lesson.topic),
        "{:?}",
        app.lesson.topic
    );
}

#[test]
fn timed_voice_preview_and_caption_edits_do_not_advance_the_business() {
    let mut app = App::new(Game::default());
    let mut c = Canvas::new(W, H);
    let before = serde_json::to_vec(&app.g).unwrap();
    app.act(Show(Guide));
    select(&mut app, &mut c, Topic::Voice as usize);
    app.act(Explore(E::Preview));
    app.act(Explore(E::Script(1)));
    app.act(Explore(E::Pause(2)));
    app.reduced_motion = true;
    assert!(app.voice_ms.is_none());
    click(&mut app, &mut c, 1121, 336);
    assert!(app.effects(2.5));
    app.draw(&mut c, 0.);
    assert!(
        c.labels
            .iter()
            .any(|(_, s)| s.contains("Over time by 100 ms"))
    );
    assert!(app.effects(1.));
    assert!(app.voice_ms.is_none());
    assert!(!app.effects(0.2));
    click(&mut app, &mut c, 1121, 336);
    assert!(app.effects(0.2));
    app.act(Explore(E::Rate(2)));
    assert!(app.voice_ms.is_none());
    click(&mut app, &mut c, 1121, 336);
    select(&mut app, &mut c, Topic::Speech as usize);
    assert!(app.voice_ms.is_none());
    app.act(Explore(E::Preview));
    app.act(Explore(E::Clip(1)));
    app.draw(&mut c, 0.);
    assert!(!c.labels.iter().any(|(_, s)| s.contains("Dropped 'not'")));
    click(&mut app, &mut c, 1148, 548);
    app.draw(&mut c, 0.);
    assert!(
        c.labels
            .iter()
            .any(|(_, s)| s.contains("Dropped 'not'") && s.contains("'seven' became 'eleven'"))
    );
    assert_eq!(before, serde_json::to_vec(&app.g).unwrap());
}

#[test]
fn reliability_chart_and_review_leave_the_draft_and_old_badges_intact() {
    use crate::lesson::reliability::Trial;

    let mut app = App::new(Game::default());
    let mut c = Canvas::new(W, H);
    let topic = Topic::Reliability;
    let legacy = [1; 18];
    app.lesson.restore_badges(&legacy);
    assert_eq!(app.lesson.progress(topic), (0, 3));
    app.act(Show(Projects));
    app.act(Select(5));
    app.act(Show(Demo));
    let before = serde_json::to_vec(&app.g).unwrap();
    let plan = app.plan;
    app.act(Show(Guide));
    assert_eq!(app.lesson.topic, topic);
    assert!(app.lesson.preview[topic as usize]);
    app.draw(&mut c, 0.);
    for label in ["pass@3", "99.2%", "pass^3", "51.2%"] {
        assert!(c.labels.iter().any(|(_, s)| s == label));
    }
    click(&mut app, &mut c, 450, 309); // 50%
    click(&mut app, &mut c, 577, 474); // The chart itself selects k.
    assert_eq!(app.lesson.trial.runs, 2);
    app.draw(&mut c, 0.);
    for label in ["75.0%", "25.0%"] {
        assert!(c.labels.iter().any(|(_, s)| s == label));
    }
    click(&mut app, &mut c, 770, 310); // Copies
    app.draw(&mut c, 0.);
    assert_eq!(c.labels.iter().filter(|(_, s)| s == "50.0%").count(), 2);
    click(&mut app, &mut c, 660, 309); // Independent
    click(&mut app, &mut c, 566, 308); // 95%
    click(&mut app, &mut c, 781, 572); // Five attempts
    app.draw(&mut c, 0.);
    assert!(c.labels.iter().any(|(_, s)| s == ">99.9%"));
    click(&mut app, &mut c, 990, 307); // Refund
    click(&mut app, &mut c, 1141, 390);
    click(&mut app, &mut c, 903, 580); // Pass ignores late approval.
    assert_eq!(app.lesson.progress(topic), (0, 3));
    click(&mut app, &mut c, 1190, 580);
    assert_eq!(app.lesson.progress(topic), (1, 3));
    click(&mut app, &mut c, 1225, 309); // Reset
    assert_eq!(app.lesson.trial, Trial::default());
    assert!(app.lesson.solved_case(topic, 1));
    assert_eq!(&app.lesson.badges()[..legacy.len()], &legacy);
    app.key(27);
    assert_eq!(app.page, Demo);
    assert_eq!(app.plan, plan);
    assert_eq!(before, serde_json::to_vec(&app.g).unwrap());
}

#[test]
fn biased_votes_can_look_better_to_reviewers_and_worse_on_new_cases() {
    let mut app = App::new(Game::default());
    let mut c = Canvas::new(W, H);
    let topic = Topic::Feedback;
    let old = [1; 19];
    app.lesson.restore_badges(&old);
    assert_eq!(app.lesson.progress(topic), (0, 3));
    app.act(Show(Guide));
    select(&mut app, &mut c, topic as usize);
    app.act(Explore(E::Preview));
    click(&mut app, &mut c, 990, 308);
    click(&mut app, &mut c, 500, 485);
    app.draw(&mut c, 0.);
    for label in ["70.0%", "63.3%"] {
        assert!(c.labels.iter().any(|(_, s)| s == label));
    }
    assert_eq!(app.lesson.progress(topic), (0, 3));
    click(&mut app, &mut c, 750, 543);
    app.draw(&mut c, 0.);
    for label in ["85.7%", "48.8%", "+35.7 pts", "-26.2 pts"] {
        assert!(c.labels.iter().any(|(_, s)| s == label), "{label}");
    }
    assert_eq!(app.lesson.progress(topic), (1, 3));
    assert!(app.lesson.solved_case(topic, 1));
    click(&mut app, &mut c, 620, 307);
    app.draw(&mut c, 0.);
    assert!(c.labels.iter().any(|(_, s)| s == "48.8%"));
    click(&mut app, &mut c, 1225, 307);
    assert_eq!(app.lesson.progress(topic), (1, 3));
    assert_eq!(&app.lesson.badges()[..old.len()], &old);
}

#[test]
fn every_goal_is_reachable_from_the_beginning() {
    let mut app = App::new(Game::default());
    let mut c = Canvas::new(W, H);
    let before = serde_json::to_vec(&app.g).unwrap();
    for (i, topic) in TOPICS.into_iter().enumerate() {
        assert!(!app.lesson.completed(topic));
        select(&mut app, &mut c, i);
        if i > 0 {
            click(&mut app, &mut c, 855, 480)
        }
        solve(&mut app, &mut c);
    }
    assert!(TOPICS.iter().all(|&t| app.lesson.completed(t)));
    click(&mut app, &mut c, 222, 211);
    assert_eq!(app.lesson.topic, Topic::Openness);
    assert!(app.lesson.voice.meets_brief());
    click(&mut app, &mut c, 335, 211);
    assert_eq!(app.lesson.topic, Topic::Feedback);
    assert_eq!(before, serde_json::to_vec(&app.g).unwrap());
}

#[test]
fn readable_number_groups() {
    for (n, expected) in [
        (0, "0"),
        (999, "999"),
        (1_000, "1,000"),
        (33_558_528, "33,558,528"),
    ] {
        assert_eq!(grouped(n), expected);
    }
}

#[test]
fn previews_and_experiments_cannot_spend_or_modify_a_save() {
    let mut app = App::new(Game::default());
    let mut c = Canvas::new(W, H);
    let before = serde_json::to_vec(&app.g).unwrap();
    assert_eq!(app.academy_count(), 1);
    click(&mut app, &mut c, 1030, 430);
    assert_eq!(app.lesson.epoch, 1);
    click(&mut app, &mut c, 1210, 520);
    assert_eq!(app.lesson.errors(), (0, 1));
    for (i, topic) in TOPICS.into_iter().enumerate() {
        select(&mut app, &mut c, i);
        assert_eq!(app.lesson.topic, topic);
        if i > 0 {
            click(&mut app, &mut c, 855, 480);
            assert!(app.lesson.preview[i])
        }
        click(&mut app, &mut c, 1190, 175);
        assert!(app.lesson.notes);
        click(&mut app, &mut c, 1040, 175);
        assert!(!app.lesson.notes);
    }
    assert_eq!(app.academy_count(), 1);
    assert_eq!(before, serde_json::to_vec(&app.g).unwrap());
}
#[test]
fn lessons_are_relevant_as_the_player_progresses() {
    let mut app = App::new(Game::default());
    app.g.start(Plan::default()).unwrap();
    assert_eq!(app.academy_count(), 2);
    let run = app.g.run.as_mut().unwrap();
    run.stage = run.brief().phases.len() - 1;
    assert!(Availability::new(&app.g).ready(Topic::Openness));
    app.g.run = None;
    for (kind, topic) in [
        (2, Topic::Vision),
        (3, Topic::Speech),
        (14, Topic::Voice),
        (15, Topic::Ocr),
        (16, Topic::Retrieval),
        (17, Topic::Diffusion),
    ] {
        assert!(!Availability::new(&app.g).ready(topic));
        app.g.shipped[kind] = 1;
        assert!(Availability::new(&app.g).ready(topic));
    }
    assert!(!Availability::new(&app.g).ready(Topic::Reliability));
    for i in [5, 10] {
        app.g.shipped[i] = 1;
        assert!(Availability::new(&app.g).ready(Topic::Reliability));
        app.g.shipped[i] = 0;
    }
    assert!(!Availability::new(&app.g).ready(Topic::Decoding));
    app.g.tech[19] = true;
    assert!(Availability::new(&app.g).ready(Topic::Decoding));
    app.g.tech[19] = false;
    app.g.shipped.fill(1);
    assert_eq!(app.academy_count(), TOPICS.len());
}
#[test]
fn evidence_shortcuts_select_the_linked_project_and_preserve_the_draft() {
    let mut app = App::new(crate::tests::late_lab());
    let mut canvas = Canvas::new(W, H);
    app.act(Pilot(development::Command::Open(13)));
    assert_eq!(app.page, Experiments);
    app.draw(&mut canvas, 0.);
    assert!(app.buttons.iter().any(|b| b.1 == Show(Guide)));
    app.act(Show(Guide));
    assert_eq!((app.lesson.topic, app.lesson.claim), (Topic::Evidence, 2));
    app.key(27);
    assert_eq!(app.page, Experiments);

    app.act(Era(origins::Command::Project(12)));
    app.act(Era(origins::Command::Try));
    assert_eq!((app.lesson.topic, app.lesson.claim), (Topic::Evidence, 1));
    app.act(Show(Demo));
    app.act(Show(Guide));
    assert_eq!(app.lesson.claim, 2);

    app.g
        .start(Plan {
            kind: 11,
            ..Plan::default()
        })
        .unwrap();
    app.act(Show(Report));
    app.act(Show(Guide));
    assert_eq!((app.lesson.topic, app.lesson.claim), (Topic::Evidence, 0));
    assert_eq!(app.plan.kind, 13);
    assert_eq!(app.lesson.progress(Topic::Evidence), (0, 3));
}

#[test]
fn pilot_topics_stay_ready_after_the_pilot_finishes_without_a_release() {
    let mut lab = crate::tests::late_lab();
    lab.development = Default::default();
    lab.shipped.fill(0);
    assert!(!Availability::new(&lab).ready(Topic::Training));
    lab.start_pilot(13, lab.pilot_team(13), 0).unwrap();
    let active = Availability::new(&lab);
    assert!(active.ready(Topic::Training));
    assert!(!active.ready(Topic::Openness));
    let days = lab.development.active.unwrap().left;
    for _ in 0..days {
        lab.tick();
    }
    assert!(lab.development.active.is_none());
    assert_eq!(Availability::new(&lab).0, active.0);
}

#[test]
fn returning_learners_can_continue_a_partial_topic_in_a_fresh_lab() {
    let mut app = App::new(Game::default());
    let mut c = Canvas::new(W, H);
    let mut badges = [0; TOPICS.len()];
    badges[Topic::Ocr as usize] = 1;
    app.lesson.restore_badges(&badges);
    select(&mut app, &mut c, Topic::Ocr as usize);
    assert_eq!(app.lesson.badges(), badges);
    assert_eq!(app.academy_count(), 1);
    click(&mut app, &mut c, 741, 312);
    click(&mut app, &mut c, 906, 312);
    assert!(app.lesson.completed(Topic::Ocr));
    assert!(!app.lesson.preview[Topic::Ocr as usize]);
}
#[test]
#[ignore = "renders screenshots of each academy experiment and field note"]
fn academy_gallery() {
    let mut app = App::new(Game::default());
    let mut c = Canvas::new(W, H);
    app.page = Guide;
    let dir = std::env::temp_dir().join("academy-gallery");
    std::fs::create_dir_all(&dir).unwrap();
    for (name, t) in [("day-one", Topic::Spam), ("preview", Topic::Structure)] {
        app.act(Explore(E::Open(t)));
        c.rect(0, 0, W, H, NAVY);
        app.modal(&mut c, 0.);
        c.ppm(dir.join(format!("{name}.ppm")).to_str().unwrap())
            .unwrap();
    }
    app.g.shipped.fill(1);
    app.g.best.fill(98);
    for (i, topic) in TOPICS.into_iter().enumerate() {
        app.act(Explore(E::Open(topic)));
        app.act(Explore(E::Preview));
        for notes in [false, true] {
            app.act(Explore(E::Notes(notes)));
            c.rect(0, 0, W, H, NAVY);
            app.modal(&mut c, 0.);
            let path = dir.join(format!(
                "{:02}{}.ppm",
                i + 1,
                if notes { "-notes" } else { "" }
            ));
            c.ppm(path.to_str().unwrap()).unwrap();
        }
        app.act(Explore(E::Notes(false)));
        solve(&mut app, &mut c);
        c.rect(0, 0, W, H, NAVY);
        app.modal(&mut c, 0.);
        c.ppm(
            dir.join(format!("{:02}-solved.ppm", i + 1))
                .to_str()
                .unwrap(),
        )
        .unwrap();
    }
}
