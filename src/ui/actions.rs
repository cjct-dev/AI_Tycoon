use super::*;

impl App {
    pub fn act(&mut self, a: Action) {
        self.dimmed_lab = None;
        self.sfx = 1;
        if !matches!(a, Rename | Screen) {
            self.profile.focused = false;
        }
        let mut resume = false;
        let was_won = self.g.won;
        let previous_medals = self.g.company.medals;
        let prior = self.g.completed();
        let tool_unlock = if matches!(a, Ship(_) | Publish | ShareRun) {
            self.g
                .run
                .as_ref()
                .filter(|r| r.passed() && !self.g.passed(r.plan.kind))
                .and_then(|r| frontier_lab::development::Assistant::for_release(r.plan.kind))
        } else {
            None
        };
        let before =
            matches!(a, Ship(_) | ShareRun | Publish | UseTeam).then(|| self.g.team.clone());
        let result = match a {
            ExplainApproval => {
                self.explain_approval = !self.explain_approval;
                return;
            }
            Pilot(cmd) => return self.bench_action(cmd),
            Era(cmd) => return self.history_action(cmd),
            Lab(id, choice) => {
                self.files.request = Some((id, choice));
                return;
            }
            Show(p) => {
                self.open(p);
                return;
            }
            DemoView(v) => {
                self.video.architecture = v;
                return;
            }
            DemoPause => {
                self.video.toggle();
                return;
            }
            DemoSeek(v) => {
                self.video.seek(v);
                return;
            }
            Room(room) => {
                self.room = room && self.g.office > 0;
                self.open(Home);
                return;
            }
            Rename => {
                self.profile.replacing = !self.profile.focused;
                self.profile.focused = true;
                return;
            }
            Founder(id) => {
                self.profile.founder = id;
                return;
            }
            Emblem(id) => {
                self.profile.logo = id;
                return;
            }
            ApplyProfile => {
                self.g
                    .rebrand(&self.profile.name, self.profile.logo, self.profile.founder)
            }
            Lights => {
                let mode = self.g.company.lighting.next();
                self.g.company.lighting = mode;
                self.save = true;
                if mode == frontier_lab::company::Lighting::Auto {
                    self.tell("The lab fades from daylight to evening and back over 120 days.");
                } else {
                    self.tell(format!(
                        "{} lighting. Energy costs stay the same.",
                        mode.label()
                    ));
                }
                return;
            }
            Exhibit(id) => self.g.showcase(id),
            AwaitSettlement => {
                if self.page == Contract && self.can_await_settlement() {
                    self.advance_days((self.g.deadline - self.g.day).min(60));
                }
                return;
            }
            AwaitStaff => {
                if (self.page == Home && self.g.idle_staff() == 0
                    || matches!(self.page, Home | SideProjects)
                        && self.g.assignments.active.is_some())
                    && let Some((days, _)) = self.next_staff_return()
                {
                    self.advance_days(days);
                }
                return;
            }
            Speed(n) => {
                self.speed = n;
                return;
            }
            Repeat(i)
                if self.page == Origins
                    && self.chronicle.back == Experiments
                    && self.bench.plan.kind == i =>
            {
                return self.bench_action(development::Command::Plan);
            }
            PreviewPlan(Plan { kind: i, .. }) | Repeat(i) => {
                self.open(Projects);
                self.page = Projects;
                self.draft = true;
                self.pick(i);
                if let PreviewPlan(plan) = a {
                    self.plan = plan;
                }
                return;
            }
            Tutorial(stage) => {
                self.g.tutorial = stage;
                self.save = true;
                if stage == 2 && self.page != Home && self.page != Menu {
                    self.tell("Tour ended. Resume any time from the menu.");
                    return;
                }
                self.open(if stage == 1 && self.g.run.is_none() && !self.g.passed(0) {
                    Projects
                } else {
                    Home
                });
                if stage == 1 && self.page == Projects {
                    self.pick(0);
                }
                if stage == 3 {
                    self.confetti = 3.;
                    self.sfx = 2;
                    self.tell("Tour complete! Your lab is ready for bigger challenges.");
                }
                return;
            }
            Focus(prop) => {
                match prop {
                    Prop::Desk(i) => self.open(Member(i)),
                    Prop::Rig(i) => {
                        self.open(if self.g.pc(i) { Cards(i) } else { Compute });
                        self.slot = i;
                    }
                    Prop::RackBay(pad) => {
                        self.open(Compute);
                        self.pending_pad = Some(pad);
                        if self.g.rigs.len() == SLOTS[self.g.office]
                            && let Some(s) = self.g.rigs.iter().position(|&k| k < 2)
                        {
                            self.slot = s;
                        }
                    }
                    Prop::Plant => self.open(Power),
                    Prop::Facility(_) => self.open(Build),
                    Prop::Trophy(_) => self.open(Trophies),
                    Prop::Run(kind) => {
                        self.act(Inspect(kind));
                        return;
                    }
                    Prop::Paper(k) => self.open(Paper(k)),
                    Prop::Pilot(k) => self.open_experiment(k),
                }
                self.highlight = Some(prop);
                return;
            }
            Area(z) => {
                self.area = z;
                self.selected = None;
                return;
            }
            Pad(i) => {
                if let Some(pad) = self.selected.take() {
                    if i == pad {
                        return;
                    }
                    self.g.arrange(self.area, pad, i)
                } else {
                    if self.g.occupant_at(self.area, i).is_some() {
                        self.selected = Some(i)
                    } else {
                        self.tell("Pick an occupied spot first.")
                    }
                    return;
                }
            }
            Rotate => {
                if let Some(pad) = self.selected {
                    self.g.turn_desk(pad)
                } else {
                    return;
                }
            }
            RestorePlan => {
                self.g.layout = Default::default();
                self.selected = None;
                Ok("Restored the original floor plan.".into())
            }
            Browse(n) => {
                self.pick(ORDER[n * PAGE_SIZE]);
                return;
            }
            Architecture(i) => {
                if matches!(self.page, Demo | Memory) {
                    self.preview_arch = (i != self.plan.arch).then_some(i);
                } else {
                    self.plan.arch = i;
                }
                return;
            }
            UseDesign => {
                if matches!(self.page, Demo | Memory) && self.can_use_design() {
                    self.plan.arch = self.preview_arch.take().unwrap();
                    self.open(self.back());
                }
                return;
            }
            Method(i) => {
                self.plan.recipe = i;
                return;
            }
            Publish => self.g.publish(),
            ShareRun => self.g.share(),
            Install(i) => self.g.construct(i),
            Remove(i) => self.g.dismantle(i),
            Select(i) => {
                self.explain_approval = false;
                self.pick(i);
                return;
            }
            ChoosePlan(curated, deep) => {
                self.plan.curated = curated;
                self.plan.deep = deep;
                self.open(Projects);
                return;
            }
            Data(v) => {
                self.plan.curated = v;
                return;
            }
            Deep(v) => {
                self.plan.deep = v;
                return;
            }
            Distill(v) => {
                resume = true;
                self.g.post_train(v)
            }
            Start => {
                resume = true;
                if self.g.tutorial == 0 {
                    self.g.tutorial = 1;
                }
                self.g.start(self.plan)
            }
            Review(b) => {
                resume = true;
                self.g.review(b)
            }
            Audit => {
                resume = true;
                self.g.audit()
            }
            Ship(b) => self.g.release(b),
            Hire(i) => self.g.hire(i),
            Recruit(role, track) => self.g.recruit(role, track),
            Teach(i) => self.g.teach(i),
            Class(i, skill) => self.g.train_skill(i, skill),
            Visit(event) => self.g.visit(event),
            Settle(i, b) => self.g.settle_pay(i, b),
            Sponsor(i) => self.g.sponsor_course(i),
            KeepAll => self.g.match_all_offers(),
            Dismiss(i) => self.g.dismiss(i),
            Move => self.g.expand(),
            Slot(i) => {
                self.slot = i;
                return;
            }
            Bay(i) => {
                self.bay = i;
                return;
            }
            FitCard(i) => self.g.fit_card(self.slot, self.bay, i),
            RemoveCard(s, b) => self.g.sell_card(s, b),
            Rehouse => self.g.rehouse(self.slot),
            UpgradeFeed => self.g.upgrade_feed(),
            Buy(i) => self.g.buy(i, self.slot),
            Lease(i) => self.g.lease(i),
            PreviewTiming => {
                self.voice_ms = self.voice_ms.is_none().then_some(0.);
                return;
            }
            Explore(e) => {
                self.voice_ms = None;
                self.lesson.explore(e);
                return;
            }
            PinGoal(i) => {
                if i >= BRIEFS.len() || self.g.won || self.g.passed(i) {
                    return;
                }
                self.g.company.target = (self.g.pinned() != Some(i)).then_some(i);
                self.map_node = i;
                self.save = true;
                self.dimmed_lab = None;
                if self.g.pinned().is_none() {
                    self.tell("Back to suggested milestones. Pick any project at any time.");
                } else if self.g.tutorial < 2 {
                    self.tell("Route saved. Finish or end Pip's tour to follow it from the lab.");
                } else {
                    self.tell(format!(
                        "Following {}. Next up, {}. Other routes stay open.",
                        BRIEFS[i].title,
                        BRIEFS[self.g.goal()].title
                    ));
                }
                return;
            }
            MapNode(i) => {
                self.map_node = i;
                return;
            }
            Study(i) => {
                resume = true;
                self.g.begin_paper(i, self.paper_crew)
            }
            PaperStaff(i) => {
                self.toggle_paper_staff(i);
                return;
            }
            PublishPaper(i) => self.g.publish_paper(i),
            CancelPaper(i) => self.g.cancel_paper(i),
            ReadPaper(i) => self.g.read_paper(i),
            WaitPaper(i) => {
                self.wait_for_paper(i);
                return;
            }
            Inspect(kind) => {
                match self.g.focus_run(kind) {
                    Ok(_) => {
                        self.save = true;
                        self.open(Report);
                    }
                    Err(e) => self.tell(e),
                }
                return;
            }
            TogglePerson(name) => {
                self.squad ^= 1 << name;
                return;
            }
            ChooseTeam(mask) => {
                self.squad = mask;
                return;
            }
            UseTeam => match self.page {
                Crew(Some(kind)) => self.g.reassign(kind, self.squad),
                Crew(None) => {
                    self.g.selection = (self.squad != self.g.idle_staff()).then_some(self.squad);
                    self.open(Projects);
                    return;
                }
                _ => return,
            },
            Assign(i, role) => self.g.assign_skill(i, role),
            CancelProject => self.g.cancel_assignment(),
            OpenArchive(id) => self.g.open_archive(id),
            Priority => {
                self.g.priority = !self.g.priority;
                Ok("Compute allocation updated.".into())
            }
            TrialSwitch(_) | TrialPrice | TrialPrecision => {
                if let TestSetup(slot) = self.page
                    && let Some(mut trial) = self.trial_lab(slot)
                {
                    let result = match a {
                        TrialPrecision => trial.toggle_compact(slot),
                        TrialPrice => trial.cycle_price(slot),
                        TrialSwitch(index) => trial.toggle_optimization(slot, index),
                        _ => unreachable!(),
                    };
                    match result {
                        Ok(_) => {
                            self.trials.push(inference::Trial::capture(&trial, slot));
                            if self.trials.len() > 32 {
                                self.trials.remove(0);
                            }
                        }
                        Err(why) => {
                            self.sfx = 4;
                            self.tell(why);
                        }
                    }
                }
                return;
            }
            TrialUndo => {
                self.trials.pop();
                return;
            }
            TrialApply => {
                // Every point is the result of a legal switch on a copy.
                // The clock stays stopped and navigation clears the draft.
                let TestSetup(slot) = self.page else { return };
                let Some(change) = self.trials.last() else {
                    return;
                };
                if !change.apply(&mut self.g, slot) {
                    return;
                }
                self.save = true;
                self.open(self.trial_back);
                self.tell("Applied your tested settings to the live API.");
                return;
            }
            Optimization(slot, index) => self.g.toggle_optimization(slot, index),
            Compact(i) => self.g.toggle_compact(i),
            Price(i) => self.g.cycle_price(i),
            Drop(i) => self.g.retire(i),
            Loan => self.g.finance(),
            Resolve(b) => self.g.resolve(b),
            Restart => {
                let settings = crate::save::Preferences::capture(self);
                let files = std::mem::take(&mut self.files);
                *self = Self::new(crate::fresh_lab());
                self.files = files;
                settings.apply(self);
                Ok("New lab founded.".into())
            }
            Motion => {
                self.reduced_motion = !self.reduced_motion;
                return;
            }
            Sound => {
                self.sound = !self.sound;
                self.tell(if self.sound { "Sound on" } else { "Sound off" });
                return;
            }
            Save => {
                self.save = true;
                self.tell("Game saved.");
                return;
            }
            Quit => {
                self.quit = true;
                return;
            }
            Screen => {
                self.screen = !self.screen;
                return;
            }
            Learn => {
                self.lesson.step();
                return;
            }
            Rewind => {
                self.lesson.rewind();
                return;
            }
            Threshold(v) => {
                self.lesson.move_cutoff(v);
                return;
            }
        };
        match result {
            Err(s) => {
                self.sfx = 4;
                self.tell(s)
            }
            Ok(s) => {
                self.dimmed_lab = None;
                self.save = true;
                self.sfx = 2;
                if matches!(a, Start) {
                    self.draft = false;
                    self.parked_staff = None;
                }
                if resume && self.speed == 0 {
                    self.speed = 1
                }
                let earned = self.g.recognize();
                let new_medal = self
                    .g
                    .company
                    .medals
                    .iter()
                    .zip(previous_medals)
                    .position(|(&day, old)| day > old);
                let s = if let Some(i) = new_medal {
                    format!("Medal! {}. {s}", frontier_lab::challenges::NAMES[i])
                } else {
                    s
                };
                if earned.is_some() || new_medal.is_some() || prior < self.g.completed() {
                    self.confetti = 3.;
                }
                if matches!(a, Ship(_) | Publish | ShareRun) {
                    self.speed = 0
                }
                if let Buy(k) = a {
                    self.room = k >= 2;
                    if self.room
                        && let Some(to) = self.pending_pad.take()
                        && self.g.occupant_at(Zone::Racks, to).is_none()
                    {
                        let from = self.g.layout.at(Zone::Racks, self.slot);
                        let _ = self.g.arrange(Zone::Racks, from, to);
                    }
                }
                if matches!(a, FitCard(_) | Rehouse)
                    && let Some(n) = self.g.sockets(self.slot)
                        [..frontier_lab::infrastructure::SOCKETS[self.g.rigs[self.slot]]]
                        .iter()
                        .position(Option::is_none)
                {
                    self.bay = n;
                }
                let next = match a {
                    Ship(_) | Publish | ShareRun if !was_won && self.g.won => Victory,
                    Hire(_) | Recruit(_, _) | Teach(_) | Class(_, _) | Dismiss(_) => Team,
                    Visit(_) => {
                        if self.speed == 0 {
                            self.speed = 1
                        }
                        Home
                    }
                    Settle(_, _) | Sponsor(_) if self.g.pay_due().is_some() => PayReview,
                    Move if self.page == Build => Build,
                    Move | Buy(_) | Lease(_) => Compute,
                    FitCard(_) | Rehouse | RemoveCard(_, _) => Cards(self.slot),
                    UpgradeFeed => Power,
                    Install(_) | Remove(_) => Build,
                    Study(_) => Home,
                    PublishPaper(_) | ReadPaper(_) if self.draft => Projects,
                    PublishPaper(i) | ReadPaper(i) | CancelPaper(i) => {
                        if i < 15 {
                            Research
                        } else {
                            InferenceTech
                        }
                    }
                    UseTeam if self.g.pay_due().is_some() => PayReview,
                    UseTeam => Work,
                    Assign(_, _) | CancelProject => SideProjects,
                    OpenArchive(i) => Library(chapter(i)),
                    Drop(_) | Compact(_) | Price(_) | Priority => Serving,
                    Loan if self.page == Ledger => Ledger,
                    _ => Home,
                };
                if !matches!(
                    a,
                    Compact(_)
                        | Buy(_)
                        | Price(_)
                        | Priority
                        | Lease(_)
                        | Optimization(_, _)
                        | Rotate
                        | RestorePlan
                        | Pad(_)
                ) {
                    self.open(next)
                }
                if let Some(tool) = tool_unlock {
                    self.tell(format!(
                        "{} unlocked. Choose Tools on the project board for future work.",
                        tool.name()
                    ));
                    return;
                }
                if let Some(before) = before {
                    let mut gained = Vec::new();
                    for (old, p) in before.iter().zip(&self.g.team) {
                        for (skill, label) in frontier_lab::careers::SKILLS.iter().enumerate() {
                            if p.rank(skill) > old.rank(skill) {
                                gained.push(format!(
                                    "{} reached {label} {}.",
                                    NAMES[p.name],
                                    p.rank(skill)
                                ));
                            }
                        }
                    }
                    if !gained.is_empty() {
                        let msg = if gained.len() <= 2 {
                            gained.join(" ")
                        } else {
                            format!("{} new skill ranks. See Team for details.", gained.len())
                        };
                        self.tell(format!("{s} {msg}"));
                        return;
                    }
                }
                self.tell(s);
            }
        }
    }
}
