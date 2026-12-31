//! Teams, model queues and staff commitments. The suggested roster uses
//! all unassigned people so a single-project lab never has to open this.
use super::*;
use frontier_lab::work::MAX_RUNS;

/// Suggest a specific change only when the resulting team still qualifies.
fn staffing_hint(g: &Game) -> String {
    for run in g.jobs().filter(|r| !r.awaiting_input()) {
        if run.staff.count_ones() as usize <= run.brief().people {
            continue;
        }
        for person in g.team.iter().rev() {
            let bit = 1 << person.name;
            if run.staff & bit != 0 && g.team_lock(run.plan.kind, run.staff & !bit).is_none() {
                return format!(
                    "Open Team on {}. You can free {} and still meet the staffing requirements.",
                    run.brief().title,
                    NAMES[person.name]
                );
            }
        }
    }
    let next = g
        .team
        .iter()
        .enumerate()
        .filter_map(|(i, person)| {
            let paper = g
                .paper_assignment(person.name)
                .and_then(|id| g.paper_study(id));
            let pilot = g
                .development
                .active
                .filter(|a| a.staff & (1 << person.name) != 0);
            let days = pilot.map_or_else(
                || paper.map_or_else(|| person.course.max(g.assignment_days(i)), |s| s.left),
                |a| a.left,
            );
            (days > 0).then_some((days, person.name, paper.is_some()))
        })
        .min();
    if let Some((days, id, writing)) = next {
        let task = if writing {
            "finishes writing"
        } else {
            "returns"
        };
        return format!(
            "{} {task} on day {}. Resume time in the lab.",
            NAMES[id],
            g.day + days
        );
    }
    "Every active model needs its current team. Finish a project to free up staff.".into()
}

