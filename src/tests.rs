use super::*;
use ui::{Action::*, Page::*, TABS};
mod captures;
#[path = "../tests/pilots/mod.rs"]
pub(crate) mod pilots;
mod service;

pub(crate) fn prove_design(g: &mut Game, kind: usize, arch: usize) {
    // Prepare the notebook of a late-game screenshot fixture without moving
    // its date, payroll, publications or the API ages used by other panels.
    let mut lab = g.clone();
    lab.next_event = 99_999;
    while lab.needs_program(kind) {
        let staff = lab.pilot_team(kind);
        let method = pilots::choose(&lab, kind, staff, arch);
        lab.start_pilot(kind, staff, method).unwrap();
        while lab.development.active.is_some() {
            assert!(!lab.paused());
            lab.tick();
        }
        if lab.pay_due().is_some() {
            lab.match_all_offers().unwrap();
        }
    }
    g.development = lab.development;
}

#[test]
fn lesson_trains_and_threshold_changes_predictions() {
    let mut a = App::new(Game::default());
    let loss = a.lesson.loss();
    for _ in 0..16 {
        a.act(Learn)
    }
    assert!(a.lesson.loss() < loss * 0.5);
    assert!(a.lesson.predict(0, 0) < 0.1 && a.lesson.predict(3, 3) > 0.9);
    let p = a.lesson.predict(2, 2);
    a.act(Threshold(100));
    assert_eq!(a.lesson.threshold, 90);
    assert_eq!(a.lesson.predict(2, 2), p);
    a.act(Rewind);
    assert_eq!(a.lesson.loss(), loss);
}

pub(crate) fn late_lab() -> Game {
    use frontier_lab::catalog::*;
    let mut g = Game {
        cash: 1_820_000,
        science: 38,
        rep: 85,
        tutorial: 3,
        day: 423,
        next_event: 1000,
        ..Game::default()
    };
    g.tech.fill(true);
    g.expand().unwrap();
    g.expand().unwrap();
    for r in [1, 2, 3, 4, 1, 3, 2] {
        g.hire(r).unwrap();
    }
    for (i, p) in g.team.iter_mut().enumerate() {
        p.level = if matches!(i, 0 | 3 | 4) { 4 } else { 3 };
    }
    for i in [0, 1, 3] {
        g.construct(i).unwrap();
    }
    for &id in &ORDER {
        if id == 13 {
            continue;
        }
        g.best[id] = BRIEFS[id].target + 1;
        g.cleared[id] = true;
        g.shipped[id] = 1;
        g.library.remember(frontier_lab::community::Version {
            kind: id,
            score: g.best[id],
            number: 1,
            day: 300,
            arch: 0,
            student: false,
            assurance: 98,
        });
    }
    g.upgrade_feed().unwrap();
    g.upgrade_feed().unwrap();
    for (i, k) in [6, 5, 5, 4, 3, 3].into_iter().enumerate() {
        g.buy(k, i).unwrap();
    }
    for i in [0, 1, 15, 2, 5, 17, 8] {
        g.open_archive(i).unwrap();
    }
    for i in [3, 14, 4, 5] {
        g.apis.push(frontier_lab::sim::Api {
            kind: i,
            score: 89,
            student: i == 4,
            arch: 0,
            compact: false,
            price: 1,
            age: 70 - i as i32 * 3,
        });
    }
    prove_design(&mut g, 13, 1);
    g.history = (0..60)
        .map(|i| g.cash - 61000 + i * 1000 - (i % 11) * 2245)
        .collect();
    g
}

pub(super) fn review_week() -> Game {
    let mut lab = Game {
        cash: 145_000,
        office: 2,
        tutorial: 3,
        next_event: 500,
        science: 37,
        ..Game::default()
    };
    for (role, track) in [(1, 0), (4, 2), (2, 2), (3, 1), (4, 2), (1, 1), (3, 2)] {
        lab.recruit(role, track).unwrap();
    }
    for _ in 0..2 {
        for i in 1..lab.team.len() {
            lab.teach(i).unwrap();
        }
        for _ in 0..lab.course_days() {
            lab.tick();
        }
    }
    assert_eq!(
        lab.team
            .iter()
            .filter(|p| p.requested_raise().is_some())
            .count(),
        7
    );
    lab
}

