//! A link marks a potential first-publication bonus. Only a project's
//! research requirements determine whether this specific method is needed.
use super::*;

fn required(kind: usize, id: usize) -> bool {
    BRIEFS[kind]
        .research
        .iter()
        .any(|&paper| std::iter::successors(Some(paper), |&n| TECH[n].parent).any(|n| n == id))
}

fn project_status(g: &Game, kind: usize, id: usize, uniform: bool) -> (String, Color) {
    if g.jobs().any(|r| r.plan.kind == kind) {
        return ("In progress".into(), LILAC);
    }
    if g.passed(kind) {
        return ("Passed".into(), MUTED);
    }
    if !g.tech[id] {
        return if uniform {
            (BRIEFS[kind].family.into(), MUTED)
        } else if required(kind, id) {
            ("Requires this method".into(), SKY)
        } else {
            ("Related project".into(), MUTED)
        };
    }
    if g.program_ready(kind) {
        return ("Ready for R&D".into(), MINT);
    }
    if let Some(lock) = g.lock(kind) {
        return (lock, MUTED);
    }
    ("Ready to plan".into(), MINT)
}

impl App {
    fn linked_projects(&mut self, c: &mut Canvas, id: usize) {
        c.text(700, 294, 4, "Linked projects", NAVY);
        let projects = TOPICS[id].projects;
        let needed = projects.iter().filter(|&&kind| required(kind, id)).count();
        let uniform = needed == 0 || needed == projects.len();
        let info = if self.g.tech[id] || !uniform {
            "Open a brief to check requirements"
        } else if needed == 0 {
            "Optional for these projects"
        } else if needed == 1 {
            "Requires this method"
        } else {
            "All require this method"
        };
        c.right(1266, 298, 1, info, MUTED);
        // One row per brief keeps all five Transformer links visible, with
        // the same status and hit target as a paper with only one link.
        for (j, &kind) in projects.iter().enumerate() {
            let y = 329 + j as i32 * 51;
            let r = Rect(700, y, 568, 46);
            let action = board::project_action(self, kind);
            let over = self.hit(r, action);
            let (status, ink) = project_status(&self.g, kind, id, uniform);
            c.round(r, 10, if over { PALE_BLUE } else { INSET });
            job(c, kind, 706, y + 2, 42);
            c.fit(760, y + 12, 220, 2, BRIEFS[kind].title, NAVY);
            c.fit(991, y + 13, 240, 1, &status, ink);
            chevron(c, 1249, y + 23, SKY);
        }
    }

    // A late paper can have five missing ancestors. Show the route in
    // order so players can see the total work without opening five pages.
    fn earlier_papers(&mut self, c: &mut Canvas, id: usize) -> Option<i32> {
        let path = std::iter::successors(prerequisite(&self.g, id), |&i| prerequisite(&self.g, i))
            .collect::<Vec<_>>();
        let top = 341 + 51 * TOPICS[id].projects.len() as i32;
        let end = top + 26 + 33 * path.len() as i32;
        if path.len() < 2 || end > 620 {
            return None;
        }
        c.text(700, top, 2, "Earlier papers in order", NAVY);
        c.right(1085, top, 1, "Your lab", MUTED);
        c.right(1227, top, 1, "Northline", MUTED);
        for (step, &i) in path.iter().rev().enumerate() {
            let y = top + 26 + step as i32 * 33;
            let r = Rect(700, y, 568, 31);
            let over = self.hit(r, Show(Paper(i)));
            let g = &self.g;
            let day = g.paper_rival_day(i);
            let status = if g.papers.ready[i] > 0 {
                "Publish".into()
            } else if let Some(study) = g.paper_study(i) {
                format!("{}d left", study.left)
            } else if g.day >= day {
                "Free copy".into()
            } else {
                format!("{} RP to write", TECH[i].price)
            };
            if over || step == 0 {
                c.round(r, 9, if over { PALE_BLUE } else { INSET });
            }
            c.text(711, y + 6, 1, &(step + 1).to_string(), MUTED);
            c.fit(
                740,
                y + 6,
                210,
                1,
                TECH[i].name,
                if step == 0 { SKY } else { NAVY },
            );
            c.right(1085, y + 6, 1, &status, NAVY);
            c.right(1227, y + 6, 1, &format!("Day {day}"), MUTED);
            chevron(c, 1249, y + 16, SKY);
        }
        Some(end)
    }

