use super::*;
use frontier_lab::sim::Plan;
use serde_json::{Value, json};
fn parse(value: Value) -> io::Result<Game> {
    decode(&serde_json::to_vec(&value).unwrap())
}
#[test]
fn monitoring_preserves_old_terms_and_rejects_invalid_age_records() {
    let mut data: Value =
        serde_json::from_slice(include_bytes!("../../tests/data/frontier-v2-campus.json")).unwrap();
    data["apis"][0]["age"] = json!(80);
    let mut lab = parse(data).unwrap();
    assert_eq!(lab.apis[0].paying_days(&lab), 154 - 80);
    let kind = lab.apis[0].kind;
    lab.unmonitored_age[kind] = 30;
    let loaded = decode(&serde_json::to_vec(&lab).unwrap()).unwrap();
    assert_eq!(loaded.apis[0].paying_days(&loaded), 154 - 80 - 30);
    let good = serde_json::to_value(&lab).unwrap();
    for invalid in [-1, 81] {
        let mut value = good.clone();
        value["unmonitored_age"][kind] = json!(invalid);
        assert!(parse(value).is_err());
    }
    let mut orphan = good.clone();
    orphan["apis"] = json!([]);
    assert!(parse(orphan).is_err());
    let mut inactive = good;
    inactive["tech"][8] = json!(false);
    assert!(parse(inactive).is_err());
}

#[test]
fn older_labs_keep_paper_access_priority_and_signed_dates() {
    let mut g = Game {
        version: 3,
        day: 250,
        ..Game::default()
    };
    g.tech.fill(true);
    g.papers.read[7] = 246;
    g.papers.published[4] = 249;
    let mut v = serde_json::to_value(&g).unwrap();
    v["papers"]
        .as_object_mut()
        .unwrap()
        .remove("original_schedule");
    let lab = parse(v.clone()).unwrap();
    assert_eq!(lab.version, 4);
    assert_eq!(lab.paper_rival_day(7), 246);
    assert_eq!(lab.papers.read[7], 246);
    assert!(!lab.paper_first(4));
    let resumed = decode(&serde_json::to_vec(&lab).unwrap()).unwrap();
    assert_eq!(resumed.paper_end(4), 248 + frontier_lab::papers::GRACE_DAYS);
    assert_eq!(Game::default().paper_rival_day(7), 369);
    v["papers"]["read"][7] = json!(245);
    assert!(parse(v).is_err());
}

