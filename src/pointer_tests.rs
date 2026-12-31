//! Reproduce physical presses, including the clicks SDL delivers in a burst.
use super::*;
use ui::{Action::*, Page::*};

fn center(app: &mut App, c: &mut Canvas, action: Action) -> (i32, i32) {
    app.draw(c, SNAPSHOT_TIME);
    let Rect(x, y, w, h) = app
        .buttons
        .iter()
        .find(|b| b.1 == action)
        .unwrap_or_else(|| panic!("Missing {action:?} on {:?}", app.page))
        .0;
    (x + w / 2, y + h / 2)
}

#[test]
fn double_click_does_not_confirm_a_dismissal_or_enroll_a_worker() {
    let mut lab = Game {
        cash: 150_000,
        ..Default::default()
    };
    lab.expand().unwrap();
    lab.expand().unwrap();
    for role in [1, 2, 3, 4, 1, 3, 2] {
        lab.hire(role).unwrap();
    }
    let mut app = App::new(lab);
    let mut c = Canvas::new(W, H);
    let mut pointer = Pointer::default();
    let (cash, rep) = (app.g.cash, app.g.rep);

    // Simulate clicking a desk directly under the member panel's training
    // button. The next press must not spend company money on that course.
    app.act(Show(Member(2)));
    let spot = center(&mut app, &mut c, Teach(2));
    app.act(Show(Home));
    app.hot = Some(Focus(scene::Prop::Desk(2)));
    pointer.presented = Some(spot);
    for n in 1..=2 {
        pointer.press(&mut app, &mut c, SNAPSHOT_TIME, spot, n);
    }
    assert_eq!(app.page, Member(2));
    assert_eq!(app.g.cash, cash);
    assert_eq!(app.g.team[2].course, 0);

    let secondary = center(&mut app, &mut c, Class(2, 1));
    for n in 1..=2 {
        pointer.press(&mut app, &mut c, SNAPSHOT_TIME, secondary, n);
    }
    assert_eq!(app.g.team[2].studying(), Some(1));
    assert_eq!(app.g.team.iter().filter(|p| p.course > 0).count(), 1);

    let member = center(&mut app, &mut c, Show(Member(5)));
    pointer.press(&mut app, &mut c, SNAPSHOT_TIME, member, 1);
    let spot = center(&mut app, &mut c, Show(Fire(5)));
    for n in 1..=3 {
        pointer.press(&mut app, &mut c, SNAPSHOT_TIME, spot, n);
    }
    assert_eq!(app.page, Fire(5));
    assert_eq!((app.g.team.len(), app.g.rep), (8, rep));

    // A separate deliberate click on the confirmation still works.
    let confirm = center(&mut app, &mut c, Dismiss(5));
    pointer.press(&mut app, &mut c, SNAPSHOT_TIME, confirm, 4);
    assert_eq!(app.g.team.len(), 8);
    pointer.press(&mut app, &mut c, SNAPSHOT_TIME, confirm, 1);
    assert_eq!((app.g.team.len(), app.g.rep), (7, rep - 3));
}

#[test]
fn repeat_presses_cannot_pause_a_new_run_reverse_a_rental_or_hire_twice() {
    let mut app = App::new(Game::default());
    let mut c = Canvas::new(W, H);
    let mut pointer = Pointer::default();
    app.act(Show(Projects));
    let start = center(&mut app, &mut c, Start);
    for n in 1..=2 {
        pointer.press(&mut app, &mut c, SNAPSHOT_TIME, start, n);
    }
    assert!(app.playing() && app.g.run.is_some());

    app.act(Show(Compute));
    let rent = center(&mut app, &mut c, Lease(1));
    for n in 1..=2 {
        pointer.press(&mut app, &mut c, SNAPSHOT_TIME, rent, n);
    }
    assert!(app.g.cloud() > 0);
    pointer.press(&mut app, &mut c, SNAPSHOT_TIME, rent, 1);
    assert_eq!(app.g.cloud(), 0);

    app.g.cash = 30_000;
    app.g.expand().unwrap();
    for (role, action) in [(1, Hire(1)), (2, Recruit(2, 1))] {
        app.act(Show(Team));
        let prior = app.g.team.len();
        let compare = center(&mut app, &mut c, Show(Applicants(role)));
        for n in 1..=2 {
            pointer.press(&mut app, &mut c, SNAPSHOT_TIME, compare, n);
        }
        assert_eq!(app.page, Applicants(role));
        assert_eq!(app.g.team.len(), prior);
        let hire = center(&mut app, &mut c, action);
        for n in 1..=2 {
            pointer.press(&mut app, &mut c, SNAPSHOT_TIME, hire, n);
        }
        assert_eq!(app.g.team.len(), prior + 1);
        assert_eq!(app.g.team.last().unwrap().role, role);
    }
}

#[test]
fn academy_accepts_rapid_repeats_only_on_the_original_control() {
    let mut app = App::new(Game::default());
    let mut c = Canvas::new(W, H);
    let mut pointer = Pointer::default();
    app.act(Show(Guide));
    let train = center(&mut app, &mut c, Learn);
    let plus = center(&mut app, &mut c, Threshold(10));
    let minus = center(&mut app, &mut c, Threshold(-10));
    for n in 1..=3 {
        pointer.press(&mut app, &mut c, SNAPSHOT_TIME, train, n);
    }
    assert_eq!(app.lesson.epoch, 3);
    for n in 1..=2 {
        pointer.press(&mut app, &mut c, SNAPSHOT_TIME, plus, n);
    }
    pointer.press(&mut app, &mut c, SNAPSHOT_TIME, minus, 3);
    assert_eq!(app.lesson.threshold, 70);
}

#[test]
fn a_demo_drag_stays_on_the_track_and_leaves_the_business_paused() {
    let mut a = App::new(Game::default());
    a.act(Show(Projects));
    a.act(Show(Demo));
    let mut p = Pointer::default();
    let mut c = Canvas::new(W, H);
    let day = a.g.day;
    let readout = |a: &mut App, c: &mut Canvas| {
        a.draw(c, 2.);
        c.labels
            .iter()
            .find(|(r, s)| r.0 == 991 && s.ends_with(" s"))
            .unwrap()
            .1
            .clone()
    };
    p.press(&mut a, &mut c, 0., (673, 685), 1);
    assert!(p.scrub && !a.animating());
    assert_eq!(readout(&mut a, &mut c), "4.0 s");
    // Drag across other buttons without activating them, clamped at the ends.
    p.motion(&mut a, 1250, 370, true);
    assert_eq!(readout(&mut a, &mut c), "7.9 s");
    p.motion(&mut a, 203, 480, true);
    assert_eq!(readout(&mut a, &mut c), "0.0 s");
    p.motion(&mut a, 500, 685, false);
    p.motion(&mut a, 790, 685, true);
    assert_eq!(readout(&mut a, &mut c), "0.0 s");
    assert_eq!(a.g.day, day);
    assert_eq!(a.page, Demo);
    let spot = center(&mut a, &mut c, DemoPause);
    p.press(&mut a, &mut c, 2., spot, 1);
    assert!(a.animating() && !a.playing());
}
