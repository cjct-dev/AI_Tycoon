//! The tour follows actual lab state. Spending points early, taking a detour,
//! closing a panel or saving during a decision never consumes a tutorial step.
use super::*;

pub(super) fn offset(t: f32) -> i32 {
    (t * 2.8).sin().mul_add(3., 0.) as i32
}

struct Lesson {
    step: i32,
    title: &'static str,
    body: &'static str,
    label: &'static str,
    action: Action,
}
impl App {
    fn tour_step(&self) -> Lesson {
        let g = &self.g;
        let (step, title, body, label, action) = if g.tutorial == 0 {
            (
                0,
                "Your first lab",
                "I'm Pip, your lab assistant. Let's turn one desk and a tiny computer into a business. Our first client needs a spam filter.",
                "Start beginner tour",
                Tutorial(1),
            )
        } else if !g.passed(0) && g.shipped[0] == 0 {
            (
                1,
                "Meet Postbird",
                "Open Projects and choose Inbox filter. You'll teach a computer to tell junk mail from genuine messages. Time waits while you plan.",
                "Open projects",
                Repeat(0),
            )
        } else if !g.passed(0) {
            (
                1,
                "Try a cleaner batch",
                "The first filter missed the target. Try again with curated data and retune the cutoff at review. A smaller payment still helps pay the bills.",
                "Retry inbox filter",
                Repeat(0),
            )
        } else if !g.passed(1) && g.shipped[1] > 0 {
            (
                4,
                "Try the forecast again",
                "The forecast missed its target. Choose curated data and buy the extra sales history at review. Check your score against the target.",
                "Retry demand forecast",
                Repeat(1),
            )
        } else if !g.passed(1) {
            (
                4,
                "Predict tomorrow",
                "Your first customer! Try Demand forecast with curated data. Fit the model on past sales. At review, check for seasonal changes.",
                "Plan the forecast",
                Repeat(1),
            )
        } else if !g.tech[9] && !g.tech[0] {
            if let Some(id) = g.papers.watching {
                (
                    5,
                    "Watch the calendar",
                    "Time passes while you wait for Northline. Keep an eye on your cash. You can work on a model in the meantime.",
                    if self.speed == 0 {
                        "Resume time"
                    } else {
                        "Review reminder"
                    },
                    if self.speed == 0 {
                        Speed(1)
                    } else {
                        Show(Paper(id))
                    },
                )
            } else if let Some(id) = [9, 0].into_iter().find(|&id| g.read_lock(id).is_none()) {
                (
                    5,
                    "A new paper",
                    "Northline has published a method. Read the paper for free to unlock a new line of projects. Writing first can earn a head start on sales.",
                    "Read paper",
                    Show(Paper(id)),
                )
            } else if g.science == 0 {
                (
                    5,
                    "Earn research points",
                    if g.published[1] {
                        "Repeat Demand forecast for another research point. You can use the money for a new computer."
                    } else {
                        "Repeat Demand forecast for another research point. Try publishing the study for two extra points."
                    },
                    "Repeat the forecast",
                    Repeat(1),
                )
            } else if g.science < TECH[0].price {
                (
                    5,
                    "Plan delivery routes",
                    "Use 1 research point (RP) to write about Decision policies. Select the author, start writing, then publish the draft.",
                    "Choose research",
                    Show(Research),
                )
            } else {
                (
                    5,
                    "Pick a specialty",
                    "Open Transfer learning or Decision policies. Assign your founder to write a paper, then publish to open new projects.",
                    "Choose research",
                    Show(Research),
                )
            }
        } else if g.completed() >= 3 {
            (
                8,
                "You're in charge",
                "Three briefs passed! In Projects, use Assign team to free someone for a paper or a second run. Pin a goal on the model map.",
                "Finish tour",
                Tutorial(3),
            )
        } else if g.team.len() < 2 {
            (
                6,
                "Find a teammate",
                "Hire a data scientist to prepare examples faster. Salaries come out every day. Send people on courses later to improve their skills.",
                "Meet the team",
                Show(Team),
            )
        } else if g.raw() < 3 && g.rigs.len() == SLOTS[g.office] {
            (
                7,
                "Upgrade a computer",
                "A card fits inside a PC. Pick one of your computers and fit another GPU to reach 3 owned compute units (CU).",
                "Upgrade a desktop",
                Show(Compute),
            )
        } else if g.raw() < 3 {
            (
                7,
                "Add a graphics card",
                "You need 3 owned compute units (CU). Open Fit GPUs and add a Studio 12 to your desktop. You can also buy a tower.",
                "Browse computers",
                Show(Compute),
            )
        } else {
            (
                8,
                "A new kind of job",
                "Compare designs and check the target. Try hosting your new model if you have spare compute. Customers then pay for daily requests.",
                "Choose your design",
                Repeat(g.goal()),
            )
        };
        Lesson {
            step,
            title,
            body,
            label,
            action,
        }
    }
    /// A costly hire or an extended run can leave the player able to pay
    /// setup but unable to reach the first payment. Offer a draft only.
    fn tour_budget(&self, lesson: &mut Lesson) -> Option<String> {
        let Repeat(kind) = lesson.action else {
            return None;
        };
        if !self.g.passed(0) || self.g.passed(kind) {
            return None;
        }
        let lab = self.planning_copy();
        if lab.lock(kind).is_some() {
            return None;
        }
        let current = Plan {
            kind,
            curated: self.plan.curated,
            deep: self.plan.deep,
            ..Default::default()
        };
        if let Some((p, q)) = lab.budget_alternative(current) {
            lesson.action = PreviewPlan(p);
            let buffer = money(lab.cash_buffer());
            if p.kind == kind {
                if p.curated && !current.curated {
                    lesson.title = "Protect the score";
                    lesson.label = "Preview curated data";
                    return Some(format!(
                        "A label error could cost this job. Curated data leaves room for a mistake. Budget {} and keep {buffer} for setbacks.",
                        money(q.reserve as i32)
                    ));
                }
                lesson.title = "A cheaper run";
                lesson.label = "Preview cheaper plan";
                return Some(format!(
                    "Try {} data and standard training. Budget {} for the run and keep {buffer} for a setback and two days of bills.",
                    if p.curated { "curated" } else { "basic" },
                    money(q.reserve as i32)
                ));
            }
            lesson.title = "Cover the bills";
            lesson.label = "Preview repeat job";
            return Some(format!(
                "Keep {buffer} for a setback and two days of bills. Another {} license could net {} in {} days.",
                BRIEFS[p.kind].title,
                money(q.net()),
                q.days
            ));
        }
        let gap = lab.forecast(current).reserve - i64::from(lab.cash);
        if gap <= 0 {
            return None;
        }
        let short = money(gap.min(i64::from(i32::MAX)) as i32);
        lesson.title = "Short on cash";
        lesson.label = "Check finances";
        lesson.action = Show(Ledger);
        let advice = if lab.net() > 0 {
            "Your services earn more than you spend. Wait for cash to build up, then check the plan again."
        } else if lab.debt == 0 {
            "A loan can help, but interest is due every day. Check the daily cost before borrowing."
        } else {
            "You already owe a loan. Look for savings or trade in spare hardware before time runs out."
        };
        Some(format!(
            "About {short} short including bills and review. {advice}"
        ))
    }

