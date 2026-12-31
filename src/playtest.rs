//! Headless acceptance test. Use the buttons registered by each live frame
//! and the same hit test as a mouse click. Skip real time between game days.
use super::*;
use frontier_lab::catalog::{BRIEFS, ORDER};
use ui::{Action, Action::*, Page::*};

struct Player {
    app: App,
    canvas: Canvas,
}

impl Player {
    fn new() -> Self {
        Self {
            app: App::new(Game::default()),
            canvas: Canvas::new(W, H),
        }
    }

    fn draw(&mut self, mouse: (i32, i32)) {
        self.app.mouse = mouse;
        self.app.timer = 0.; // Let any toast expire before the next click.
        self.app.draw(&mut self.canvas, 1.);
    }

    fn click(&mut self, expected: Action) {
        self.draw((-1, -1));
        let Rect(x, y, w, h) = self
            .app
            .buttons
            .iter()
            .rev()
            .find(|(_, action)| *action == expected)
            .unwrap_or_else(|| {
                panic!(
                    "Missing {expected:?} on {:?}, day {}. Last message: {}",
                    self.app.page, self.app.g.day, self.app.toast
                )
            })
            .0;
        let point = (x + w / 2, y + h / 2);
        assert!((0..W).contains(&point.0) && (0..H).contains(&point.1));
        self.draw(point);
        assert_eq!(
            self.app.hot,
            Some(expected),
            "Obscured button on {:?}",
            self.app.page
        );
        self.app.act(self.app.hot.unwrap());
    }

    fn retain_staff(&mut self) {
        while self.app.page == PayReview {
            self.click(Settle(self.app.g.pay_due().unwrap(), true));
        }
    }
    fn day(&mut self) {
        assert!(
            self.app.playing(),
            "Unexpected stop on {:?}, day {}. {}",
            self.app.page,
            self.app.g.day,
            self.app.toast
        );
        self.app.tick();
        let g = &self.app.g;
        if let Some(event) = g.event {
            let pay = match event {
                0 | 1 | 5 | 8 | 11 => true,
                2 | 6 | 10 => g.income() > g.event_cost() / 6,
                _ => false,
            };
            self.click(Resolve(pay && g.cash > 2 * g.event_cost()));
        }
        self.retain_staff();
    }

    fn visit(&mut self, page: ui::Page, actions: &[Action]) {
        self.click(Show(page));
        for &action in actions {
            self.click(action);
        }
        while self.app.page != Home {
            let old = self.app.page;
            self.app.key(27);
            assert_ne!(old, self.app.page);
        }
    }