#[test]
fn an_active_experiment_can_be_saved_and_a_bad_record_cannot_start_a_run() {
    let mut g = crate::tests::late_lab();
    g.development = Default::default();
    let staff = g.pilot_team(13);
    g.start_pilot(13, staff, 1).unwrap();
    let v = serde_json::to_value(&g).unwrap();
    let resumed = parse(v.clone()).unwrap();
    let active = resumed.development.active.unwrap();
    assert_eq!(active.staff, staff);
    assert_eq!(active.result.kind, 13);
    for (key, value) in [("left", 0), ("cu", -1), ("staff", 0)] {
        let mut bad = v.clone();
        bad["development"]["active"][key] = json!(value);
        assert!(parse(bad).is_err(), "{key}");
    }
    for (key, value) in [
        ("kind", 1234),
        ("method", 3),
        ("step", 999),
        ("saved", i32::MAX),
    ] {
        let mut bad = v.clone();
        bad["development"]["active"]["result"][key] = json!(value);
        assert!(parse(bad).is_err(), "{key}");
    }
    let mut g = crate::tests::late_lab();
    g.start(Plan {
        kind: 13,
        ..Plan::default()
    })
    .unwrap();
    let mut v = serde_json::to_value(&g).unwrap();
    assert!(parse(v.clone()).is_ok());
    v["run"]["due"] = json!(i32::MIN);
    assert!(parse(v).is_err());
}
#[test]
fn reminders_survive_loading_and_must_refer_to_an_unknown_paper() {
    let mut g = Game::default();
    g.papers.watching = Some(0);
    let v = serde_json::to_value(&g).unwrap();
    assert_eq!(parse(v.clone()).unwrap().papers.watching, Some(0));
    let mut bad = v.clone();
    bad["papers"]["watching"] = json!(9999);
    assert!(parse(bad).is_err());
    let mut known = v;
    known["tech"][0] = json!(true);
    assert!(parse(known).is_err());
}
#[test]
fn v2_companies_resume_with_named_teams_and_working_infrastructure() {
    let campus = decode(include_bytes!("../../tests/data/frontier-v2-campus.json")).unwrap();
    assert!(campus.won && campus.valid_infrastructure() && campus.valid_rosters());
    assert_eq!(
        (campus.cash, campus.day, campus.team.len()),
        (1_578_522, 481, 8)
    );
    assert_eq!(campus.apis.len(), 2);
    let trial = decode(include_bytes!("../../tests/data/frontier-v2-trial.json")).unwrap();
    let r = trial.run.as_ref().unwrap();
    assert!(r.decision && !r.legacy_crew);
    assert_eq!(r.staff.count_ones(), 8);
    assert_eq!(trial.idle_staff(), 0);
    let course = decode(include_bytes!("../../tests/data/frontier-v2-course.json")).unwrap();
    assert!(course.run.as_ref().unwrap().legacy_crew);
    assert!(course.team[0].course > 0);
    assert!(course.valid_rosters());
}
#[test]
fn corrupted_assignments_cannot_overlap_or_award_extra_practice() {
    let mut g = Game {
        cash: 50_000,
        ..Game::default()
    };
    g.hire(1).unwrap();
    g.selection = Some(1);
    g.start(Plan::default()).unwrap();
    g.start(Plan {
        kind: 1,
        ..Default::default()
    })
    .unwrap();
    let value = serde_json::to_value(&g).unwrap();
    parse(value.clone()).unwrap();
    for (key, replacement) in [
        ("/run/staff", json!(0)),
        ("/run/staff", json!(1)),
        ("/run/staff", json!(1u32 << 30)),
        ("/run/plan/kind", json!(0)),
        ("/parallel/0/practice_days/0", json!(13)),
        ("/parallel/0/credited_days/0", json!(1)),
        ("/team/1/career/ranks/2", json!(9)),
        ("/team/1/career/studying", json!(666)),
        ("/team/1/career/premium", json!(200_000)),
        ("/team/1/career/visit", json!("Press")),
        ("/team/1/career/xp/2", json!(5000)),
        ("/team/0/name", json!(20)),
    ] {
        let mut bad = value.clone();
        *bad.pointer_mut(key).unwrap() = replacement;
        assert!(parse(bad).is_err(), "{key}");
    }
    let mut solo = Game::default();
    solo.start(Plan::default()).unwrap();
    let mut bad = serde_json::to_value(solo).unwrap();
    bad["run"]["staff"] = 0.into();
    assert!(parse(bad).is_err());
}
#[test]
fn completed_original_release_keeps_the_entire_business() {
    let data = include_bytes!("../../tests/data/frontier-v1.json");
    let restored = decode(data).unwrap();
    assert_eq!(
        (restored.day, restored.cash, restored.office),
        (230, 34989, 2)
    );
    assert_eq!(
        (restored.completed(), restored.library.models.len()),
        (8, 8)
    );
    assert_eq!((restored.team.len(), restored.apis.len()), (6, 2));
    assert!(!restored.won && restored.library.valid(&restored));
    // The first six legacy projects open the OCR brief for immediate play.
    // Dispatch planning still needs research.
    assert_eq!(restored.goal(), 15);
    assert_eq!(restored.lock(restored.goal()), None);
    assert_eq!(restored.requires(8), Some(9));
    let mut resumed = decode(&serde_json::to_vec(&restored).unwrap()).unwrap();
    resumed.tick();
    assert_eq!(resumed.day, 231);
}
#[test]
fn old_campaign_snapshots_survive_migration() {
    let folder = env::var_os("FRONTIER_V1_SNAPSHOTS").unwrap_or_else(|| "tests/data".into());
    let mut n = 0;
    for item in fs::read_dir(folder).unwrap() {
        let path = item.unwrap().path();
        if path.extension().is_none_or(|e| e != "json") {
            continue;
        }
        let bytes = fs::read(&path).unwrap();
        let doc: Value = serde_json::from_slice(&bytes).unwrap();
        let game = decode(&bytes).unwrap_or_else(|e| panic!("{} {e}", path.display()));
        assert_eq!(game.cash, doc["cash"].as_i64().unwrap() as i32);
        assert_eq!(game.day, doc["day"].as_i64().unwrap() as i32);
        let mut restored = decode(&serde_json::to_vec(&game).unwrap()).unwrap();
        for _ in 0..512 {
            if restored.run.is_none() {
                break;
            }
            if let Some(i) = restored.pay_due() {
                restored.settle_pay(i, true).unwrap();
                continue;
            }
            if restored.event.is_some() {
                restored.resolve(false).unwrap();
                continue;
            }
            let r = restored.run.as_ref().unwrap();
            if r.decision {
                restored.review(false).unwrap();
            } else if r.post_review {
                restored.post_train(false).unwrap();
            } else if r.phase() == 6 {
                restored.release(false).unwrap();
            } else {
                restored.tick();
            }
        }
        assert!(restored.run.is_none(), "{}", path.display());
        n += 1;
    }
    assert!(n > 0);
    println!("Verified {n} legacy company snapshots");
}
#[test]
fn fullscreen_default_preserves_an_explicit_windowed_choice() {
    let mut app = crate::App::new(Game::default());
    assert!(app.screen);
    let missing = std::env::temp_dir().join(format!(
        "lab-display-{}-{}.json",
        std::process::id(),
        crate::fresh_lab().seed
    ));
    assert!(Preferences::read(&missing).unwrap().fullscreen);
    let old: Preferences = serde_json::from_value(json!({"sound": false})).unwrap();
    old.apply(&mut app);
    assert!(app.screen && !app.sound);
    // A transient driver fallback must not change the launch preference
    // when another setting is subsequently saved.
    app.screen = false;
    app.sound = true;
    assert!(old.changes(&app, true).unwrap().fullscreen);
    let windowed: Preferences = serde_json::from_value(json!({"fullscreen": false})).unwrap();
    windowed.apply(&mut app);
    assert!(!app.screen);
    app.key(1073741892); // F11
    let restored = windowed.changes(&app, app.screen).unwrap();
    assert!(restored.fullscreen);
}