impl App {
    pub(super) fn work(&mut self, c: &mut Canvas) {
        self.button(
            c,
            Rect(593, 79, 277, 39),
            "Model map   >",
            Show(Roadmap),
            BOX,
        );
        let n = self.g.jobs().count();
        let idle = self.g.idle_staff().count_ones();
        c.text(172, 161, 5, &format!("Model runs     {n}/{MAX_RUNS}"), NAVY);
        c.right(
            830,
            165,
            2,
            &format!("{idle} of {} free", self.g.team.len()),
            SKY,
        );
        let fitting = self.g.jobs().filter(|r| r.fitting()).count();
        let pressure = self.g.gpu_pool().fitting_percent();
        let label = if pressure < 100 {
            format!("GPU memory full. Swapping training state cuts fitting speed to {pressure}%.")
        } else if fitting > 1 {
            format!(
                "{fitting} runs share {} CU in proportion to their model sizes.",
                self.g.training()
            )
        } else {
            "Only fitting uses training compute. Data and reviews need people.".into()
        };
        c.fit(
            173,
            196,
            662,
            2,
            &label,
            if pressure < 100 { GOLD } else { MUTED },
        );
        for i in 0..n {
            let r = self.g.jobs().nth(i).unwrap();
            let id = r.plan.kind;
            let y = 237 + i as i32 * 111;
            let locked = r.awaiting_input();
            c.panel(
                Rect(169, y, 667, 101),
                INSET,
                if i == 0 { 0xa7c8eb } else { BOX },
            );
            job(c, id, 175, y + 12, 68);
            c.fit(252, y + 9, 284, 4, r.brief().title, NAVY);
            c.fit(252, y + 40, 305, 1, &self.g.roster(r.staff), MUTED);
            let rate = if r.fitting() {
                format!("   /   {:.1} CU", self.g.fit_share(r))
            } else {
                String::new()
            };
            let finish = self.g.timing(r).finish;
            c.fit(
                252,
                y + 66,
                323,
                1,
                &format!(
                    "{}{}   /   ~day {finish}   /   Due {}",
                    r.phase_name(),
                    rate,
                    r.due
                ),
                if finish > r.due { RED } else { SKY },
            );
            c.progress(Rect(587, y + 19, 224, 9), r.done / r.work(), SKY);
            self.button(
                c,
                Rect(584, y + 44, 106, 37),
                "Team",
                Show(Crew(Some(id))),
                BOX,
            );
            self.button(
                c,
                Rect(700, y + 44, 116, 37),
                if locked { "Review" } else { "Inspect" },
                Inspect(id),
                SKY,
            );
        }
        if n < MAX_RUNS {
            let y = 237 + n as i32 * 111;
            if idle == 0 {
                self.button(
                    c,
                    Rect(170, y + 4, 325, 50),
                    "Browse models",
                    Show(Projects),
                    BOX,
                );
                let vacancy = self.g.team.len() < DESKS[self.g.office];
                self.button(
                    c,
                    Rect(510, y + 4, 325, 50),
                    if vacancy {
                        "View vacancies"
                    } else {
                        "Manage staff"
                    },
                    Show(Team),
                    SKY,
                );
                c.paragraph(
                    Rect(182, y + 68, 632, 64),
                    2,
                    &staffing_hint(&self.g),
                    MUTED,
                );
            } else {
                self.button(
                    c,
                    Rect(170, y + 4, 665, 50),
                    if n == 0 {
                        "+     Plan a model"
                    } else {
                        "+     Plan another model"
                    },
                    Show(Projects),
                    MINT,
                );
            }
        }
        c.rect(854, 158, 1, 548, BORDER);
        c.text(878, 161, 5, "Staff schedule", NAVY);
        c.right(1267, 166, 1, &format!("Day {}", self.g.day), MUTED);
        for i in 0..self.g.team.len() {
            let id = self.g.team[i].name;
            let y = 204 + i as i32 * 49;
            let paper = self.g.paper_assignment(id);
            let (label, color) = if let Some(study) = paper.and_then(|k| self.g.paper_study(k)) {
                (
                    format!("{}   /   {}d", TECH[study.tech].name, study.left),
                    LILAC,
                )
            } else if let Some(job) = self.g.busy_label(id) {
                (job, SKY)
            } else {
                ("Available".to_owned(), MINT)
            };
            let act = self.g.pilot_assignment(id).map_or_else(
                || paper.map_or(Show(Member(i)), |k| Show(Paper(k))),
                |k| Pilot(development::Command::Open(k)),
            );
            let over = self.hit(
                Rect(872, y, 397, 47),
                self.g.model_job(id).map_or(act, |k| Show(Crew(Some(k)))),
            );
            c.round(Rect(872, y, 397, 46), 12, if over { BOX } else { INSET });
            art::paint(c, &format!("portrait{id}"), 884, y + 1, 43);
            c.text(934, y + 10, 3, NAMES[id], NAVY);
            c.fit(1008, y + 12, 249, 2, &label, color)
        }
        let ready = self.g.next_draft();
        let count = self.g.papers.active.len();
        let text = if let Some(k) = ready {
            format!("Publish   /   {}", TECH[k].name)
        } else if count > 0 {
            format!("Writing {count}   /   Research")
        } else {
            "Research papers".into()
        };
        self.button(
            c,
            Rect(875, 601, 394, 42),
            &text,
            Show(ready.map_or(Research, Paper)),
            LILAC,
        );
        self.button(
            c,
            Rect(875, 657, 394, 46),
            "Back to the lab",
            Show(Home),
            SKY,
        );
    }
    pub(super) fn crew(&mut self, c: &mut Canvas, edit: Option<usize>) {
        let kind = edit.unwrap_or(self.plan.kind);
        let b = &BRIEFS[kind];
        let current = edit
            .and_then(|id| self.g.jobs().find(|r| r.plan.kind == id).map(|r| r.staff))
            .unwrap_or(0);
        let available = self.g.idle_staff() | current;
        let mask = self.squad & available;
        let required = b.people;
        let plan = edit
            .and_then(|id| self.g.jobs().find(|j| j.plan.kind == id).map(|j| j.plan))
            .unwrap_or(self.plan);
        let suggested = self.g.smallest_team(plan, available);
        c.text(175, 161, 5, b.title, NAVY);
        let field = frontier_lab::careers::practice_field(kind);
        c.fit(
            175,
            196,
            417,
            2,
            &format!(
                "Practice in {} and each person's specialty",
                frontier_lab::careers::SKILLS[field]
            ),
            MUTED,
        );
        self.button(
            c,
            Rect(603, 163, 208, 41),
            "All available",
            ChooseTeam(available),
            BOX,
        );
        if let Some(small) = suggested {
            self.button(
                c,
                Rect(822, 163, 207, 41),
                "Smallest team",
                ChooseTeam(small),
                BOX,
            );
        } else {
            self.button(c, Rect(822, 163, 207, 41), "Manage skills", Show(Team), BOX);
        }
        self.button(
            c,
            Rect(1040, 163, 226, 41),
            "Staff schedule",
            Show(Work),
            BOX,
        );
        for i in 0..self.g.team.len() {
            let p = self.g.team[i].clone();
            let bit = 1u32 << p.name;
            let on = mask & bit != 0;
            let busy = available & bit == 0;
            let x = 172 + (i as i32 % 2) * 556;
            let y = 241 + (i as i32 / 2) * 82;
            let r = Rect(x, y, 538, 72);
            let over = !busy && self.hit(r, TogglePerson(p.name));
            c.panel(
                r,
                if on { 0xe1f6ee } else { INSET },
                if on {
                    MINT
                } else if over {
                    SKY
                } else {
                    BOX
                },
            );
            art::paint(c, &format!("portrait{}", p.name), x + 9, y + 2, 68);
            c.fit(
                x + 88,
                y + 10,
                340,
                4,
                &format!(
                    "{}     /     {}   {}",
                    NAMES[p.name], ROLES[p.role], p.level
                ),
                NAVY,
            );
            let line = if busy {
                self.g.busy_label(p.name).unwrap_or_default()
            } else {
                format!(
                    "{}Data {}    ML {}    Safety {}    Systems {}",
                    if p.role == 0 {
                        format!("Leadership {}    ", p.rank(0))
                    } else {
                        String::new()
                    },
                    p.rank(1),
                    p.rank(2),
                    p.rank(3),
                    p.rank(4)
                )
            };
            c.fit(
                x + 88,
                y + 41,
                410,
                1,
                &line,
                if busy { GOLD } else { MUTED },
            );
            if !busy {
                c.oval(x + 506, y + 27, 14, 14, if on { MINT } else { BORDER });
                if on {
                    c.stroke(x + 499, y + 27, x + 505, y + 32, 3, PAPER);
                    c.stroke(x + 505, y + 32, x + 513, y + 21, 3, PAPER);
                }
            }
        }
        c.panel(Rect(171, 577, 1096, 130), INSET, BOX);
        let lock = self.g.team_lock(kind, mask);
        c.text(
            192,
            593,
            4,
            &format!("{} selected    /    {required} required", mask.count_ones()),
            NAVY,
        );
        let needs = frontier_lab::careers::requirements(kind)
            .into_iter()
            .enumerate()
            .filter(|(_, n)| *n > 0)
            .map(|(j, n)| {
                format!(
                    "{} {}/{}",
                    frontier_lab::careers::SKILLS[j + 1],
                    self.g.team_skill(mask, j + 1),
                    n
                )
            })
            .collect::<Vec<_>>()
            .join("    ");
        c.fit(540, 596, 370, 2, &needs, SKY);
        let message = if (mask.count_ones() as usize) < required {
            if available.count_ones() as usize >= required {
                format!(
                    "Select at least {required} {} for this project.",
                    if required == 1 { "person" } else { "people" }
                )
            } else {
                format!(
                    "This project needs {required} staff. Wait for someone to finish a task or hire a teammate."
                )
            }
        } else if let Some(e) = &lock {
            format!("{e}. Train an available teammate or free someone from another task.")
        } else if let Some(id) = edit {
            let r = self.g.jobs().find(|job| job.plan.kind == id).unwrap();
            let (q, a) = self.g.reassigned_scores(r, mask);
            let safety = if b.safety > 0 {
                format!("   /   Assurance {a} of {}", b.safety)
            } else {
                String::new()
            };
            let mut revised = r.clone();
            revised.staff = mask;
            let time = self.g.timing(&revised);
            format!(
                "Score {q} of {}{safety}   /   ~{}d left in this phase. Finish ~day {} (due {}). Staff keep their experience.",
                b.target, time.phase_days, time.finish, r.due
            )
        } else {
            let mut preview = self.g.clone();
            preview.selection = Some(mask);
            let safety = if b.safety > 0 {
                format!(
                    "   /   Assurance {} of {}",
                    preview.assurance(self.plan),
                    b.safety
                )
            } else {
                String::new()
            };
            format!(
                "Start {} of {}{safety}   /   ~{} days   /   {} still free",
                preview.quality(self.plan),
                b.target,
                preview.estimate(self.plan),
                (available & !mask).count_ones()
            )
        };
        c.paragraph(
            Rect(192, 630, 726, 56),
            3,
            &message,
            if lock.is_some() { GOLD } else { MUTED },
        );
        if lock.is_none() {
            self.button(
                c,
                Rect(941, 612, 301, 49),
                if edit.is_some() {
                    "Update team"
                } else {
                    "Use this team"
                },
                UseTeam,
                MINT,
            );
        } else {
            self.button(c, Rect(941, 612, 301, 49), "Manage staff", Show(Team), SKY);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unavailable_staff_get_relevant_schedule_advice() {
        let mut lab = Game::default();
        lab.teach(0).unwrap();
        assert!(staffing_hint(&lab).contains("returns on day 6"));

        let mut lab = Game {
            science: 2,
            ..Game::default()
        };
        lab.begin_paper(0, 1).unwrap();
        let day = lab.day + lab.paper_study(0).unwrap().left;
        assert!(staffing_hint(&lab).contains(&format!("finishes writing on day {day}")));

        let mut lab = Game::default();
        lab.start(Plan::default()).unwrap();
        assert!(staffing_hint(&lab).contains("needs its current team"));
        let mut lab = Game::default();
        lab.hire(1).unwrap();
        lab.start(Plan::default()).unwrap();
        assert!(staffing_hint(&lab).contains("free Mei"));
    }
}