    pub(super) fn tour(&mut self, c: &mut Canvas, t: f32) {
        let mut lesson = self.tour_step();
        let budget = self.tour_budget(&mut lesson);
        let (x, y, w) = (1030, 99, 389);
        c.card(Rect(x, y, w, 324));
        let l = x + 25;
        let welcome = lesson.step == 0;
        icon(c, 12, x + w - 116, y - 3 + offset(t), 108);
        c.round(
            Rect(l, y + 22, if welcome { 140 } else { 143 }, 27),
            13,
            0xd9f3ed,
        );
        c.text(
            l + 13,
            y + 27,
            0,
            &if welcome {
                "WELCOME, CEO".into()
            } else {
                format!("TOUR    {}  /  8", lesson.step)
            },
            MINT,
        );
        c.fit(l, y + 60, 248, 6, lesson.title, NAVY);
        c.paragraph(
            Rect(l, y + 113, w - 50, 96),
            3,
            budget.as_deref().unwrap_or(lesson.body),
            MUTED,
        );
        self.button(
            c,
            Rect(l, y + 221, w - 50, 49),
            lesson.label,
            lesson.action,
            MINT,
        );
        let hide = if welcome { "Skip tour" } else { "End tour" };
        let center = if welcome { x + 284 } else { x + w / 2 };
        let over = self.hit(Rect(center - 79, y + 280, 158, 35), Tutorial(2));
        c.center(center, y + 285, 2, hide, if over { SKY } else { MUTED });
        if welcome {
            let over = self.hit(Rect(l, y + 280, 175, 35), Show(Profile));
            c.center(
                l + 84,
                y + 285,
                2,
                "Name your lab",
                if over { MINT } else { SKY },
            );
            c.rect(x + 198, y + 286, 1, 20, BORDER);
        }
    }