fn snap(a: &mut App, c: &mut Canvas, label: &str) {
    a.timer = 0.;
    a.confetti = 0.;
    a.draw(c, SNAPSHOT_TIME);
    let path = std::env::temp_dir().join(format!("lab-{label}.ppm"));
    c.ppm(path).unwrap();
}
pub(crate) fn program_lab(kind: usize) -> Game {
    let mut lab = late_lab();
    lab.development = Default::default();
    lab.best[kind] = 0;
    lab.cleared[kind] = false;
    lab
}

fn service_planning(c: &mut Canvas, shots: bool) {
    let mut lab = late_lab();
    lab.won = true;
    lab.cycle = 18;
    lab.wins = 12;
    lab.day = 1560;
    lab.deadline = lab.day + 60;
    lab.next_event = lab.day + 200;
    lab.apis.clear();
    lab.shipped[13] = 1;
    lab.best[13] = 99;
    lab.cleared[13] = true;
    let mut a = App::new(lab);
    let mut check = |a: &mut App, label| {
        if shots {
            snap(a, c, label)
        } else {
            a.draw(c, SNAPSHOT_TIME);
        }
    };
    assert_eq!(a.g.contract_name(), "Small devices");
    a.act(Repeat(9));
    a.act(Data(true));
    a.act(Deep(true));
    check(&mut a, "contract-plan");
    a.act(Architecture(1));
    check(&mut a, "contract-state-space");
    a.act(Architecture(0));
    a.act(Start);
    for _ in 0..40 {
        if !a.playing() {
            break;
        }
        a.tick();
    }
    assert!(a.g.run.as_ref().unwrap().post_review);
    check(&mut a, "contract-choice");
    let t = a.g.contract_targets(a.plan).unwrap();
    assert_eq!(a.g.checkpoint_outcomes(Some(t)), Some([false, true]));
    a.act(Distill(true));
    for _ in 0..40 {
        if a.playing() {
            a.tick();
            continue;
        }
        if a.g.run.as_ref().unwrap().decision {
            a.act(Review(true));
            continue;
        }
        break;
    }
    check(&mut a, "contract-release");
    a.act(Ship(true));
    a.act(Show(Contract));
    assert_eq!(a.g.apis.len(), 1);
    assert!(!a.g.contract_ready());
    check(&mut a, "contract-speed");
    a.act(Show(TestSetup(0)));
    a.act(TrialPrecision);
    a.act(TrialSwitch(1));
    a.act(TrialSwitch(5));
    check(&mut a, "contract-tune");
    a.act(TrialApply);
    a.act(Show(Contract));
    check(&mut a, "contract-ready");
    assert!(a.g.contract_ready(), "{}", a.g.contract_status());
    assert!(a.buttons.iter().any(|b| b.1 == AwaitSettlement));
}
#[test]
fn a_small_device_contract_can_be_planned_and_tested_before_launch() {
    service_planning(&mut Canvas::new(W, H), false);
}

#[test]
#[ignore = "development screenshot gallery"]
fn gallery() {
    captures::gallery()
}

#[test]
#[ignore = "look development"]
fn rooms() {
    let mut a = App::new(Game::default());
    let mut c = Canvas::new(W, H);
    a.g.cash = 780_000;
    a.g.tech.fill(true);
    for office in 0..3 {
        if office > 0 {
            a.g.expand().unwrap();
        }
        for n in a.g.team.len()..=frontier_lab::catalog::DESKS[office] {
            if n > a.g.team.len() {
                a.g.hire((n - 1) % 4 + 1).unwrap();
            }
            if n > 1 {
                a.g.rigs = (0..frontier_lab::catalog::SLOTS[office])
                    .map(|j| (j + office + 1).min(6))
                    .collect();
            }
            a.g.fitout = std::array::from_fn(|j| n > 1 && j <= office);
            a.stage.draw(&mut c, &a.g, 0., false, (-100, -100));
            c.ppm(std::env::temp_dir().join(format!("labroom{office}{n}.ppm")))
                .unwrap();
        }
    }
}