    pub(super) fn paper_outcome(&mut self, c: &mut Canvas, id: usize) {
        let g = &self.g;
        let known = g.tech[id];
        let ready = g.publish_lock(id).is_none();
        let parent = prerequisite(g, id);
        let (title, body) = if known {
            let origin = if g.papers.published[id] > 0 {
                "Published by your lab."
            } else if g.papers.read[id] > 0 {
                "Learned from Northline."
            } else {
                "Saved in your library."
            };
            (
                "Method available",
                format!("{origin} This method stays available on future projects."),
            )
        } else if ready {
            (
                "Ready to publish",
                format!(
                    "Draft finished on day {}. Your authors are free. Publish to unlock the method.",
                    g.papers.ready[id]
                ),
            )
        } else if let Some(p) = parent {
            (
                "Earlier paper needed",
                format!(
                    "Learn {} before you can write or read this paper.",
                    TECH[p].name
                ),
            )
        } else {
            (
                "Free paper available",
                format!(
                    "Northline published on day {}. Read it now without spending RP or assigning authors.",
                    g.paper_rival_day(id)
                ),
            )
        };
        c.round(
            Rect(700, 157, 568, 117),
            16,
            if parent.is_some() {
                PALE_BLUE
            } else {
                PALE_TEAL
            },
        );
        c.text(
            719,
            171,
            5,
            title,
            if parent.is_some() { SKY } else { MINT },
        );
        c.paragraph(Rect(719, 210, 528, 49), 3, &body, NAVY);
        self.linked_projects(c, id);
        let path_end = if !known && !ready && parent.is_some() {
            self.earlier_papers(c, id)
        } else {
            None
        };

        let g = &self.g;
        let goal = if self.draft { self.plan.kind } else { g.goal() };
        let mut secondary = if self.draft {
            (String::from("Back to project"), Show(Projects))
        } else {
            (String::from("Model map"), Show(Roadmap))
        };
        let (hint, label, action) = if let Some(p) = parent.filter(|_| !known && !ready) {
            let first = first_missing(g, p);
            let hint = if first != p {
                if path_end.is_none() {
                    secondary = (format!("View {}", TECH[p].name), Show(Paper(p)));
                }
                format!(
                    "Start with {} to reach {}.",
                    TECH[first].name, TECH[id].name
                )
            } else if g.read_lock(p).is_none() {
                format!("{} is available to read for free.", TECH[p].name)
            } else if g.paper_study(p).is_some() {
                "Your authors are already working on the earlier paper.".into()
            } else if g.papers.ready[p] > 0 {
                "The earlier draft is ready to publish.".into()
            } else {
                format!(
                    "Write {} for {} RP or read it free on day {}.",
                    TECH[p].name,
                    TECH[p].price,
                    g.paper_rival_day(p)
                )
            };
            (
                hint,
                format!("Open {}", TECH[first].name),
                Show(Paper(first)),
            )
        } else if known {
            if id >= LAB_COUNT || id == 6 {
                (
                    "Try the method on a live API and preview its effect before applying it."
                        .into(),
                    "Open Serving".into(),
                    Show(Serving),
                )
            } else if let Some(next) = g.requires(goal) {
                (
                    format!(
                        "{} needs another method. Check the next paper before committing staff.",
                        BRIEFS[goal].title
                    ),
                    format!("Open {}", TECH[next].name),
                    Show(Paper(next)),
                )
            } else {
                secondary = (String::from("Model map"), Show(Roadmap));
                (
                    format!("You have the required papers for {}.", BRIEFS[goal].title),
                    "View project".into(),
                    board::project_action(self, goal),
                )
            }
        } else {
            let hint = if self.draft {
                format!(
                    "After learning this method, return to your {} draft.",
                    BRIEFS[self.plan.kind].title
                )
            } else if id >= LAB_COUNT {
                "Use this method in Serving to tune an API.".into()
            } else {
                "Learning the method unlocks any papers that depend on it.".into()
            };
            if ready {
                (hint, "Publish paper".into(), PublishPaper(id))
            } else {
                (hint, "Read for free".into(), ReadPaper(id))
            }
        };
        if let Some(end) = path_end {
            c.fit(700, 594.max(end + 6), 564, 3, &hint, MUTED);
        } else {
            c.paragraph(Rect(700, 594, 564, 45), 3, &hint, MUTED);
        }
        self.button(c, Rect(700, 657, 278, 48), &secondary.0, secondary.1, BOX);
        self.button(c, Rect(990, 657, 278, 48), &label, action, MINT);
    }
}
