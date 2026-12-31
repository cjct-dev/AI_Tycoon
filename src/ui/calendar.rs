use super::*;

impl App {
    pub(super) fn can_await_settlement(&self) -> bool {
        let g = &self.g;
        g.won
            && !g.paused()
            && g.day < g.deadline
            && g.served() == g.load()
            && g.cash.saturating_add(g.net()) >= 0
            && (g.contract_secured() || g.contract_out_of_time() || g.contract_ready())
    }

    // Use normal days so service, bills and concurrent work keep running.
    // Never answer a decision or automatically resume after the wait.
    pub(super) fn advance_days(&mut self, days: i32) {
        let settlement = self.page == Contract;
        self.speed = 1;
        self.open(Home);
        for _ in 0..days {
            if !self.playing() {
                break;
            }
            if self.g.cash.saturating_add(self.g.net()) < 0 {
                self.tell("Tomorrow's bills exceed cash. Check Finances before advancing.");
                break;
            }
            if settlement && !self.can_await_settlement() {
                self.tell("Service changed. Check the contract before continuing.");
                break;
            }
            self.tick_day(true);
        }
        self.speed = 0;
        self.save = true;
    }

    pub fn tick(&mut self) {
        if self.playing() {
            self.tick_day(false);
        }
    }

    fn tick_day(&mut self, waiting: bool) {
        let (cycle, wins) = (self.g.cycle, self.g.wins);
        let gains = self.g.team.iter().map(|p| p.gaining() as i32).sum::<i32>();
        let away = self
            .g
            .team
            .iter()
            .find(|p| p.course == 1)
            .map(|p| (p.name, p.career.visit));
        let cloud = self.g.cloud();
        let prior_warning = self.g.forecast_needs_attention();
        let before = self.g.streaks;
        let finishing = self.g.assignments.active.filter(|a| a.days == 1);
        let paper_done = self
            .g
            .papers
            .active
            .iter()
            .find(|a| a.left == 1)
            .map(|a| a.tech);
        let pilot = self.g.development.active.filter(|a| a.left == 1);
        let award = self.g.contract_award();
        self.g.tick();
        if self.g.recognize().is_some() {
            self.confetti = 3.;
            self.save = true;
        }
        self.page = self.forced();
        if let Some(a) = pilot {
            self.bench.ready = Some(a.result.kind);
        }
        let alert = self
            .g
            .papers
            .watching
            .filter(|&id| self.g.day >= self.g.paper_rival_day(id) && !self.g.tech[id]);
        let lease_ended = cloud > 0 && self.g.cloud() == 0;
        let forecast = !prior_warning && self.g.forecast_needs_attention();
        if paper_done.is_some() || alert.is_some() {
            self.pause_for_draft = paper_done.is_some() && self.page != Home;
        }
        if pilot.is_some()
            || paper_done.is_some()
            || alert.is_some()
            || finishing.is_some()
            || waiting && (away.is_some() || lease_ended || forecast)
        {
            self.speed = 0;
            self.save = true;
        }
        if self.page != Home {
            self.timer = 0.;
        } else if let Some(id) = alert {
            self.g.papers.watching = None;
            self.open(Paper(id));
            self.tell(format!(
                "A rival has published {}. Read the paper for free.",
                TECH[id].name
            ));
        } else if paper_done.is_some()
            && let Some(id) = self.g.next_draft()
        {
            let n = self.g.draft_count();
            self.tell(if n > 1 {
                format!("{n} drafts ready. Review {} first.", TECH[id].name)
            } else {
                format!("{} paper ready. Publish to unlock it.", TECH[id].name)
            });
            self.sfx = 2;
        } else if let Some(i) = self
            .g
            .streaks
            .iter()
            .enumerate()
            .position(|(i, &n)| n == frontier_lab::benchmarks::STREAK && before[i] < n)
        {
            self.tell(format!(
                "{} benchmark! +{} and 1 RP. Reputation {}/100.",
                BRIEFS[i].title,
                money(frontier_lab::benchmarks::prize(i)),
                self.g.rep
            ));
            self.confetti = 2.;
            self.sfx = 2;
            self.save = true;
        } else if let Some(a) = finishing {
            self.tell(format!(
                "{} finished {}. Active for 20 days.",
                NAMES[a.person],
                frontier_lab::assignments::project(a.role).unwrap().name
            ));
            self.sfx = 2;
        } else if let Some((name, visit)) = away {
            if let Some(v) = visit {
                self.tell(format!(
                    "{} returned from the {}. Reputation {}/100{}.",
                    NAMES[name],
                    v.label().to_lowercase(),
                    self.g.rep,
                    if v == frontier_lab::careers::Visit::Conference {
                        " and 1 RP"
                    } else {
                        ""
                    }
                ));
            } else {
                self.tell("Training complete. Check new skill ranks in Team.");
            }
            self.sfx = 2;
            if self.g.jobs().next().is_none()
                && self.g.papers.active.is_empty()
                && self.g.development.active.is_none()
                && self.g.team.iter().all(|p| p.course == 0)
                && self.g.assignments.active.is_none()
                && !self.g.won
                && self.g.papers.watching.is_none()
            {
                self.speed = 0;
            }
        } else if gains < self.g.team.iter().map(|p| p.gaining() as i32).sum::<i32>() {
            self.tell("Your team gained a skill rank through practice.");
            self.sfx = 2
        } else if lease_ended {
            self.tell("Cloud lease ended. Check the load on your own machines.");
        } else if forecast && waiting {
            self.tell("New incident forecast. Check the lab before continuing.");
        } else if forecast && self.speed > 1 {
            self.speed = 1;
            self.tell("A new forecast just arrived. Time slowed to 1x.");
        }
        if cycle != self.g.cycle {
            self.speed = 0;
            if wins != self.g.wins {
                self.confetti = 3.;
                self.tell(format!(
                    "Contract fulfilled! +{}. Reputation {}/100.",
                    money(award),
                    self.g.rep
                ))
            } else {
                self.tell("Contract missed. Check the finance journal for the settlement.")
            }
        }
        if self.page != Home {
            self.sfx = 3;
        } else if let Some(kind) = self.bench.ready {
            self.open_experiment(kind);
            self.sfx = 2;
        }
        if self.g.day % 5 == 0 || self.page != Home || cycle != self.g.cycle {
            self.save = true
        }
    }
}