// Exercise every menu at both ends of the company lifecycle. This catches
// obscured controls and dynamic labels that grow wider than the available space.
#[test]
fn interface_layout() {
    use lesson::{Experiment as E, TOPICS};
    let mut c = Canvas::new(W, H);
    let mut issues = std::collections::BTreeSet::new();
    let mut inspect = |a: &mut App| {
        a.timer = 0.;
        a.confetti = 0.;
        a.mouse = (-1, -1);
        a.draw(&mut c, 1.35);
        let page = a.page;
        let intersection = |a: Rect, b: Rect| {
            let w = (a.0 + a.2).min(b.0 + b.2) - a.0.max(b.0);
            let h = (a.1 + a.3).min(b.1 + b.3) - a.1.max(b.1);
            w > 1 && h > 2
        };
        for (j, (r, label)) in c.labels.iter().enumerate() {
            if matches!(
                page,
                Experiments | Assistants | Origins | Projects | Training | ComparePlans
            ) && label.ends_with("...")
            {
                issues.insert(format!("{page:?} clipped decision text: {label}"));
            }
            if r.0 < 0 || r.0 + r.2 > W || r.1 < 0 || r.1 + r.3 > H {
                issues.insert(format!("{page:?} label outside canvas: {label}"));
            }
            for (other, s) in &c.labels[..j] {
                if intersection(*r, *other) {
                    issues.insert(format!(
                        "{page:?} ({}, {}) {s:?} overlaps {label:?}",
                        r.0, r.1
                    ));
                }
            }
        }
        for (i, &(r, action)) in a.buttons.iter().enumerate() {
            if matches!(action, Focus(_)) {
                continue;
            }
            if r.0 < 0 || r.1 < 0 || r.0 + r.2 > W || r.1 + r.3 > H {
                issues.insert(format!("{page:?} button outside canvas: {action:?}"));
            }
            for &(other, previous) in &a.buttons[..i] {
                if !matches!(previous, Focus(_)) && previous != action && intersection(other, r) {
                    issues.insert(format!(
                        "{page:?} buttons {previous:?} and {action:?} overlap"
                    ));
                }
            }
        }
    };
    for kind in frontier_lab::catalog::ORDER {
        use ui::development::Command::*;
        if frontier_lab::development::program(kind).is_none() {
            continue;
        }
        let mut lab = program_lab(kind);
        prove_design(&mut lab, kind, 1);
        let mut a = App::new(lab);
        a.act(Pilot(Open(kind)));
        inspect(&mut a);
        while a.g.development.notebook.pop().is_some() {
            a.act(Pilot(Open(kind)));
            for method in 0..3 {
                a.act(Pilot(Propose(method)));
                inspect(&mut a);
            }
            a.act(Show(Assistants));
            inspect(&mut a);
            a.key(27);
            assert_eq!(a.page, Experiments);
        }
    }
    let mut offers = App::new(review_week());
    inspect(&mut offers);
    for i in 1..offers.g.team.len() {
        offers.act(Show(Offer(i)));
        inspect(&mut offers);
    }
    for state in [Game::default(), late_lab()] {
        let mut a = App::new(state);
        for page in TABS.into_iter().chain([
            Home,
            Help,
            Menu,
            Profile,
            Trophies,
            Challenges,
            Saves,
            Reset,
            SideProjects,
            Arrange,
            InferenceTech,
            History(0),
            Member(0),
            Applicants(1),
            Applicants(4),
            Power,
            Reputation,
            Crew(None),
            Work,
            Roadmap,
            Library(0),
            Library(1),
            Library(2),
        ]) {
            a.act(Show(page));
            inspect(&mut a);
        }
        for i in 0..a.g.team.len() {
            a.act(Show(Member(i)));
            inspect(&mut a);
        }
        for kind in frontier_lab::catalog::ORDER {
            a.act(Show(Benchmarks(kind)));
            inspect(&mut a)
        }
        for i in 0..a.g.apis.len() {
            a.act(Show(Inference(i)));
            inspect(&mut a);
            a.act(Show(TestSetup(i)));
            inspect(&mut a);
            for toggle in 0..8 {
                a.act(TrialSwitch(toggle));
            }
            inspect(&mut a)
        }
        a.act(Show(Projects));
        for id in frontier_lab::catalog::ORDER {
            a.act(Select(id));
            for arch in 0..a.plan.architectures().len() {
                a.act(Architecture(arch));
                inspect(&mut a)
            }
            for page in [Memory, ComparePlans, Demo] {
                a.act(Show(page));
                inspect(&mut a);
                a.act(Show(Projects));
            }
            if a.plan.recipes().len() > 1 {
                a.act(Show(Training));
                inspect(&mut a);
                a.act(Method(2));
                a.act(Show(Projects));
                inspect(&mut a);
            }
        }
        a.act(Show(Guide));
        for topic in TOPICS {
            a.act(Explore(E::Open(topic)));
            a.act(Explore(E::Preview));
            for b in [false, true] {
                a.act(Explore(E::Notes(b)));
                inspect(&mut a)
            }
        }
        if a.g.team.len() == 8 {
            for p in &mut a.g.team[1..] {
                p.role = 1;
            }
            a.act(Show(SideProjects));
            inspect(&mut a);
            a.g.won = true;
            a.g.deadline = a.g.day + 60;
            for j in 0..36 {
                a.g.cycle = j;
                a.g.wins = j;
                a.act(Show(Contract));
                inspect(&mut a);
                a.act(Show(Home));
                inspect(&mut a);
            }
        }
    }
    assert!(
        issues.is_empty(),
        "{}",
        issues.into_iter().collect::<Vec<_>>().join("\n")
    );
}

