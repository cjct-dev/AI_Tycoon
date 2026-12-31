use super::*;

#[test]
fn reduced_motion_can_play_a_movie_by_choice() {
    let mut player = Player::default();
    assert_eq!(player.sample(3., true), 0.87);
    assert!(player.paused);
    player.toggle();
    let position = player.sample(4., true);
    assert!(player.sample(4.5, true) > position);
    player.seek(20);
    assert_eq!(player.sample(29., true), 0.2);
    assert!(player.paused);
}

#[test]
fn previewing_a_design_keeps_the_validated_draft_through_memory_and_shopping() {
    let mut a = App::new(crate::tests::late_lab());
    let mut c = Canvas::new(W, H);
    a.act(Repeat(13));
    a.act(Method(1));
    a.act(Deep(true));
    let draft = a.plan;
    assert_eq!(draft.arch, 1);
    a.act(Show(Demo));
    a.act(DemoView(true));
    a.act(DemoPause);
    a.act(Architecture(2));
    let preview = Plan { arch: 2, ..draft };
    assert_eq!(a.plan, draft);
    a.draw(&mut c, 0.);
    assert!(a.buttons.iter().any(|b| b.1 == UseDesign));
    assert!(
        c.labels
            .iter()
            .any(|(_, s)| s.contains(preview.design().name))
    );

    a.act(Show(Memory));
    a.draw(&mut c, 0.);
    let fit = a.g.training_fit(&preview);
    assert_ne!(fit.per_device, a.g.training_fit(&draft).per_device);
    assert!(
        c.labels
            .iter()
            .any(|(_, s)| s.contains("Design preview") && s.contains(preview.design().name))
    );
    assert!(
        c.labels
            .iter()
            .any(|(_, s)| s.contains(&memory::mb(fit.per_device)))
    );
    a.act(Show(Guide));
    a.key(27);
    assert_eq!(a.page, Memory);
    a.act(Show(Compute));
    let quote = a.hardware_quote(&a.g).unwrap().workshop(a.g.cash);
    assert!(quote.contains(&format!(
        "Training {} x {}",
        fit.shards,
        memory::mb(fit.per_device)
    )));
    a.key(27);
    assert_eq!(a.page, Memory);
    a.act(Architecture(0));
    a.key(27);
    assert_eq!(a.page, Demo);
    assert_eq!(a.inspected_plan().arch, 0);
    assert!(a.video.paused);
    a.key(27);
    assert_eq!((a.page, a.plan), (Projects, draft));

    a.act(Show(Demo));
    assert_eq!(a.inspected_plan(), draft);
    a.act(Architecture(2));
    a.act(UseDesign);
    assert_eq!((a.page, a.plan), (Projects, preview));
}

#[test]
fn memory_offers_apply_and_discard_and_live_runs_are_preview_only() {
    let mut a = App::new(crate::tests::late_lab());
    let mut c = Canvas::new(W, H);
    a.act(Repeat(5));
    let draft = a.plan;
    a.act(Show(ComparePlans));
    a.act(Show(Memory));
    a.act(Architecture(1));
    a.draw(&mut c, 0.);
    assert!(a.buttons.iter().any(|b| b.1 == UseDesign));
    assert!(a.buttons.iter().any(|b| b.1 == Show(ComparePlans)));
    a.key(27);
    assert_eq!((a.page, a.plan), (ComparePlans, draft));
    a.act(Show(Memory));
    a.act(Architecture(1));
    a.act(UseDesign);
    assert_eq!((a.page, a.plan), (ComparePlans, Plan { arch: 1, ..draft }));

    a.key(27);
    a.act(Start);
    let running = a.g.run.as_ref().unwrap().plan;
    a.act(Repeat(5));
    a.act(Show(Demo));
    a.act(Architecture(2));
    a.draw(&mut c, 0.);
    assert!(!a.buttons.iter().any(|b| b.1 == UseDesign));
    assert!(c.labels.iter().any(|(_, s)| s == "Preview only"));
    a.key(27);
    assert_eq!(a.plan, running);
}