    fn reload(&mut self, expected: ui::Page) {
        let dir = std::env::temp_dir().join(format!(
            "frontier-review-{}-{}",
            std::process::id(),
            fresh_lab().seed
        ));
        let path = dir.join("lab.json");
        let mut files = save::slots::Slots::default();
        files.persist(&path, &self.app.g).unwrap();
        let restored = save::resume(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(dir).unwrap();
        assert_eq!(restored.page, expected);
        assert_eq!(restored.g.day, self.app.g.day);
        assert_eq!(restored.g.cash, self.app.g.cash);
        assert_eq!(restored.g.tutorial, self.app.g.tutorial);
        self.app = restored;
    }

    fn reload_review(&mut self) {
        self.reload(Report);
        assert!(self.app.g.run.as_ref().is_some_and(|r| r.decision));
    }

    fn research(&mut self, id: usize) {
        if self.app.g.tech[id] {
            return;
        }
        if let Some(parent) = frontier_lab::catalog::TECH[id].parent {
            self.research(parent)
        }
        self.click(Show(Research));
        if id >= 15 {
            self.click(Show(InferenceTech))
        }
        self.click(Show(Paper(id)));
        if self.app.g.read_lock(id).is_none() {
            self.click(ReadPaper(id));
        } else {
            for i in 0..self.app.g.team.len().min(3) {
                self.click(PaperStaff(i))
            }
            self.click(Study(id));
            let days = self.app.g.paper_study(id).expect("Started paper").left;
            for _ in 0..days {
                self.day();
            }
            self.click(Show(Research));
            if id >= 15 {
                self.click(Show(InferenceTech))
            }
            self.click(Show(Paper(id)));
            self.click(PublishPaper(id));
        }
        if self.app.page == InferenceTech {
            self.click(Show(Research));
        }
        if self.app.page != Home {
            self.click(Show(Home));
        }
        assert!(self.app.g.tech[id], "Research {id} failed");
    }

    fn upgrade(&mut self, slot: usize, kind: usize) {
        while self.app.g.draw_after(slot, kind) > self.app.g.supply() {
            self.click(Show(Compute));
            self.click(Show(Power));
            self.click(UpgradeFeed);
            self.click(Show(Compute));
            self.click(Show(Home));
        }
        self.visit(Compute, &[Slot(slot), Buy(kind)]);
        assert_eq!(self.app.g.rigs.get(slot), Some(&kind));
    }

    fn courses(&mut self) {
        let size = self.app.g.team.len();
        self.click(Show(Team));
        for i in 0..size {
            if self.app.g.team[i].level < 4 {
                self.click(Show(Member(i)));
                self.click(Teach(i));
            }
        }
        self.click(Show(Home));
        assert!(self.app.g.team.iter().all(|p| p.level == 4 || p.course > 0));
        self.click(Speed(8));
        for _ in 0..self.app.g.course_days() {
            self.day();
        }
        self.click(Speed(0));
        assert!(self.app.g.team.iter().all(|p| p.course == 0));
    }

    fn experiments(&mut self, kind: usize) {
        use frontier_lab::development::Assistant;
        use ui::development::Command::*;
        if !self.app.g.needs_program(kind) {
            return;
        }
        self.click(Pilot(Open(kind)));
        let design = usize::from((10..=13).contains(&kind));
        let tool = if self.app.g.passed(10) {
            Assistant::Agent
        } else if self.app.g.passed(5) {
            Assistant::Code
        } else {
            Assistant::Off
        };
        if tool != self.app.g.development.helper {
            self.click(Show(Assistants));
            self.click(Pilot(Use(tool)));
            self.click(Show(Experiments));
        }
        while self.app.g.needs_program(kind) {
            let g = &self.app.g;
            let staff = g.pilot_team(kind);
            let method = crate::tests::pilots::choose(g, kind, staff, design);
            self.click(Pilot(Propose(method)));
            self.click(Pilot(Launch));
            assert!(
                self.app.g.development.active.is_some(),
                "{}",
                self.app.toast
            );
            if kind == 4 && self.app.g.development.notebook.is_empty() {
                self.reload(Home);
            }
            while self.app.g.development.active.is_some() {
                if self.app.speed == 0 {
                    self.click(Speed(8));
                }
                self.day();
            }
            assert_eq!(self.app.page, Experiments);
        }
        self.click(Pilot(Plan));
    }

    fn brief(&mut self, kind: usize) {
        while let Some(id) = self.app.g.requires(kind) {
            self.research(id);
        }
        if self.app.page != Projects {
            self.click(Show(Projects));
        }
        // Replaying a brief can put it on a different tab from today's recommendation.
        let chapter = ORDER.iter().position(|&id| id == kind).unwrap() / (ORDER.len() / 3);
        if self.app.chapter != chapter {
            self.click(Browse(chapter));
        }
        self.click(Select(kind));
    }

    fn prepare(&mut self, kind: usize) {
        self.brief(kind);
        self.experiments(kind);
        self.click(Data(true));
        self.click(Deep(matches!(kind, 5..=7 | 9..=13)));
        if matches!(kind, 6 | 7 | 9 | 17 | 10..=13) {
            self.click(Show(Training));
            self.click(Method(if kind >= 10 && kind != 17 { 1 } else { 2 }));
            self.click(Show(Projects));
        }
        if !self.app.g.forecast(self.app.plan).can_pass {
            let mut candidate = self.app.plan;
            let (arch, recipe) = (0..3)
                .flat_map(|arch| (0..3).map(move |recipe| (arch, recipe)))
                .find(|&(arch, recipe)| {
                    candidate.arch = arch;
                    candidate.recipe = recipe;
                    self.app.g.training_fit(&candidate).fits()
                        && self.app.g.forecast(candidate).can_pass
                })
                .unwrap_or_else(|| {
                    panic!("No qualifying choice for {kind} on day {}", self.app.g.day)
                });
            self.click(Architecture(arch));
            self.click(Show(Training));
            self.click(Method(recipe));
            self.click(Show(Projects));
        }
    }

    fn deliver(&mut self, kind: usize, host: bool) {
        self.prepare(kind);
        self.click(Start);
        assert!(
            self.app.playing(),
            "Failed to start {}. {}",
            BRIEFS[kind].title,
            self.app.toast
        );

        for _ in 0..400 {
            if self.app.playing() {
                self.day();
                continue;
            }
            assert_eq!(self.app.page, Report);
            let r = self.app.g.run.as_ref().unwrap();
            if r.post_review {
                self.click(Distill(false));
            } else if r.decision {
                // Compare both paths using the same review signals as the report.
                let fund = r.brief().safety == 0 || self.app.g.review_outcomes().unwrap()[1];
                if kind == 0 {
                    self.reload_review();
                }
                self.click(Review(fund));
            } else if r.audit_required() || !r.passed() && self.app.g.tech[7] && !r.audit {
                self.click(Audit);
            } else {
                assert!(
                    r.passed(),
                    "{} failed with score {} and assurance {}",
                    r.brief().title,
                    r.score(),
                    r.assurance
                );
                let previous = self.app.g.shipped[kind];
                self.click(Ship(host));
                self.retain_staff();
                assert_eq!(self.app.g.shipped[kind], previous + 1);
                return;
            }
        }
        panic!("Stalled while running {}", BRIEFS[kind].title);
    }
}

#[test]
fn beginner_tour_to_asi_and_a_live_contract() {
    play_campaign(|_, _| {});
}

#[path = "showcase.rs"]
mod showcase;

#[derive(Debug, Clone, Copy)]
enum Chapter {
    Opening,
    FirstTeam,
    Voice,
    Development,
    Studio,
    Teamwork,
    Tools,
    Trial,
    Finale,
    Services,
}

/// The optional footage uses checkpoints from exactly the same campaign
/// as the input test. Recording cannot change the acceptance run.
fn play_campaign(mut checkpoint: impl FnMut(Chapter, &Player)) {
    let mut p = Player::new();
    checkpoint(Chapter::Opening, &p);
    let opening_cash = p.app.g.cash;
    p.visit(Guide, &[Learn, Threshold(10)]);
    assert!(p.app.lesson.completed(lesson::Topic::Spam));
    p.click(Tutorial(1));
    p.deliver(0, false);
    assert!(p.app.g.cash > opening_cash);
    for tab in ui::TABS {
        p.click(Show(tab));
        assert_eq!(p.app.page, tab);
        assert!(!p.app.playing());
        p.app.key(27);
        assert_eq!(p.app.page, Home);
    }
    // A player can compare the historical forecasts mid-tour and return
    // to the same job without spending time or paying a new setup fee.
    use ui::origins::Command as History;
    let before = (p.app.g.day, p.app.g.cash);
    p.visit(
        Projects,
        &[
            Show(Roadmap),
            MapNode(1),
            Era(History::Project(1)),
            Era(History::Try),
            Era(History::Choose(2)),
            Era(History::Choose(1)),
            Show(Roadmap),
            Show(Projects),
        ],
    );
    assert_eq!((p.app.g.day, p.app.g.cash), before);
    p.deliver(1, false);
    p.research(9);
    checkpoint(Chapter::FirstTeam, &p);
    p.visit(Team, &[Show(Applicants(1)), Hire(1)]);
    p.upgrade(0, 1);
    p.deliver(8, false);
    p.click(Tutorial(3));

    // License first, then train a second version for recurring revenue.
    p.deliver(2, false);
    p.deliver(15, false);
    p.upgrade(1, 1);
    p.deliver(3, false);
    p.deliver(3, true);
    checkpoint(Chapter::Voice, &p);
    p.deliver(14, false);
    p.deliver(16, false);
    p.research(3);
    p.visit(Build, &[Move]);
    p.visit(Team, &[Show(Applicants(2)), Hire(2)]);
    p.upgrade(0, 2);
    checkpoint(Chapter::Development, &p);
    p.deliver(4, false);
    p.visit(Team, &[Show(Applicants(3)), Hire(3)]);
    p.upgrade(1, 2);
    p.deliver(5, false);
    p.deliver(5, true);
    checkpoint(Chapter::Studio, &p);
    checkpoint(Chapter::Teamwork, &p);
    p.deliver(17, false);

    for tech in [4, 6, 7, 8] {
        p.research(tech);
    }
    p.visit(Build, &[Move]);
    p.visit(Team, &[Show(Applicants(4)), Hire(4)]);
    p.upgrade(0, 3);
    p.visit(Build, &[Install(3)]);
    p.deliver(6, false);
    p.visit(Team, &[Show(Applicants(1)), Hire(1)]);
    p.upgrade(1, 3);
    p.courses();
    p.deliver(7, true);
    p.research(5);
    p.upgrade(0, 4);
    p.deliver(9, true);
    p.visit(Team, &[Show(Applicants(3)), Hire(3)]);
    p.upgrade(0, 5);
    p.courses();
    p.deliver(10, true);
    p.upgrade(1, 5);
    checkpoint(Chapter::Tools, &p);
    p.deliver(11, true);
    p.visit(Team, &[Show(Applicants(2)), Hire(2)]);
    p.upgrade(2, 4);
    p.courses();
    p.deliver(12, true);
    p.upgrade(2, 6);
    p.upgrade(3, 4);
    checkpoint(Chapter::Trial, &p);
    p.deliver(13, false);
    assert_eq!(p.app.page, Victory);
    assert_eq!(p.app.g.completed(), BRIEFS.len());
    assert_eq!(p.app.academy_count(), lesson::TOPICS.len());
    checkpoint(Chapter::Finale, &p);

    p.click(Show(Home));
    let (kind, _, _) = p.app.g.challenge();
    p.deliver(kind, true);

    // Continue from the same company. Schedule work, tune the active API and
    // open its archived version while protecting the first service contract.
    let role = p.app.g.team[1].role;
    p.visit(Team, &[Show(SideProjects), Assign(1, role), AwaitStaff]);
    assert_eq!((p.app.speed, p.app.g.benefit_days(role)), (0, 20));
    for id in [16, 15, 17, 20] {
        p.research(id);
    }
    checkpoint(Chapter::Services, &p);
    let slot = p.app.g.apis.iter().position(|a| a.kind == kind).unwrap();
    p.visit(
        Serving,
        &[
            Show(Inference(slot)),
            Optimization(slot, 1),
            Optimization(slot, 0),
            Optimization(slot, 2),
            Optimization(slot, 5),
            Show(Benchmarks(kind)),
            Show(Inference(slot)),
            Show(Serving),
        ],
    );
    assert!(p.app.g.optimization_enabled(slot, 1));
    assert!(p.app.g.benchmark_ready(slot));
    p.click(Show(Projects));
    p.click(Show(Library(p.app.chapter)));
    p.click(Show(Share(Some(kind))));
    p.click(OpenArchive(kind));
    assert!(p.app.g.library.public(kind).is_some());
    p.click(Show(Home));
    assert!(p.app.g.contract_ready());
    p.click(Speed(8));
    for _ in p.app.g.day..p.app.g.deadline {
        p.day();
    }
    assert_eq!(p.app.g.wins, 1);
    assert!(p.app.g.benchmark_count() >= 1);
    assert!(p.app.g.library.downloads() > 0);
    assert!(p.app.g.assignments.active.is_none());
}

mod navigation;
mod planning;
mod services;
mod staffing;
