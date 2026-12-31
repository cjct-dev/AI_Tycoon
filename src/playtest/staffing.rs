use super::*;

fn label_audit() -> Player {
    let mut p = Player::new();
    p.app = App::new(crate::tests::late_lab());
    p.click(Show(Team));
    p.click(Show(SideProjects));
    p.click(Assign(1, 1));
    assert_eq!(p.app.g.assignment_days(1), 4);
    assert_eq!(p.app.g.idle_staff().count_ones(), 7);
    p
}

#[test]
fn staff_project_wait_works_from_the_panel_and_home_after_reload() {
    for reload in [false, true] {
        let mut p = label_audit();
        if reload {
            p.reload(Home);
        }
        let mut reference = App::new(p.app.g.clone());
        reference.speed = 8;
        for _ in 0..4 {
            reference.tick();
        }
        assert_eq!(reference.speed, 0);
        p.click(AwaitStaff);
        assert_eq!((p.app.page, p.app.speed, p.app.g.day), (Home, 0, 427));
        assert!(p.app.save && p.app.g.lock(13).is_none());
        assert_eq!(p.app.g.benefit_days(1), 20);
        assert_eq!(
            serde_json::to_vec(&p.app.g).unwrap(),
            serde_json::to_vec(&reference.g).unwrap()
        );
        p.draw((-1, -1));
        assert!(p.app.buttons.iter().all(|b| b.1 != AwaitStaff));
    }
}

#[test]
fn staff_wait_respects_bills_reminders_and_other_returns() {
    let mut p = label_audit();
    p.app.g.apis.clear();
    p.app.g.cash = p.app.g.expenses();
    p.click(AwaitStaff);
    assert_eq!(
        (p.app.speed, p.app.g.cash, p.app.g.assignment_days(1)),
        (0, 0, 3)
    );

    let mut p = label_audit();
    p.app.g.tech[0] = false;
    p.app.g.papers.watching = Some(0);
    p.app.g.day = p.app.g.paper_rival_day(0) - 1;
    p.click(AwaitStaff);
    assert_eq!((p.app.page, p.app.speed), (Paper(0), 0));
    assert!(!p.app.g.tech[0]);
    assert_eq!(p.app.g.assignment_days(1), 3);

    let mut p = label_audit();
    p.app.g.teach(2).unwrap();
    p.click(AwaitStaff);
    assert_eq!(p.app.speed, 0);
    assert_eq!(p.app.g.assignment_days(1), 1);
}

#[test]
fn advancing_a_pilot_stops_for_a_staff_project_before_its_result() {
    use ui::development::Command::Advance;
    let mut p = label_audit();
    let g = &mut p.app.g;
    g.development = Default::default();
    g.start_pilot(13, g.pilot_team(13), 0).unwrap();
    let days = g.development.active.unwrap().left;
    assert!(days > 4);
    p.app.act(Show(Home));
    p.click(Pilot(Advance));
    assert_eq!((p.app.page, p.app.speed), (Home, 0));
    assert_eq!(p.app.g.benefit_days(1), 20);
    assert_eq!(p.app.g.development.active.unwrap().left, days - 4);
    p.click(Pilot(Advance));
    assert_eq!((p.app.page, p.app.speed), (Experiments, 0));
    assert!(p.app.g.development.active.is_none());
}

#[test]
fn a_solo_course_can_skip_idle_days_but_stops_before_an_incident() {
    let mut p = Player::new();
    p.app.g.next_event = 3;
    p.app.g.pending_event = Some(3);
    p.click(Show(Team));
    p.click(Show(Member(0)));
    p.click(Teach(0));
    p.click(Show(Home));
    p.click(AwaitStaff);
    assert_eq!((p.app.g.day, p.app.page), (3, Incident));
    p.click(Resolve(false));
    p.click(AwaitStaff);
    assert_eq!(p.app.g.day, 6);
    assert_eq!(p.app.g.idle_staff(), 1);
    assert_eq!(p.app.speed, 0);
}

#[test]
fn a_bridge_at_an_incident_returns_to_the_same_decision() {
    let mut p = Player::new();
    p.app = App::new(Game {
        cash: 23,
        event: Some(3),
        ..Game::default()
    });
    p.click(Loan);
    assert_eq!(p.app.page, Incident);
    assert!(p.app.g.debt > 0);
    p.click(Resolve(true));
    assert_eq!((p.app.page, p.app.g.day), (Home, 1));
    assert_eq!(p.app.g.tired, 0);
}
