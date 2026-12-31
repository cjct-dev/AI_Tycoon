use super::*;

impl App {
    pub(super) fn forced(&self) -> Page {
        if self.g.cash < 0 {
            Broke
        } else if self.g.event.is_some() {
            Incident
        } else if self
            .g
            .run
            .as_ref()
            .is_some_and(|r| r.decision || r.post_review || r.phase() == 6)
        {
            Report
        } else if self.g.pay_due().is_some() {
            PayReview
        } else {
            Home
        }
    }
    pub(super) fn open(&mut self, p: Page) {
        let previous = self.page;
        if previous != p {
            self.explain_approval = false;
        }
        if p == Assistants && previous != Assistants {
            self.bench.back = previous;
        }
        if p == Ledger && !matches!(previous, Ledger | History(_)) {
            self.bench.finances = previous == Experiments;
        }
        if let TestSetup(slot) = p
            && previous != p
        {
            self.trial_back = if previous == Contract {
                Contract
            } else {
                Inference(slot)
            };
        }
        self.trials.clear();
        self.voice_ms = None;
        self.highlight = None;
        self.profile.focused = false;
        if matches!(p, Profile | Trophies) && !matches!(previous, Profile | Trophies | Challenges) {
            self.profile = profile::Edit::from_lab(&self.g);
        }
        if p == Home {
            self.pending_pad = None;
            if let Some(crew) = self.g.selection.take()
                && self.draft
            {
                self.parked_staff = Some(crew);
            }
        }
        if p == Guide && previous != Guide {
            if previous == Origins {
                // Returning to the Academy must end a history / lesson visit.
                // The Try action selects the matching exercise explicitly.
                self.guide_back = Home;
            } else {
                self.open_lesson(previous);
            }
        }
        if matches!(p, Paper(_))
            && p != previous
            && !(previous == Origins && self.chronicle.back == p)
        {
            self.paper_crew = 0;
        }
        if p == Roadmap && previous != Origins {
            self.map_node = if previous == Projects && self.draft {
                self.plan.kind
            } else if let Some(goal) = self.g.pinned() {
                goal
            } else if self.draft {
                self.plan.kind
            } else {
                self.g.goal()
            };
        }
        if let Crew(edit) = p {
            self.squad = edit
                .and_then(|id| self.g.jobs().find(|r| r.plan.kind == id))
                .map_or_else(|| self.g.planning_team(), |r| r.staff);
        }
        if p == Arrange {
            self.area = if self.room && self.g.office > 0 {
                Zone::Racks
            } else {
                Zone::Desks
            };
            self.selected = None;
        }
        self.timer = 0.;
        self.page = if p == Home {
            self.forced()
        } else if p == Projects && self.g.run.is_some() && previous == Home {
            Work
        } else {
            p
        };
        if self.page == Home && self.pause_for_draft {
            self.pause_for_draft = false;
            if self.g.papers.ready.contains(&self.g.day) {
                self.speed = 0;
            }
        }
        if self.page == Home
            && let Some(id) = self.g.papers.watching
            && self.g.read_lock(id).is_none()
        {
            self.save = true;
            self.g.papers.watching = None;
            self.page = Paper(id);
            self.paper_crew = 0;
            self.speed = 0;
            self.tell(format!(
                "Northline published {}. Read it for free.",
                TECH[id].name
            ));
        }
        if self.page == Home
            && let Some(kind) = self.bench.ready
        {
            self.open_experiment(kind);
            return;
        }
        if self.page == Demo && previous != Demo {
            if matches!(previous, Memory | Guide | Origins) {
                self.video.resume_clock();
            } else {
                self.video = Default::default();
            }
        }
        let returning = self.shop_back == Some(self.page);
        if matches!(previous, Memory | ApiMemory(_) | Projects) && self.page == Compute {
            self.shop_back = Some(previous);
        } else if !matches!(
            self.page,
            // The power screen can open a history card and its Academy lesson.
            // Reading either one keeps the shop's incoming plan and preview.
            Compute
                | Cards(_)
                | Power
                | SellCard(_, _)
                | Build
                | Sell(_)
                | Arrange
                | Origins
                | Guide
        ) {
            self.shop_back = None;
        }
        if !matches!(self.page, Demo | Memory | Guide) && self.shop_back != Some(Memory) {
            self.preview_arch = None;
        }
        if self.page == Memory && !returning && !matches!(previous, Memory | Guide) {
            self.memory_back = if matches!(previous, Projects | ComparePlans | Demo | Report) {
                previous
            } else {
                Projects
            };
        }
        if let Cards(i) = self.page {
            self.slot = i;
            if self.g.pc(i) && !matches!(previous, Cards(_) | SellCard(_, _)) {
                self.bay = self.g.sockets(i)
                    [..frontier_lab::infrastructure::SOCKETS[self.g.rigs[i]]]
                    .iter()
                    .position(Option::is_none)
                    .unwrap_or(0);
            }
        }
        if self.page == Compute
            && !matches!(previous, Cards(_) | Power)
            && !(previous == Build && self.shop_back.is_some())
        {
            self.slot = if self.g.rigs.len() < SLOTS[self.g.office] {
                self.g.rigs.len()
            } else {
                0
            }
        }
        if self.page == Projects && self.draft {
            let available = self.g.idle_staff();
            if let Some(crew) = self.parked_staff.take().or(self.g.selection) {
                let present = crew & available;
                self.g.selection = (present != 0 && present != available).then_some(present);
                if present != crew {
                    self.tell("Some teammates are busy. Check your crew before starting.");
                }
            }
        }
        if self.page == Projects && !self.draft {
            let mut goal = self.g.goal();
            if self.g.jobs().any(|r| r.plan.kind == goal) {
                goal = ORDER
                    .into_iter()
                    .filter(|&i| !self.g.jobs().any(|r| r.plan.kind == i))
                    .min_by_key(|&i| {
                        (
                            self.g.lock(i).is_some(),
                            self.g.passed(i),
                            self.g.requires(i).is_some(),
                        )
                    })
                    .unwrap_or(goal);
            }
            self.pick(goal);
        }
        if self.page == Projects {
            self.draft = true;
        }
    }
    pub(super) fn project_plan(&self, i: usize) -> Plan {
        if let Some(run) = self.g.jobs().find(|r| r.plan.kind == i) {
            run.plan
        } else if self.draft && self.plan.kind == i {
            self.plan
        } else {
            let arch = match self.g.contract_requirement() {
                frontier_lab::contracts::Requirement::Design(arch)
                    if self.g.pursuing_contract() && i == self.g.goal() =>
                {
                    arch
                }
                _ => self.g.validated_design(i).unwrap_or(0),
            };
            Plan {
                kind: i,
                arch,
                recipe: 0,
                ..self.plan
            }
        }
    }
    pub(super) fn pick(&mut self, i: usize) {
        self.plan = self.project_plan(i);
        self.chapter = chapter(i);
    }
    /// Keyboard and the close button must return to the same parent,
    /// including temporary visits from another screen.
    pub(super) fn back(&self) -> Page {
        match self.page {
            page if page == self.forced() => Menu,
            Ledger if self.bench.finances => Experiments,
            History(_) => Ledger,
            Help => Menu,
            Trophies => Profile,
            Challenges => Trophies,
            Training | ComparePlans | Demo | Experiments => Projects,
            Assistants => self.bench.back,
            Origins => self.chronicle.back,
            Memory => self.memory_back,
            Guide => self.guide_back,
            ApiMemory(i) => Inference(i),
            TestSetup(_) => self.trial_back,
            SellCard(i, _) => Cards(i),
            Cards(_) | Power => Compute,
            Compute => self.shop_back.unwrap_or(Home),
            Build if self.shop_back.is_some() => Compute,
            Sell(_) | Arrange => Build,
            Retire(_) | Inference(_) | Benchmarks(_) => Serving,
            Fire(_) | SideProjects | Member(_) | Applicants(_) => Team,
            Offer(_) => PayReview,
            InferenceTech => Research,
            Paper(i) => {
                if i < 15 {
                    Research
                } else {
                    InferenceTech
                }
            }
            StopPaper(i) => Paper(i),
            Crew(None) | Roadmap => Projects,
            Crew(Some(_)) => Work,
            Share(Some(id)) => Library(chapter(id)),
            Share(None) => Report,
            Reset => Saves,
            _ => Home,
        }
    }
    pub fn key(&mut self, k: i32) {
        if self.typing() && k != 1073741892 {
            match k {
                8 => self.profile.delete(),
                27 => self.profile.focused = false,
                13 => self.act(ApplyProfile),
                _ => (),
            }
            return;
        }
        let action = match k {
            27 => Show(self.back()),
            9 if self.page == Home && self.g.office > 0 => Room(!self.room),
            32 if self.page == Demo => DemoPause,
            32 if self.page == Home => Speed(if self.speed == 0 { 1 } else { 0 }),
            49..=56 if self.forced() == Home => {
                let tab = TABS[(k - 49) as usize];
                Show(if self.page == tab { Home } else { tab })
            }
            1073741882 if self.forced() == Home => Show(Help),
            1073741883 => Show(if self.page == Saves { Home } else { Saves }),
            1073741892 => Screen,
            115 => Save,
            109 => Sound,
            _ => return,
        };
        self.act(action);
    }
}