    /// Advice stays outside the transaction panel, with ample room for the
    /// actual choices at every step. Hiding the tour never changes the economy.
    pub(super) fn tour_hint(&mut self, c: &mut Canvas) {
        if self.g.tutorial >= 2 {
            return;
        }
        let g = &self.g;
        let (n, hint) = match self.page {
            Projects if g.lock(self.plan.kind).is_some() => (
                self.tour_step().step.max(1),
                "This is a preview. Follow the unlock tip above the button, or return to a project marked Available.",
            ),
            Projects if g.cash < g.setup(self.plan) => (
                self.tour_step().step.max(1),
                "Setup costs more than you have. Try a cheaper plan or check Finances for a loan and its daily cost.",
            ),
            Projects if g.runway_warning(self.plan).is_some() => (
                self.tour_step().step.max(1),
                "You can pay setup but may run short before release. Compare runs or check Finances before starting.",
            ),
            Projects if g.passed(self.plan.kind) && g.science > 0 => (
                self.tour_step().step,
                "Repeat fees fall each time. Check Net from start and choose a license at release if you need cash now.",
            ),
            Projects if self.plan.kind == 0 && !self.plan.curated => (
                1,
                "Choose Curated to remove bad examples. Watch your starting score rise, then start the run.",
            ),
            Projects if self.plan.kind == 0 && self.plan.deep => (
                1,
                "Extended training costs extra days of bills. Standard is enough for the filter. Compare Net from start.",
            ),
            Projects if self.plan.kind == 0 => (
                1,
                "Keep Curated and Standard. Start the run to let time pass. The game pauses at your first decision.",
            ),
            Projects if self.plan.kind == 1 && g.science == 0 && g.passed(1) => (
                5,
                "Repeat a job to get more research points. Your license fee falls as more clients have the model.",
            ),
            Projects if self.plan.kind == 1 => (
                4,
                "Check the target and setup cost. Curated data helps the forecast. Press Start run when ready.",
            ),
            Projects => (
                8,
                "Longer runs mean more days of bills. Compare net earnings and leave cash for the review.",
            ),
            Report => {
                let Some(r) = g.run.as_ref() else { return };
                if r.plan.kind == 0 {
                    if r.decision {
                        (
                            2,
                            "Retune the cutoff to save genuine emails. Funding this change adds 6 points to your score.",
                        )
                    } else if r.phase() == 6 {
                        (
                            3,
                            "Take the license for cash up front. Hosting earns daily income but needs computer time.",
                        )
                    } else {
                        (
                            2,
                            "Loss measures average error. A low average can hide a costly mistake. Close this panel to continue.",
                        )
                    }
                } else if r.phase() == 6 {
                    (
                        if r.plan.kind == 1 { 4 } else { 8 },
                        "A license pays once. An API uses compute every day. Publishing buys extra research with a smaller payout.",
                    )
                } else if r.decision {
                    (
                        if r.plan.kind == 1 { 4 } else { 8 },
                        "Choose whether to fund improvements. Compare the score with the target before deciding.",
                    )
                } else {
                    (
                        self.tour_step().step,
                        "Close this panel to advance the run. The lab pauses for reviews and incidents.",
                    )
                }
            }
            Research if !g.tech[9] && !g.tech[0] && g.science == 0 => (
                5,
                "Earn RP from projects to study a method early, or wait for a free copy.",
            ),
            Research if !g.tech[9] && !g.tech[0] && g.science < TECH[0].price => (
                5,
                "Open Decision policies and select your founder. Or read the rival paper for free when it arrives.",
            ),
            Research if !g.tech[9] && !g.tech[0] => (
                5,
                "Pick Transfer learning or Decision policies. Assign an author, start writing and publish the finished draft.",
            ),
            Paper(id) if g.papers.ready[id] > 0 => (
                5,
                "Publish this draft to unlock the method. Return to the lab to see your next step.",
            ),
            Paper(id) if !g.tech[id] => (
                5,
                "Select up to three writers or learn from a rival. You keep the method for every future project.",
            ),
            Research => (
                5,
                "Research lasts the whole game. Close with X or Esc to see the next step.",
            ),
            Team if g.team.len() < 2 => (
                6,
                "Find Data scientist and open Applicants. Compare the hiring fee and salary before choosing your first teammate.",
            ),
            Applicants(1) => (
                6,
                "Compare fees and salaries. A Data specialist can prepare examples faster and learn by working on projects.",
            ),
            Applicants(_) => (
                6,
                "Switch to Data scientist to follow the tour. Other paths are possible if you want to experiment.",
            ),
            Team => (
                6,
                "A teammate has joined! Close with X or Esc. Courses improve skills, but trainees are temporarily off duty.",
            ),
            Compute if g.raw() < 3 && g.rigs.len() == SLOTS[g.office] => (
                7,
                "Both PCs are in use. Click Fit GPUs to add a card to an existing PC.",
            ),
            Compute if g.raw() == 1 => (
                7,
                "Click Fit GPUs. Keep the Pico 6 and add a Studio 12 in the empty socket to reach 3 owned CU.",
            ),
            Compute if g.raw() < 3 => (
                7,
                "Click Fit GPUs to add 1 more CU. Replace a Pico 6 with a Studio 12 if both sockets are full.",
            ),
            Cards(i)
                if g.raw() < 3
                    && g.device_count(i) == frontier_lab::infrastructure::SOCKETS[g.rigs[i]] =>
            {
                (
                    7,
                    "Both sockets are full. Select a Pico 6 and replace it with a Studio 12 to reach 3 CU.",
                )
            }
            Cards(_) if g.raw() == 2 => (
                7,
                "Choose a free socket. A Pico 6 adds the 1 CU you need. A Studio 12 has more memory.",
            ),
            Cards(_) if g.raw() < 3 => (
                7,
                "Select the free socket, then fit a Studio 12. Its 2 CU bring your total to 3.",
            ),
            Cards(_) | Compute => (
                7,
                "Your lab has enough compute. Close with X or Esc and pick a new project.",
            ),
            Serving => (
                8,
                "You earn money when you serve requests. Keep enough capacity to meet demand while training.",
            ),
            Incident => (
                self.tour_step().step,
                "Read both outcomes. A free choice may carry a penalty. Save cash for your next project.",
            ),
            _ => return,
        };
        let r = Rect(171, 751, 1098, 48);
        c.round(r, 18, NAVY);
        icon(c, 12, 178, 746, 55);
        let step = self.tour_step().step;
        let label = if matches!(self.page, Projects | Report) || step.abs_diff(n) <= 1 {
            format!("PIP   {n}/8")
        } else {
            "PIP TIP".into()
        };
        c.text(243, 765, 2, &label, 0x78ead3);
        c.fit(334, 765, 803, 2, hint, PAPER);
        let over = self.hit(Rect(1150, 754, 112, 41), Tutorial(2));
        c.center(
            1204,
            765,
            2,
            "End tour",
            if over { 0xffc365 } else { 0xcbdcf2 },
        );
    }
}
