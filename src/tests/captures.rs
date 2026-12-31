//! Stage every screenshot through the live UI on a fixed animation frame.
use super::*;

pub(super) fn gallery() {
    let mut a = App::new(Game::default());
    let mut c = Canvas::new(W, H);
    snap(&mut a, &mut c, "home");
    {
        use frontier_lab::development::Assistant;
        use ui::development::Command::*;
        let mut bench = App::new(program_lab(10));
        bench.act(Repeat(10));
        snap(&mut bench, &mut c, "pilot-brief");
        bench.act(Pilot(Open(10)));
        snap(&mut bench, &mut c, "pilot");
        bench.mouse = (610, 348);
        snap(&mut bench, &mut c, "pilot-hover");
        bench.mouse = (-1, -1);
        bench.act(Era(ui::origins::Command::Project(10)));
        snap(&mut bench, &mut c, "origins-agents");
        bench.act(Era(ui::origins::Command::Read(0)));
        snap(&mut bench, &mut c, "origins-early");
        bench.act(Era(ui::origins::Command::Read(ui::origins::entry(
            "Scaling laws",
        ))));
        bench.act(Era(ui::origins::Command::Try));
        bench.act(Era(ui::origins::Command::Choose(1)));
        snap(&mut bench, &mut c, "scaling");
        bench.act(Era(ui::origins::Command::Read(ui::origins::entry(
            "Boosting",
        ))));
        bench.act(Era(ui::origins::Command::Try));
        for (i, name) in ["seasonal", "backtest", "leakage"].into_iter().enumerate() {
            bench.act(Era(ui::origins::Command::Choose(i)));
            snap(&mut bench, &mut c, name);
        }
        bench.act(Era(ui::origins::Command::Read(ui::origins::entry(
            "Prefill and decode",
        ))));
        snap(&mut bench, &mut c, "prefill");
        bench.act(Era(ui::origins::Command::Read(ui::origins::entry(
            "Beyond the evidence",
        ))));
        snap(&mut bench, &mut c, "origins-fiction");
        bench.key(27);
        bench.act(Show(Assistants));
        bench.act(Pilot(Use(Assistant::Code)));
        snap(&mut bench, &mut c, "lab-tools");
        bench.key(27);
        bench.act(Pilot(Propose(1)));
        bench.act(Pilot(Launch));
        snap(&mut bench, &mut c, "pilot-home");
        bench.act(Pilot(Open(10)));
        snap(&mut bench, &mut c, "pilot-live");
        bench.act(Pilot(Advance));
        while bench.page == PayReview {
            bench.act(KeepAll);
        }
        snap(&mut bench, &mut c, "pilot-result");
        prove_design(&mut bench.g, 10, 1);
        bench.act(Pilot(Open(10)));
        snap(&mut bench, &mut c, "pilot-log");

        for (kind, name) in [
            (4, "support"),
            (7, "experts"),
            (11, "revision"),
            (12, "generality"),
            (13, "frontier"),
        ] {
            let mut lab = program_lab(kind);
            prove_design(&mut lab, kind, 1);
            let first_design = lab
                .development
                .notebook
                .iter()
                .position(|trial| {
                    trial.study().task == frontier_lab::development::Task::Architecture
                })
                .unwrap();
            if kind >= 11 {
                let mut later = lab.clone();
                later.development.notebook.truncate(first_design + 1);
                let link = later.progress(kind).unwrap().follow_up().unwrap();
                let mut app = App::new(later);
                app.act(Pilot(Open(kind)));
                app.act(Pilot(Propose(link.method)));
                snap(&mut app, &mut c, &format!("{name}-follow-up"));
            }
            lab.development.notebook.truncate(first_design);
            let mut app = App::new(lab);
            app.act(Pilot(Open(kind)));
            for arch in 0..3 {
                app.act(Pilot(Propose(arch)));
                snap(&mut app, &mut c, &format!("{name}-design-{arch}"));
            }
        }
        let mut trial = App::new(late_lab());
        trial.act(Repeat(13));
        trial.plan.deep = false;
        trial.plan.curated = false;
        trial.plan.arch = 0;
        trial.plan.recipe = 0;
        snap(&mut trial, &mut c, "approval");
        trial.act(ExplainApproval);
        snap(&mut trial, &mut c, "approval-hint");
        trial.plan.arch = 1;
        trial.plan.curated = true;
        trial.plan.deep = true;
        trial.plan.recipe = 1;
        snap(&mut trial, &mut c, "approval-ready");
        trial.act(Show(ComparePlans));
        snap(&mut trial, &mut c, "compare-asi");
    }
    a.g.company.lighting = frontier_lab::company::Lighting::Evening;
    snap(&mut a, &mut c, "home-night");
    a.g.company.lighting = frontier_lab::company::Lighting::Auto;
    for p in [
        Profile,
        Trophies,
        Challenges,
        Saves,
        Guide,
        Build,
        Menu,
        Help,
        Compute,
        Team,
        Research,
        InferenceTech,
        Serving,
        Ledger,
    ] {
        a.act(Show(p));
        snap(&mut a, &mut c, &format!("{p:?}"));
    }
    for (p, label) in [
        (Reputation, "reputation"),
        (Cards(0), "workshop"),
        (Power, "room-info"),
    ] {
        a.act(Show(p));
        snap(&mut a, &mut c, label);
    }
    for (page, label) in [
        (Applicants(1), "hiring"),
        (Member(0), "founder"),
        (Roadmap, "map"),
        (Paper(1), "paper"),
    ] {
        a.act(Show(page));
        snap(&mut a, &mut c, label);
    }
    a.act(Tutorial(1));
    snap(&mut a, &mut c, "Projects");
    for (p, label) in [
        (Memory, "memory"),
        (ComparePlans, "compare"),
        (Demo, "demo"),
    ] {
        a.act(Show(p));
        if p == Demo {
            a.act(DemoSeek(78));
        }
        snap(&mut a, &mut c, label);
    }
    a.act(Show(Projects));
    a.act(Start);
    snap(&mut a, &mut c, "run");
    while a.playing() {
        a.tick()
    }
    snap(&mut a, &mut c, "review");
    a.act(Review(true));
    while a.playing() {
        a.tick()
    }
    snap(&mut a, &mut c, "release");
    a.act(Show(Share(None)));
    snap(&mut a, &mut c, "share");
    a.act(Show(Home));
    a.act(Ship(false));
    snap(&mut a, &mut c, "first");
    a.g.tutorial = 2;
    for id in 0..frontier_lab::catalog::INCIDENTS.len() {
        a.g.event = Some(id);
        a.act(Show(Home));
        snap(&mut a, &mut c, &format!("event{id}"));
    }
    let mut lessons = App::new(Game::default());
    lessons.act(Show(Guide));
    use crate::lesson::{Experiment as E, Topic};
    for (topic, name) in [
        (Topic::Speech, "caption-example"),
        (Topic::Voice, "voice-example"),
    ] {
        lessons.act(Explore(E::Open(topic)));
        lessons.act(Explore(E::Preview));
        if topic == Topic::Speech {
            lessons.act(Explore(E::Clip(1)));
            lessons.act(Explore(E::Caption(0)));
        } else {
            lessons.act(Explore(E::Script(1)));
            lessons.act(Explore(E::Rate(1)));
            lessons.act(Explore(E::Pause(2)));
            lessons.act(PreviewTiming);
            lessons.effects(1.61);
        }
        snap(&mut lessons, &mut c, name);
    }
    let mut target = App::new(Game {
        tutorial: 2,
        ..Game::default()
    });
    target.act(Show(Roadmap));
    target.act(PinGoal(13));
    snap(&mut target, &mut c, "route");
    target.act(Show(Home));
    snap(&mut target, &mut c, "route-home");
    a = App::new(late_lab());
    snap(&mut a, &mut c, "campus");
    for (page, label) in [
        (Member(0), "trips"),
        (Member(2), "class"),
        (Crew(None), "crew"),
        (Roadmap, "late-map"),
    ] {
        a.act(Show(page));
        snap(&mut a, &mut c, label);
    }
    a.act(Show(Home));
    a.act(Room(true));
    snap(&mut a, &mut c, "racks");
    a.act(Show(Power));
    snap(&mut a, &mut c, "power");
    a.act(Show(Arrange));
    snap(&mut a, &mut c, "arrange-racks");
    a.act(Room(false));
    for office in 0..=2 {
        let mut game = late_lab();
        game.office = office;
        game.rigs = if office == 2 { vec![1, 0] } else { vec![0, 1] };
        game.company.lighting = frontier_lab::company::Lighting::Daylight;
        game.fitout = [false; 4];
        game.infra = Default::default();
        game.team.truncate(frontier_lab::catalog::DESKS[office]);
        for n in (1..=game.team.len()).rev() {
            game.team.truncate(n);
            let mut display = App::new(game.clone());
            snap(&mut display, &mut c, &format!("desks{office}-{n}"));
        }
    }
    for p in TABS.into_iter().chain([
        SideProjects,
        InferenceTech,
        Arrange,
        Profile,
        Trophies,
        Challenges,
    ]) {
        a.act(Show(p));
        snap(&mut a, &mut c, &format!("full-{p:?}"));
    }
    for id in 0..frontier_lab::catalog::BRIEFS.len() {
        a.act(Show(Projects));
        a.act(Select(id));
        snap(&mut a, &mut c, &format!("brief{id}"));
        a.act(Show(Memory));
        snap(&mut a, &mut c, &format!("memory{id}"));
        a.act(Show(Projects));
        a.act(Show(Demo));
        a.act(DemoSeek(78));
        snap(&mut a, &mut c, &format!("demo{id}"));
        a.act(DemoView(true));
        snap(&mut a, &mut c, &format!("diagram{id}"));
        if (10..=13).contains(&id) {
            let original = a.plan.arch;
            for i in 1..3 {
                let arch = (original + i) % 3;
                a.act(Architecture(arch));
                snap(&mut a, &mut c, &format!("diagram{id}-{arch}"));
            }
            a.act(Architecture(original));
        }
        a.act(Show(Projects));
        if a.plan.recipes().len() > 1 {
            a.act(Show(Training));
            a.act(Method(1));
            snap(&mut a, &mut c, &format!("training{id}"));
        }
    }
    for p in [
        Library(0),
        Library(1),
        Library(2),
        Share(Some(0)),
        History(0),
    ] {
        a.act(Show(p));
        snap(&mut a, &mut c, &format!("{p:?}"));
    }
    a.act(Show(Benchmarks(14)));
    snap(&mut a, &mut c, "benchmark");
    a.act(Show(Inference(2)));
    a.mouse = (340, 294);
    snap(&mut a, &mut c, "inference");
    a.mouse = (-1, -1);
    a.act(Show(TestSetup(3)));
    for i in [1, 0, 2, 5] {
        a.act(TrialSwitch(i));
    }
    snap(&mut a, &mut c, "inference-trial");
    a.act(Show(Projects));
    a.act(Select(13));
    a.act(Data(true));
    a.act(Deep(true));
    a.act(Method(1));
    a.act(Start);
    snap(&mut a, &mut c, "active");
    for _ in 0..10 {
        a.tick()
    }
    snap(&mut a, &mut c, "campus-run");
    a.g.company.lighting = frontier_lab::company::Lighting::Daylight;
    snap(&mut a, &mut c, "campus-day");
    a.act(Room(true));
    snap(&mut a, &mut c, "racks-day");
    a.act(Room(false));
    a.g.company.lighting = frontier_lab::company::Lighting::Auto;
    a.act(Show(Report));
    snap(&mut a, &mut c, "report");
    a.act(Show(Home));
    for _ in 0..200 {
        if a.playing() {
            a.tick();
            continue;
        }
        let r = a.g.run.as_ref().unwrap();
        if r.post_review {
            snap(&mut a, &mut c, "student");
            let mut narrow = App::new(a.g.clone());
            let checkpoint = narrow.g.run.as_mut().unwrap();
            checkpoint.quality = 80;
            checkpoint.assurance = 90;
            snap(&mut narrow, &mut c, "student-risk");
            narrow.act(Distill(false));
            while narrow.playing() {
                narrow.tick();
            }
            snap(&mut narrow, &mut c, "council-risk");
            a.act(Distill(false));
        } else if r.decision {
            let n = r.round;
            snap(&mut a, &mut c, &format!("council{n}"));
            a.act(Review(true));
        } else if r.audit_required() {
            snap(&mut a, &mut c, "audit");
            a.act(Audit);
        } else {
            snap(&mut a, &mut c, "asi");
            a.act(Ship(false));
            break;
        }
    }
    assert_eq!(a.page, Victory);
    snap(&mut a, &mut c, "victory");
    a.act(Show(Home));
    snap(&mut a, &mut c, "sandbox");
    a.act(Show(Contract));
    snap(&mut a, &mut c, "contract");
    service_planning(&mut c, true);
    let mut tower = Game {
        office: 1,
        cash: 50_000,
        next_event: 2000,
        tutorial: 3,
        day: 119,
        ..Game::default()
    };
    tower.tech[0] = true;
    tower.buy(1, 0).unwrap();
    for role in [1, 2, 3] {
        tower.hire(role).unwrap();
    }
    tower.apis.push(frontier_lab::sim::Api {
        kind: 5,
        arch: 0,
        score: 89,
        age: 0,
        price: 1,
        student: false,
        compact: false,
    });
    let crews =
        [(0, 1), (2, 3)].map(|(i, j)| (1 << tower.team[i].name) | (1 << tower.team[j].name));
    tower.selection = Some(crews[0]);
    tower
        .start(frontier_lab::sim::Plan {
            kind: 2,
            curated: true,
            ..Default::default()
        })
        .unwrap();
    tower.selection = Some(crews[1]);
    let mut busy = App::new(tower);
    busy.act(Repeat(15));
    busy.act(Data(true));
    snap(&mut busy, &mut c, "crowded-board");
    busy.act(Show(Memory));
    snap(&mut busy, &mut c, "crowded-forecast");
    busy.act(Show(Projects));
    busy.act(Start);
    for _ in 0..35 {
        if busy.g.jobs().filter(|job| job.fitting()).count() == 2 {
            break;
        }
        busy.tick();
    }
    assert!(busy.g.gpu_pool().fitting_percent() < 100);
    snap(&mut busy, &mut c, "crowded-home");
    busy.act(Show(Work));
    snap(&mut busy, &mut c, "crowded-work");
    busy.act(Show(Report));
    busy.act(Show(Memory));
    snap(&mut busy, &mut c, "crowded");
    busy.act(Show(Compute));
    busy.mouse = (1110, 268);
    snap(&mut busy, &mut c, "shop-project");
    busy.act(Show(Cards(0)));
    busy.mouse = (1120, 364);
    snap(&mut busy, &mut c, "shop-card");
    busy.act(Show(Home));
    busy.act(Show(ApiMemory(0)));
    busy.act(Show(Compute));
    busy.mouse = (1110, 268);
    snap(&mut busy, &mut c, "shop-api");
    a = App::new(late_lab());
    a.act(Show(Projects));
    a.act(Select(4));
    a.act(Start);
    for _ in 0..100 {
        if a.playing() {
            a.tick();
            continue;
        }
        let r = a.g.run.as_ref().unwrap();
        if r.post_review {
            a.act(Distill(true));
        } else if r.decision {
            a.act(Review(false));
        } else {
            break;
        }
    }
    snap(&mut a, &mut c, "five-options");
    let mut reviews = App::new(review_week());
    snap(&mut reviews, &mut c, "reviews");
    reviews.act(Show(Offer(2)));
    snap(&mut reviews, &mut c, "retention");
    reviews.act(Sponsor(2));
    reviews.act(KeepAll);
    let ids: Vec<_> = reviews.g.team.iter().map(|p| p.name).collect();
    let bit = |slot: usize| 1u32 << ids[slot];
    for (kind, slot) in [(0, 1), (1, 3)] {
        reviews.g.selection = Some(bit(slot));
        reviews
            .g
            .start(frontier_lab::sim::Plan {
                kind,
                curated: true,
                ..Default::default()
            })
            .unwrap();
    }
    reviews.g.begin_paper(0, bit(4) | bit(6)).unwrap();
    reviews.g.begin_paper(3, bit(5)).unwrap();
    snap(&mut reviews, &mut c, "parallel");
    reviews.act(Show(Work));
    snap(&mut reviews, &mut c, "schedule");
}