#[test]
fn project_methods_keep_the_selected_architecture_and_reset_for_other_clients() {
    let mut a = App::new(late_lab());
    let mut c = Canvas::new(W, H);
    a.act(Show(Projects));
    a.act(Select(14));
    a.act(Architecture(2));
    a.act(Show(Training));
    a.act(Method(1));
    a.key(27);
    assert_eq!(a.page, Projects);
    assert_eq!(a.plan.arch, 2);
    assert_eq!(a.plan.recipe, 1);
    assert_eq!(a.plan.training().name, "LoRA");
    a.act(Select(0));
    assert_eq!(a.plan.recipe, 0);
    a.act(Select(14));
    a.act(Show(Training));
    a.act(Method(2));
    a.act(Show(Projects));
    a.act(Start);
    assert_eq!(
        a.g.run.as_ref().unwrap().plan.training().name,
        "Diction drills"
    );
    a.draw(&mut c, 1.);
}

#[test]
fn all_active_phase_notes_fit_above_the_status_bar() {
    use frontier_lab::{catalog::ORDER, sim::Plan};
    let mut a = App::new(late_lab());
    let mut c = Canvas::new(W, H);
    for kind in ORDER {
        let plan = Plan {
            kind,
            ..Default::default()
        };
        let mut g = late_lab();
        g.start(plan).unwrap();
        a.g = g;
        let phases = a.g.run.as_ref().unwrap().brief().phases;
        for recipe in 0..plan.recipes().len() {
            for stage in 0..phases.len() - 1 {
                let r = a.g.run.as_mut().unwrap();
                r.plan.recipe = recipe;
                r.stage = stage;
                a.draw(&mut c, 1.);
                for (r, s) in &c.labels {
                    if r.0 >= 1040 && (567..650).contains(&r.1) {
                        assert!(
                            r.1 + r.3 <= 644,
                            "Phase text extends into status bar on {kind}/{stage}: {s}"
                        );
                    }
                }
            }
        }
    }
}

/// Run with --release --ignored --nocapture --test-threads=1. This times
/// rendering on a single CPU core, without SDL upload, scaling or vsync.
#[test]
#[ignore = "local performance measurements"]
fn profile_drawing() {
    fn sample(name: &str, app: &mut App, c: &mut Canvas) {
        let mut warm = Vec::new();
        let mut first = Vec::new();
        for i in 0..255 {
            if name == "celebration" {
                app.confetti = 3. - (i % 85) as f32 / 30.;
            }
            let start = Instant::now();
            let t = i as f32 / 30.;
            if i == 0 || matches!(name, "board full" | "trial hints") {
                app.draw(c, t)
            } else {
                app.draw_motion(c, t);
            }
            std::hint::black_box(&c.buf);
            let elapsed = start.elapsed().as_secs_f64() * 1e3;
            if i < 85 {
                first.push(elapsed)
            } else {
                warm.push(elapsed)
            };
        }
        let initial = first[0];
        first.sort_by(f64::total_cmp);
        warm.sort_by(f64::total_cmp);
        eprintln!(
            "{name:>14} | first {initial:6.2}   cold p95 {:6.2}   max {:6.2}   warm p50 {:6.2}   p95 {:6.2} ms",
            first[80], first[84], warm[85], warm[161]
        );
        app.confetti = 0.;
    }
    let mut c = Canvas::new(W, H);
    let mut a = App::new(Game::default());
    a.speed = 1;
    sample("loft", &mut a, &mut c);
    a = App::new(late_lab());
    a.act(Show(Projects));
    a.act(Select(13));
    a.act(Start);
    assert!(a.playing());
    sample("8 typing", &mut a, &mut c);
    sample("celebration", &mut a, &mut c);
    a.act(Room(true));
    sample("6 racks", &mut a, &mut c);
    a.act(Room(false));
    a.act(Show(Projects));
    assert_eq!(a.page, Work);
    a.act(Show(Projects));
    a.act(Select(17));
    assert_eq!(a.page, Projects);
    sample("board full", &mut a, &mut c);
    sample("project board", &mut a, &mut c);
    a.act(Show(Demo));
    sample("diffusion", &mut a, &mut c);
    a.act(DemoView(true));
    sample("architecture", &mut a, &mut c);
    // Paused panels redraw on input. Measure an entire redraw, including
    // forecasts, to keep interactions responsive on a mature save.
    a = App::new(program_lab(10));
    a.act(Repeat(10));
    a.act(Pilot(ui::development::Command::Open(10)));
    assert_eq!(a.page, Experiments);
    sample("experiments", &mut a, &mut c);
    a.act(Show(Assistants));
    sample("pilot tools", &mut a, &mut c);
    a.act(Show(Projects));
    a.act(Show(Assistants));
    assert_eq!(a.page, Assistants);
    sample("training tools", &mut a, &mut c);
    a = App::new(late_lab());
    a.act(Repeat(13));
    a.plan.deep = false;
    a.plan.curated = false;
    a.act(ExplainApproval);
    sample("trial hints", &mut a, &mut c);
    a.act(Show(ComparePlans));
    sample("compare", &mut a, &mut c);
    a.act(Show(Serving));
    assert_eq!(a.page, Serving);
    sample("serving", &mut a, &mut c);
}

