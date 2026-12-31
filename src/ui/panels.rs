use super::*;

impl App {
    pub(super) fn modal(&mut self, c: &mut Canvas, t: f32) {
        let (title, i) = match self.page {
            Projects => ("Project board", 0),
            Experiments => ("Experiments", 3),
            Assistants => ("Lab tools", 2),
            Origins => ("AI history", 6),
            Training => ("Training method", 3),
            ComparePlans => ("Compare runs", 0),
            Memory | ApiMemory(_) => ("Model size & memory", 2),
            Demo => ("Model lab", 0),
            Cards(_) => ("PC workshop", 2),
            Power => ("Power & cooling", 2),
            Reputation => ("Reputation", 10),
            Profile => ("Lab profile", 7),
            Saves => ("Saved labs", 6),
            Trophies => ("Trophy case", 9),
            Challenges => ("Lab challenges", 9),
            Team | Member(_) => ("People & training", 1),
            Applicants(_) => ("Recruitment", 1),
            PayReview => ("Pay reviews", 1),
            Offer(_) => ("Retention options", 1),
            Compute => ("Compute market", 2),
            Research => ("Research papers", 3),
            InferenceTech => ("Serving papers", 3),
            Paper(_) => ("Research paper", 3),
            StopPaper(_) => ("Stop research?", 3),
            Work => ("Active projects", 0),
            Crew(_) => ("Project team", 1),
            Roadmap => ("Model map", 0),
            SideProjects => ("Staff projects", 1),
            Contract => ("Service contract", 9),
            Library(_) => ("Model library", 6),
            Share(_) => ("Open-source release", 6),
            Serving => ("Model serving", 4),
            Benchmarks(_) => ("Client benchmarks", 9),
            Inference(_) => ("Optimize inference", 2),
            TestSetup(_) => ("Test inference settings", 2),
            Ledger => ("Lab finances", 5),
            Guide => ("Lab academy", 6),
            Build => ("Build & expand", 8),
            History(_) => ("Release history", 9),
            Help => ("How to play", 12),
            Report => {
                let Some(r) = &self.g.run else { return };
                (
                    if r.decision {
                        "Review checkpoint"
                    } else if r.post_review {
                        "Post-training choice"
                    } else if r.phase() == 6 {
                        "Evaluation results"
                    } else {
                        "Training run"
                    },
                    0,
                )
            }
            Menu => return self.menu(c),
            Home | Arrange => return,
            _ => return self.dialog(c),
        };
        c.card(Rect(140, 60, 1160, 680));
        icon(c, i, 161, 68, 62);
        c.text(235, 79, 6, title, NAVY);
        if matches!(
            self.page,
            Guide | Training | Memory | ApiMemory(_) | Share(_) | Benchmarks(_)
        ) {
            self.lesson_button(c);
        } else if matches!(self.page, TestSetup(_)) {
            c.fit(617, 87, 263, 2, "Preview only   /   Time paused", LILAC);
        } else if self.page == Trophies {
            self.button(
                c,
                Rect(578, 78, 300, 41),
                &format!(
                    "Challenges   {}/{}    >",
                    self.g.company.medal_count(),
                    frontier_lab::challenges::NAMES.len()
                ),
                Show(Challenges),
                LILAC,
            );
        } else if self.forced() == Report && self.page == Serving {
            self.button(
                c,
                Rect(645, 80, 209, 37),
                "Back to release",
                Show(Home),
                SKY,
            );
        } else if matches!(self.page, Serving | Inference(_)) {
            let kind = match self.page {
                Inference(i) => self.g.apis.get(i).map_or(0, |a| a.kind),
                _ => self
                    .g
                    .apis
                    .iter()
                    .find(|a| self.g.streaks[a.kind] < frontier_lab::benchmarks::STREAK)
                    .or(self.g.apis.first())
                    .map_or(0, |a| a.kind),
            };
            self.button(
                c,
                Rect(585, 78, 295, 41),
                &format!(
                    "Benchmarks   {}/{}    >",
                    self.g.benchmark_count(),
                    BRIEFS.len()
                ),
                Show(Benchmarks(kind)),
                BOX,
            );
        } else if self.page == Report && self.forced() == Report && self.g.offer_bridge() {
            self.button(
                c,
                Rect(695, 80, 192, 37),
                &format!("Borrow ${}k   1% / day", self.g.credit_limit() / 1000),
                Loan,
                GOLD,
            )
        }
        icon(c, 5, 899, 80, 37);
        c.fit(944, 86, 135, 4, &money(self.g.cash), MINT);
        icon(c, 3, 1086, 80, 37);
        c.fit(1131, 86, 92, 4, &format!("{} RP", self.g.science), LILAC);
        if self.page != self.forced() {
            let dest = self.back();
            self.close(c, Rect(1230, 79, 42, 38), Show(dest))
        } else {
            self.menu_button(c, 1229, 79);
        }
        if self.page == Report {
            self.button(c, Rect(548, 80, 137, 37), "Model size", Show(Memory), BOX);
        }
        c.rect(166, 139, 1108, 2, BOX);
        match self.page {
            Projects => self.projects(c, t),
            Experiments => self.experiments(c),
            Assistants => self.assistants(c),
            Origins => self.origins(c),
            Demo => self.demo(c, t),
            Memory => self.memory(c, None),
            ApiMemory(slot) => self.memory(c, Some(slot)),
            Training => self.training(c),
            ComparePlans => self.compare_plans(c),
            Cards(i) => self.cards(c, i),
            Power => self.power_panel(c),
            Reputation => self.reputation(c),
            Profile => self.profile(c),
            Saves => self.saved_labs(c),
            Trophies => self.trophies(c),
            Challenges => self.challenges(c),
            Team | Member(_) => self.team(c),
            Applicants(role) => self.applicants(c, role),
            PayReview => self.pay_reviews(c),
            Offer(i) => self.retention(c, i),
            Compute => self.compute(c),
            Research | InferenceTech | Paper(_) | StopPaper(_) => self.research(c),
            Roadmap => self.roadmap(c),
            Work => self.work(c),
            Crew(kind) => self.crew(c, kind),
            SideProjects => self.assignments(c),
            Contract => self.contract(c),
            Library(n) => self.library(c, n),
            Share(id) => self.sharing(c, id),
            Serving => self.serving(c),
            Benchmarks(kind) => self.benchmarks(c, kind),
            Inference(i) => self.tune(c, i),
            TestSetup(i) => self.plot_trial(c, i),
            Ledger => self.ledger(c),
            Guide => self.guide(c),
            Build => self.build(c),
            History(page) => self.history(c, page),
            Report => self.report(c),
            Help => self.help(c),
            _ => (),
        }
    }
    fn menu(&mut self, c: &mut Canvas) {
        // A pending decision can be saved and resumed. Keep management
        // actions out of the menu until the decision has been resolved.
        let pending = self.forced() != Home;
        let top = if pending { 157 } else { 83 };
        c.card(Rect(440, top, 560, H - 2 * top));
        icon(c, 7, 561, top + 18, 77);
        c.text(650, top + 34, 7, "Frontier Lab", NAVY);
        c.center(
            720,
            top + 98,
            2,
            &format!(
                "Day {}     /     Time paused     /     {} of {} briefs passed",
                self.g.day,
                self.g.completed(),
                BRIEFS.len()
            ),
            MUTED,
        );
        for (i, (label, action)) in [
            (
                if pending {
                    "Return to decision"
                } else {
                    "Back to the lab"
                },
                Show(Home),
            ),
            ("How to play    [F1]", Show(Help)),
            (
                match self.g.tutorial {
                    0 => "Start beginner tour",
                    1 => "End beginner tour",
                    _ => "Resume beginner tour",
                },
                if self.g.tutorial == 1 {
                    Tutorial(2)
                } else {
                    Tutorial(1)
                },
            ),
            ("Lab profile & trophies", Show(Profile)),
            ("Save game    [S]", Save),
            (
                if self.reduced_motion {
                    "Motion reduced"
                } else {
                    "Motion on"
                },
                Motion,
            ),
            (
                if self.sound {
                    "Sound on    [M]"
                } else {
                    "Sound off    [M]"
                },
                Sound,
            ),
            (
                if self.screen {
                    "Switch to windowed    [F11]"
                } else {
                    "Switch to fullscreen    [F11]"
                },
                Screen,
            ),
            ("New game & saved labs    [F2]", Show(Saves)),
            ("Save and quit", Quit),
        ]
        .into_iter()
        .filter(|(_, action)| !pending || !matches!(action, Show(Profile | Help) | Tutorial(_)))
        .enumerate()
        {
            self.button(
                c,
                Rect(486, top + 132 + 49 * i as i32, 468, 41),
                label,
                action,
                if i == 0 { MINT } else { BOX },
            )
        }
    }
    fn help(&mut self, c: &mut Canvas) {
        for(i,(art,title,description)) in [
            (0,"Take a job","Choose a project, check the target and start training. Time advances automatically until you need to make a decision."),
            (3,"Pass a review","Compare the benefit of extra work with the cost. Passing new briefs unlocks bigger jobs. Spend research points (RP) on new technology."),
            (5,"Get paid","Sell a license for cash or host an API for daily income. Publish a study for research points or open the model for others to use."),
            (2,"Share compute","Training and serving share compute units (CU). Buy or rent more to meet demand. Tune live APIs to earn client benchmark awards."),
            (1,"Grow sustainably","Watch daily costs. Hire specialists, train them on courses, build facilities or move to a larger office. Click objects in the lab to manage them."),
            (6,"Learn at your own pace","Try Academy experiments at any time. Advanced trials are speculative scenarios. All money, performance and technology milestones are game rules.")
        ].into_iter().enumerate(){
            let x=170+555*(i%2)as i32;
            let y=156+141*(i/2)as i32;
            c.round(Rect(x,y,542,130),15,INSET);
            icon(c,art,x+12,y+27,76);
            c.text(x+98,y+13,4,title,NAVY);
            c.wrap(x+98,y+45,431,2,description,MUTED);
        }
        c.text(174,592,2,"Space    Pause or resume        1 - 8    Open panels        Esc or right click    Back or menu        F11    Fullscreen",MUTED);
        c.text(174,621,2,"S    Save        F2    New lab or switch saves        M    Sound effects        F1    Help        Time stops in every panel.",MUTED);
        self.button(
            c,
            Rect(171, 661, 343, 46),
            "Beginner tour",
            Tutorial(1),
            SKY,
        );
        self.button(
            c,
            Rect(537, 661, 351, 46),
            "Try the Academy",
            Show(Guide),
            BOX,
        );
        self.button(
            c,
            Rect(911, 661, 355, 46),
            "Return to lab",
            Show(Home),
            MINT,
        );
    }
    fn dialog(&mut self, c: &mut Canvas) {
        let g = &self.g;
        let mut sale_blocked = false;
        let (i, head, text, left, right, la, ra) = match self.page {
            Reset => (
                7,
                "Replace this lab?",
                format!(
                    "This replaces {} in slot {} with a new lab, a single computer and $4,200. Other slots and Academy badges are safe.",
                    g.company.name,
                    self.files.active + 1
                ),
                "Cancel",
                "Replace current lab".into(),
                Show(Saves),
                Restart,
            ),
            Withdraw => (
                3,
                "End this trial?",
                format!(
                    "A private report ends this trial and reimburses 90% of project spending. Reputation change {:+}. Start a new run to qualify for release.",
                    g.reputation_change(frontier_lab::reputation::Reason::PrivateReport(
                        g.run.as_ref().unwrap().plan.kind
                    ))
                ),
                "Return to review",
                "File private report".into(),
                Show(Home),
                Ship(false),
            ),
            Retire(i) => (
                4,
                "Retire this API?",
                format!(
                    "Retire {} and free {} CU. To offer it again you'll need to train and host a new version.",
                    BRIEFS[g.apis[i].kind].title,
                    g.api_load(&g.apis[i])
                ),
                "Keep API",
                "Retire API".into(),
                Show(Serving),
                Drop(i),
            ),
            Fire(i) => (
                1,
                "Let this person go?",
                format!(
                    "{} will leave immediately. The lab will lose their skills. Reputation change {:+}.",
                    NAMES[g.team[i].name],
                    g.reputation_change(frontier_lab::reputation::Reason::Dismissed(
                        g.team[i].name
                    ))
                ),
                "Keep teammate",
                "Confirm dismissal".into(),
                Show(Team),
                Dismiss(i),
            ),
            SellCard(s, b) => {
                let sale = g.proposed_sale(s, b);
                sale_blocked = sale.is_err();
                let message = match sale {
                    Ok((change, gpu)) => {
                        let next = change.after;
                        format!(
                            "Trade in the {} for {}. Capacity falls to {} CU. {} of {} CU of customer demand would still be served. Your cash flow would be {} per day.",
                            gpu.name,
                            money(gpu.trade_in()),
                            next.capacity(),
                            next.served(),
                            next.load(),
                            delta(next.net())
                        )
                    }
                    Err(reason) => reason,
                };
                (
                    2,
                    "Sell this graphics card?",
                    message,
                    "Keep card",
                    "Sell GPU".into(),
                    Show(Cards(s)),
                    RemoveCard(s, b),
                )
            }
            Sell(i) => (
                8,
                "Remove this facility?",
                format!(
                    "Sell the {} for {} and free one space. The team will lose this benefit. Courses and runs already started keep their original plans.",
                    FACILITIES[i].name,
                    money(FACILITIES[i].cost / 2)
                ),
                "Cancel",
                "Sell facility".into(),
                Show(Build),
                Remove(i),
            ),
            Victory => (
                9,
                "The ASI trial is complete!",
                format!(
                    "You cleared the fictional trial on day {} with {}/{} briefs passed. Older API demand now falls faster. Check Serving, explore missed projects and compete for 60-day contracts.",
                    g.day,
                    g.completed(),
                    BRIEFS.len()
                ),
                "Release history",
                "Keep playing".into(),
                Show(History(0)),
                Show(Home),
            ),
            Incident => {
                let (h, s, a, b) = INCIDENTS[g.event.unwrap()];
                let event = g.event.unwrap();
                let description = if let Some(r) = g.incident_target(event) {
                    let score = r.score();
                    let detail = match event {
                        1 | 5 => format!(
                            "If you decline, score {score} falls to {} against a target of {}.",
                            (score - if event == 1 { 4 } else { 3 }).max(1),
                            r.brief().target
                        ),
                        8 => format!(
                            "Assurance {} falls to {}. Target {}.",
                            r.assurance,
                            (r.assurance - 5).max(1),
                            r.brief().safety
                        ),
                        7 => format!(
                            "Now {score}/{} score and {}/{} assurance.",
                            r.brief().target,
                            r.assurance,
                            r.brief().safety
                        ),
                        _ => String::new(),
                    };
                    format!("{}   /   {s} {detail}", r.brief().title)
                } else if event == 4 {
                    format!(
                        "A college wants your team to teach a workshop. Earn +{} reputation at your current standing of {}/100.",
                        8.min(100 - g.rep),
                        g.rep
                    )
                } else if event == 9 {
                    format!(
                        "A partner asks for an evaluation dataset other labs can reuse. Earn +2 research points and +{} reputation at your current standing of {}/100.",
                        5.min(100 - g.rep),
                        g.rep
                    )
                } else if matches!(event, 2 | 10) {
                    let mut next = g.clone();
                    let _ = next.resolve(false);
                    let affected = if event == 2 {
                        format!("{} APIs lose 40 days of demand.", g.apis.len())
                    } else {
                        g.apis.last().map_or(String::new(), |api| {
                            format!("{} loses 30 days of demand.", BRIEFS[api.kind].title)
                        })
                    };
                    format!(
                        "{} {affected} Declining costs {} reputation. At today's prices, API revenue would go from {}/day to {}/day.",
                        if event == 2 {
                            "Traffic has shifted."
                        } else {
                            "A client lost access."
                        },
                        g.rep - next.rep,
                        money(g.income()),
                        money(next.income())
                    )
                } else {
                    s.to_owned()
                };
                (
                    if matches!(g.event, Some(4 | 7 | 9)) {
                        10
                    } else {
                        11
                    },
                    h,
                    description,
                    b,
                    format!("{a}    /    {}", money(g.event_cost())),
                    Resolve(false),
                    Resolve(true),
                )
            }
            Broke if g.debt == 0 => (
                5,
                "Out of cash",
                format!(
                    "Expenses exceeded your reserve. A bridge loan of {} will cost {} per day in interest until you repay it. Running out of money while in debt can end your game.",
                    money(g.credit_limit()),
                    money(g.bridge_interest())
                ),
                "Saved labs",
                "Take the loan".into(),
                Show(Saves),
                Loan,
            ),
            Broke => (
                5,
                "The lab has closed",
                format!(
                    "You ran out of cash with an unpaid loan. You shipped {} models. Try selling a license to cover hardware and hosting your next version for regular income.",
                    g.count()
                ),
                "Quit",
                "New game & saved labs".into(),
                Quit,
                Show(Saves),
            ),
            _ => return,
        };
        c.card(Rect(284, 198, 872, 414));
        icon(c, i, 309, 219, 94);
        c.text(
            427,
            236,
            0,
            &format!("DAY {}     /     {} AVAILABLE", g.day, money(g.cash)),
            GOLD,
        );
        c.fit(427, 265, 650, 6, head, NAVY);
        c.paragraph(Rect(331, 331, 786, 119), 4, &text, MUTED);
        let danger = matches!(
            ra,
            Restart | Remove(_) | Dismiss(_) | Drop(_) | RemoveCard(_, _)
        );
        let short = self.page == Incident && g.cash < g.event_cost();
        let bridge =
            self.page == Incident && g.debt == 0 && g.cash < g.event_cost() + 5 * g.expenses();
        if self.page == Incident {
            let line = if short {
                if bridge {
                    "Short of cash. Decline or borrow first."
                } else {
                    "Short of cash. Choose the free option to continue."
                }
                .into()
            } else {
                format!("Cash after funding    {}", money(g.cash - g.event_cost()))
            };
            c.fit(331, 461, 398, 2, &line, if short { RED } else { NAVY });
        }
        if sale_blocked {
            self.button(c, Rect(330, 510, 779, 56), "Back to workshop", la, SKY);
            return;
        }
        if bridge {
            let amount = g.credit_limit();
            self.button(
                c,
                Rect(746, 450, 361, 40),
                &format!(
                    "Borrow {}   /   {} daily interest",
                    money(amount),
                    money(amount / 100)
                ),
                Loan,
                GOLD,
            );
        }
        if self.page == self.forced() {
            self.menu_button(c, 1066, 219);
        }
        self.button(c, Rect(330, 510, 345, 56), left, la, BOX);
        self.button(
            c,
            Rect(695, 510, 414, 56),
            &right,
            ra,
            if danger {
                RED
            } else if short {
                BOX
            } else {
                MINT
            },
        );
    }
}