#[test]
fn academy_progress_and_accessibility_outlive_companies() {
    use crate::{App, ui::Action};
    let path = std::env::temp_dir().join(format!("lab-pref-{}.json", std::process::id()));
    let mut app = App::new(Game::default());
    app.lesson.restore_badges(&[1, 1, 1]);
    app.act(Action::Sound);
    app.act(Action::Screen);
    app.act(Action::Motion);
    let prefs = Preferences::capture(&app);
    assert!(!prefs.sound && !prefs.fullscreen && prefs.reduced_motion);
    assert_eq!(prefs.badges[0], 1);
    app.act(Action::Restart);
    assert!(prefs.changes(&app, app.screen).is_none());
    prefs.write(&path).unwrap();
    let mut resumed = App::new(Game::default());
    assert!(prefs.changes(&resumed, resumed.screen).is_some());
    Preferences::read(&path).unwrap().apply(&mut resumed);
    assert!(prefs.changes(&resumed, resumed.screen).is_none());
    fs::remove_file(path).unwrap();
}
#[test]
fn original_lab_migrates_during_review() {
    let mut g = Game::default();
    g.start(Plan {
        curated: true,
        ..Default::default()
    })
    .unwrap();
    while !g.paused() {
        g.tick()
    }
    let mut old = serde_json::to_value(&g).unwrap();
    old["version"] = 1.into();
    for (name, n) in [("best", 8), ("shipped", 8), ("tech", 9)] {
        old[name].as_array_mut().unwrap().truncate(n)
    }
    for name in [
        "tutorial",
        "fitout",
        "market",
        "pending_event",
        "cleared",
        "first",
        "publications",
        "reports",
        "published",
    ] {
        old.as_object_mut().unwrap().remove(name);
    }
    for name in ["spent", "discount", "assurance", "round", "revisions"] {
        old["run"].as_object_mut().unwrap().remove(name);
    }
    old["run"]["plan"].as_object_mut().unwrap().remove("arch");
    let mut restored = parse(old).unwrap();
    assert_eq!(restored.version, 4);
    assert_eq!(restored.cash, g.cash);
    assert_eq!(restored.tutorial, 2);
    assert!(restored.run.as_ref().unwrap().decision);
    restored.review(true).unwrap();
    while !restored.paused() {
        restored.tick()
    }
    restored.release(false).unwrap();
    assert!(restored.passed(0));
}
#[test]
fn failed_writes_leave_existing_files_and_no_temporary_copy() {
    let folder = env::temp_dir().join(format!("lab-write-{}", stamp()));
    let path = folder.join("lab.json");
    create(&path, b"original").unwrap();
    assert_eq!(
        create(&path, b"changed").unwrap_err().kind(),
        io::ErrorKind::AlreadyExists
    );
    let blocked = folder.join("preferences.json");
    fs::create_dir(&blocked).unwrap();
    assert!(replace(&blocked, b"settings").is_err());
    assert_eq!(fs::read(&path).unwrap(), b"original");
    assert!(blocked.is_dir());
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 2);
    fs::remove_dir_all(folder).unwrap();
}
#[test]
fn recovery_respects_newer_files_and_preserves_damaged_ones() {
    let temp = env::temp_dir().join(format!(
        "lab-recovery-{}-{}",
        std::process::id(),
        crate::fresh_lab().seed
    ));
    fs::create_dir(&temp).unwrap();
    let file = temp.join("lab.json");
    let future = br#"{"version":307}"#;
    fs::write(&file, future).unwrap();
    assert!(resume(&file).is_err());
    assert_eq!(fs::read(&file).unwrap(), future);
    let broken = br#"{"version":2,"summary":"power cut"#;
    fs::write(&file, broken).unwrap();
    let clean = resume(&file).unwrap();
    assert_eq!(clean.g.cash, 4200);
    assert!(clean.toast.contains("backed up"));
    let backup = fs::read_dir(&temp).unwrap().next().unwrap().unwrap().path();
    assert_eq!(backup.extension().unwrap(), "bak");
    replace(&file, &serde_json::to_vec(&clean.g).unwrap()).unwrap();
    assert_eq!(resume(&file).unwrap().g.seed, clean.g.seed);
    assert_eq!(fs::read(backup).unwrap(), broken);
    fs::remove_dir_all(temp).unwrap();
}
#[test]
fn malformed_files_are_rejected_before_any_indexing() {
    let mut g = Game::default();
    g.start(Plan::default()).unwrap();
    let mut v = serde_json::to_value(&g).unwrap();
    v["version"] = json!(50);
    assert_eq!(
        parse(v.clone()).unwrap_err().kind(),
        io::ErrorKind::Unsupported
    );
    v["version"] = 2.into();
    for key in [
        "/market/units",
        "/streaks/0",
        "/run/round",
        "/run/stage",
        "/run/plan/arch",
        "/run/plan/recipe",
        "/company/logo",
        "/run/plan/kind",
        "/team/0/name",
        "/office",
        "/pending_event",
        "/event",
        "/tutorial",
    ] {
        let mut bad = v.clone();
        *bad.pointer_mut(key).unwrap() = 999.into();
        assert_eq!(
            parse(bad).unwrap_err().kind(),
            io::ErrorKind::InvalidData,
            "{key}"
        );
    }
    parse(v).unwrap();
}