#[test]
fn small_animation_updates_match_a_full_redraw() {
    let mut a = App::new(late_lab());
    let mut partial = Canvas::new(W, H);
    let mut full = Canvas::new(W, H);
    for kind in 0..frontier_lab::catalog::BRIEFS.len() {
        a.act(Show(Projects));
        a.act(Select(kind));
        for (page, diagram) in [(Projects, false), (Demo, false), (Demo, true)] {
            if page != a.page {
                a.act(Show(page));
            }
            if diagram {
                a.act(DemoView(true));
            }
            a.mouse = if page == Projects {
                (1143, 191)
            } else {
                (689, 685)
            };
            a.draw(&mut partial, 0.);
            assert!(a.animating());
            for t in [0.38, 5.2, 7.84] {
                let hot = a.hot;
                let patch = a.draw_motion(&mut partial, t).unwrap();
                assert_eq!(a.hot, hot);
                a.draw(&mut full, t);
                if let Some(at) = partial.buf.iter().zip(&full.buf).position(|(a, b)| a != b) {
                    panic!(
                        "stale pixel on {page:?} {kind}/{diagram} t={t} at {},{}",
                        at as i32 % W,
                        at as i32 / W
                    );
                }
                // A changed pixel outside this rectangle would be lost on upload.
                if t == 0.38 {
                    let before = partial.buf.clone();
                    a.draw_motion(&mut partial, t + 0.2);
                    assert!(
                        before
                            .iter()
                            .zip(&partial.buf)
                            .enumerate()
                            .all(|(i, (v, u))| v == u || patch.has((i as i32 % W, i as i32 / W)))
                    );
                }
                assert_eq!(a.hot, hot);
            }
        }
    }
}

#[test]
fn paused_motion_skips_only_identical_frames() {
    let mut a = App::new(Game::default());
    let mut c = Canvas::new(W, H);
    for page in [Home, Arrange] {
        a.act(Show(page));
        a.selected = (page == Arrange).then_some(0);
        a.draw(&mut c, 0.);
        let mut shown = c.buf.clone();
        let mut previous = 0.;
        let mut draws = 0;
        for frame in 1..=30 {
            let t = frame as f32 / 30.;
            let due = a.motion_due(previous, t);
            a.draw(&mut c, t);
            if due {
                shown.copy_from_slice(&c.buf);
                previous = t;
                draws += 1;
            } else {
                assert!(shown == c.buf, "stale frame on {page:?} at {t}");
            }
        }
        assert!((1..15).contains(&draws));
    }
}

#[test]
fn animation_only_runs_for_visible_changes() {
    let mut a = App::new(Game::default());
    a.tell("Notice");
    assert!(!a.effects(0.1));
    assert!(a.effects(3.4));
    assert!(!a.effects(1.));
    a.g.cash = 60_000;
    a.g.tutorial = 3;
    a.g.expand().unwrap();
    a.speed = 1;
    assert!(a.animating());
    a.act(Room(true));
    assert!(!a.animating());
    a.act(Show(Arrange));
    assert!(!a.animating());
    a.selected = Some(0);
    assert!(a.animating());
    a.reduced_motion = true;
    assert!(!a.animating());
    a.act(Show(Projects));
    assert!(!a.animating());
}