#[test]
fn v3_keeps_concurrent_staff_reviews_and_running_contracts() {
    use frontier_lab::development::Assistant;
    let mut parallel =
        decode(include_bytes!("../../tests/data/frontier-v3-parallel.json")).unwrap();
    assert_eq!(
        (parallel.jobs().count(), parallel.papers.active.len()),
        (3, 2)
    );
    let old = parallel
        .jobs()
        .map(|run| (run.plan, run.staff, run.due))
        .collect::<Vec<_>>();
    assert!(parallel.valid_rosters());
    assert!(
        parallel
            .jobs()
            .all(|run| !run.first_build && run.helper == Assistant::Off)
    );
    parallel.set_helper(Assistant::Agent).unwrap();
    let resumed = decode(&serde_json::to_vec(&parallel).unwrap()).unwrap();
    assert_eq!(resumed.development.helper, Assistant::Agent);
    assert!(resumed.jobs().all(|r| r.helper == Assistant::Off));
    assert_eq!(
        resumed
            .jobs()
            .map(|r| (r.plan, r.staff, r.due))
            .collect::<Vec<_>>(),
        old
    );

    let revision = decode(include_bytes!("../../tests/data/frontier-v3-revision.json")).unwrap();
    let run = revision.run.as_ref().unwrap();
    assert_eq!((run.plan.kind, run.round, run.due), (11, 2, 181));
    assert!(run.decision && revision.review_outcomes().is_some());
    assert!(revision.passed(10) && !revision.needs_program(10));
    assert!(revision.needs_program(12));
    let audit = decode(include_bytes!("../../tests/data/frontier-v3-audit.json")).unwrap();
    assert!(audit.run.as_ref().unwrap().audit);
    let service = decode(include_bytes!("../../tests/data/frontier-v3-service.json")).unwrap();
    assert!(service.won && service.cycle == 1 && service.apis.len() == 4);
    assert!(service.run.as_ref().unwrap().decision);
}

#[test]
fn a_stale_discount_is_repriced_before_the_first_review() {
    let mut g = Game::default();
    g.start(Plan::default()).unwrap();
    while !g.paused() {
        g.tick();
    }
    assert!(g.run.as_ref().unwrap().decision);
    g.published[1] = true;
    let loaded = decode(&serde_json::to_vec(&g).unwrap()).unwrap();
    let waiting = loaded.run.as_ref().unwrap();
    assert_eq!(waiting.discount, 3);
    assert_eq!(waiting.review_cost(), 87);
    assert_eq!(loaded.day, g.day);
}
