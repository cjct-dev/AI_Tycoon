//! Every paper stays one click away. Only the recommended action and the
//! paper under the pointer need project details and publication dates.
use super::*;

struct Next {
    caption: String,
    title: String,
    summary: String,
    label: String,
    action: Action,
    paper: Option<usize>,
    project: Option<usize>,
}

pub(super) fn project_action(a: &App, kind: usize) -> Action {
    if a.draft && a.plan.kind == kind {
        Show(Projects)
    } else {
        Repeat(kind)
    }
}

fn paper_step(g: &Game, id: usize, kind: Option<usize>) -> Next {
    let method = TECH[id].name;
    let day = g.paper_rival_day(id);
    let related = kind.map_or_else(
        || "LAB RESEARCH".into(),
        |i| format!("FOR {}", BRIEFS[i].title.to_uppercase()),
    );
    let (caption, summary, label) = if g.papers.ready[id] > 0 {
        let note = if g.day < day && TOPICS[id].projects.iter().any(|&kind| !g.passed(kind)) {
            format!(
                "Publish before day {day} for a {FIRST_BONUS}% bonus on eligible first deliveries."
            )
        } else {
            "Your authors are free. Publish the finished draft to unlock this method.".into()
        };
        ("DRAFT READY".into(), note, "Publish draft")
    } else if let Some(study) = g.paper_study(id) {
        (
            "WRITING IN PROGRESS".into(),
            format!(
                "Draft due on day {}. Publish it to unlock the method.",
                g.day + study.left
            ),
            "View progress",
        )
    } else if g.read_lock(id).is_none() {
        (
            related,
            "Northline has published this paper. Learn it without spending RP or assigning anyone."
                .into(),
            "Read for free",
        )
    } else if g.papers.watching == Some(id) {
        (
            "REMINDER SET".into(),
            format!(
                "The clock will pause on day {day} for a free copy. You can work on other projects meanwhile."
            ),
            "View reminder",
        )
    } else {
        let price = TECH[id].price;
        let note = if g.science < price {
            format!(
                "Earn {} more RP by delivering models, or set a reminder for the free paper on day {day}.",
                price - g.science
            )
        } else {
            format!("Write for {price} RP, or read Northline's free copy on day {day}.")
        };
        (related, note, "Open paper")
    };
    Next {
        caption,
        title: method.into(),
        summary,
        label: label.into(),
        action: if g.publish_lock(id).is_none() {
            PublishPaper(id)
        } else if g.read_lock(id).is_none() {
            ReadPaper(id)
        } else {
            Show(Paper(id))
        },
        paper: Some(id),
        project: kind,
    }
}

fn project_step(a: &App, kind: usize, recent: Option<usize>) -> Next {
    let g = &a.g;
    let title = BRIEFS[kind].title;
    let underway = g.jobs().any(|r| r.plan.kind == kind);
    let caption = if let Some(id) = recent {
        let verb = if g.papers.published[id] > 0 {
            "PUBLISHED"
        } else {
            "ADOPTED"
        };
        format!("{verb}    {}", TECH[id].name.to_uppercase())
    } else if underway {
        "IN PROGRESS".into()
    } else if g.science == 0 {
        "EARN RESEARCH POINTS".into()
    } else {
        "NEXT PROJECT".into()
    };
    let summary = if underway {
        "Training is underway. Any free teammates can write papers at the same time.".into()
    } else if let Some(id) = recent.filter(|&id| {
        g.paper_first(id)
            && g.day <= g.paper_end(id)
            && TOPICS[id].projects.contains(&kind)
            && !g.passed(kind)
    }) {
        format!(
            "Pass this project by day {} for a {FIRST_BONUS}% first-publication bonus.",
            g.paper_end(id)
        )
    } else if g.requires(kind).is_none() && BRIEFS[kind].research.is_empty() {
        format!(
            "No paper needed. Deliver a passing model to earn {} RP toward research.",
            g.reward(kind)
        )
    } else {
        "You have the required papers. Check the project board for the remaining steps.".into()
    };
    let (label, action) = if underway {
        ("View active run", Inspect(kind))
    } else {
        ("View project", project_action(a, kind))
    };
    Next {
        caption,
        title: title.into(),
        summary,
        label: label.into(),
        action,
        paper: recent.or_else(|| BRIEFS[kind].research.last().copied()),
        project: Some(kind),
    }
}

fn recommendation(a: &App) -> Next {
    let g = &a.g;
    let serving = a.page == InferenceTech;
    let goal = if a.draft { a.plan.kind } else { g.goal() };
    let needed = g.requires(goal);
    if let Some(id) = g.next_draft() {
        let mut step = paper_step(g, id, (needed == Some(id)).then_some(goal));
        // A draft from the other folder has no catalogue entry here.
        // Open its record instead of publishing out of context.
        if folder(id) != a.page {
            step.label = "Review draft".into();
            step.action = Show(Paper(id));
        }
        return step;
    }
    // A selected draft is more specific than a pinned route. A player with
    // neither should still be led back to the next playable campaign brief.
    if !serving && let Some(id) = needed {
        return paper_step(g, id, Some(goal));
    }
    let recent = (0..TECH.len()).find(|&i| {
        folder(i) == a.page && (g.papers.published[i] == g.day || g.papers.read[i] == g.day)
    });
    if let Some(s) = g.papers.active.iter().find(|s| folder(s.tech) == a.page) {
        return paper_step(g, s.tech, None);
    }
    if let Some(id) = g.papers.watching.filter(|&id| folder(id) == a.page) {
        return paper_step(g, id, None);
    }
    if serving {
        let live = !g.apis.is_empty();
        let (title, summary, label, action) = if live {
            (
                "Tune a live API",
                "Compare response time, compute use and income before changing a service.",
                "Open Serving",
                Show(Serving),
            )
        } else {
            (
                "Host a model to use these methods",
                "You can learn these papers now. Choose Host API when you release your first service.",
                "View projects",
                Show(Projects),
            )
        };
        return Next {
            caption: "SERVING".into(),
            title: title.into(),
            summary: summary.into(),
            label: label.into(),
            action,
            paper: recent,
            project: None,
        };
    }
    if !a.draft
        && !g.won
        && g.pinned().is_none()
        && let Some(id) = recent
        && let Some(&kind) = TOPICS[id]
            .projects
            .iter()
            .filter(|&&kind| {
                !g.passed(kind) && g.prerequisite(kind).is_none() && g.requires(kind).is_none()
            })
            .min_by_key(|&&kind| (kind != goal, g.lock(kind).is_some(), BRIEFS[kind].budget))
    {
        return project_step(a, kind, Some(id));
    }
    let mut step = project_step(a, goal, recent);
    if !a.draft
        && !g.won
        && let Some(target) = g.pinned()
        && let Some(id) = g
            .path_to(target)
            .into_iter()
            .find_map(|kind| g.requires(kind))
    {
        step.paper = Some(id);
        step.caption = format!("TOWARD {}", BRIEFS[target].title.to_uppercase());
    }
    step
}

fn lock(c: &mut Canvas, x: i32, y: i32) {
    c.oval(x, y - 3, 5, 6, MUTED);
    c.oval(x, y - 3, 3, 4, PANEL);
    c.round(Rect(x - 7, y - 2, 14, 11), 3, MUTED);
    c.rect(x - 1, y + 2, 2, 4, PANEL);
}

fn checked(c: &mut Canvas, x: i32, y: i32) {
    c.oval(x, y, 9, 9, MINT);
    c.stroke(x - 4, y, x - 1, y + 3, 2, PAPER);
    c.stroke(x - 1, y + 3, x + 5, y - 4, 2, PAPER);
}

fn paper_preview(c: &mut Canvas, g: &Game, id: usize, hover: bool) {
    let tech = &TECH[id];
    let topic = TOPICS[id];
    let parent = prerequisite(g, id);
    let known = g.tech[id];
    c.round(Rect(915, 330, 353, 378), 16, INSET);
    c.text(
        935,
        347,
        0,
        if hover {
            "PAPER PREVIEW"
        } else {
            "PAPER DETAILS"
        },
        SKY,
    );
    paper_icon(c, 1225, 346, if known { MINT } else { SKY }, known);
    c.fit(935, 379, 311, 5, tech.name, NAVY);
    c.paragraph(Rect(935, 421, 311, 66), 3, tech.desc, MUTED);
    c.rect(935, 500, 311, 1, BORDER);
    let line = |c: &mut Canvas, y: i32, title: &str, value: String, ink: Color| {
        c.fit(935, y, 303 - width(2, &value), 2, title, MUTED);
        c.right(1246, y, 2, &value, ink);
    };
    if known {
        let published = g.papers.published[id];
        let read = g.papers.read[id];
        let method = if published > 0 {
            format!("Published day {published}")
        } else if read > 0 {
            format!("Read day {read}")
        } else {
            "Learned".into()
        };
        line(c, 517, "Library", method, MINT);
        if g.paper_first(id)
            && g.paper_end(id) >= g.day
            && topic.projects.iter().any(|&kind| !g.passed(kind))
        {
            line(
                c,
                553,
                "First delivery",
                format!("+{FIRST_BONUS}% to day {}", g.paper_end(id)),
                MINT,
            )
        } else {
            line(c, 553, "Delivery fees", "Standard".into(), NAVY)
        }
    } else if let Some(study) = g.paper_study(id) {
        line(
            c,
            517,
            "Draft ready",
            format!("Day {}", g.day + study.left),
            LILAC,
        );
        line(c, 553, "Authors", g.roster(study.staff), NAVY);
    } else if g.papers.ready[id] > 0 {
        line(
            c,
            517,
            "Draft ready",
            format!("Day {}", g.papers.ready[id]),
            MINT,
        );
        line(
            c,
            553,
            "Northline",
            format!("Day {}", g.paper_rival_day(id)),
            NAVY,
        );
    } else if let Some(p) = parent {
        line(c, 517, "Needs", TECH[p].name.into(), NAVY);
        let first = first_missing(g, p);
        if first != p {
            line(c, 553, "Start with", TECH[first].name.into(), SKY)
        } else {
            line(
                c,
                553,
                "Northline",
                format!("Day {}", g.paper_rival_day(id)),
                NAVY,
            );
        }
    } else if g.read_lock(id).is_none() {
        line(c, 517, "Read now", "Free".into(), MINT);
        line(
            c,
            553,
            "Northline",
            format!("Day {}", g.paper_rival_day(id)),
            NAVY,
        );
    } else {
        line(
            c,
            517,
            "Base estimate",
            format!("{} RP   /   {} days", tech.price, g.paper_days(id, 0)),
            if g.science < tech.price { GOLD } else { NAVY },
        );
        line(
            c,
            553,
            "Read for free",
            format!("Day {}", g.paper_rival_day(id)),
            NAVY,
        );
    }
    c.rect(935, 592, 311, 1, BORDER);
    c.text(935, 607, 0, "LINKED PROJECTS", MUTED);
    let list = topic
        .projects
        .iter()
        .map(|&i| BRIEFS[i].title)
        .collect::<Vec<_>>()
        .join(", ");
    c.paragraph(Rect(935, 632, 312, 61), 2, &list, NAVY);
}

impl App {
    fn paper_cell(&mut self, c: &mut Canvas, id: usize, r: Rect, focus: bool) -> bool {
        let Rect(x, y, w, h) = r;
        let over = self.hit(r, Show(Paper(id)));
        let g = &self.g;
        let label = TECH[id].name;
        let known = g.tech[id];
        let blocked = prerequisite(g, id).is_some();
        if known || blocked {
            if over || focus {
                c.round(r, 11, if over { PALE_BLUE } else { INSET });
            }
            if known {
                checked(c, x + 18, y + h / 2);
            } else {
                lock(c, x + 18, y + h / 2);
            }
            c.fit(
                x + 34,
                y + 21,
                w - 40,
                2,
                label,
                if known || over { NAVY } else { MUTED },
            );
            return over;
        }
        let (status, ink) = if g.papers.ready[id] > 0 {
            ("Publish draft".into(), MINT)
        } else if let Some(study) = g.paper_study(id) {
            (format!("Writing   /   {}d left", study.left), LILAC)
        } else if g.day >= g.paper_rival_day(id) {
            ("Read for free".into(), MINT)
        } else if g.papers.watching == Some(id) {
            ("Reminder set".into(), GOLD)
        } else {
            (format!("{} RP to write", TECH[id].price), SKY)
        };
        let priority = focus || ink == MINT || ink == LILAC;
        let tint = mix(
            PAPER,
            ink,
            if over {
                32
            } else if priority {
                17
            } else {
                7
            },
        );
        c.panel(r, tint, if over || priority { ink } else { BORDER });
        c.fit(x + 12, y + 8, w - 33, 2, label, NAVY);
        c.fit(x + 12, y + 34, w - 32, 1, &status, ink);
        chevron(c, x + w - 13, y + 32, ink);
        over
    }

    pub(super) fn paper_board(&mut self, c: &mut Canvas) {
        let serving = self.page == InferenceTech;
        let g = &self.g;
        let active = g.papers.active.len();
        let ready = g.draft_count();
        let reminder = g.papers.watching;
        let lab_known = g.tech[..LAB_COUNT].iter().filter(|&&v| v).count();
        let serving_known = g.tech[LAB_COUNT..].iter().filter(|&&v| v).count();
        let next = recommendation(self);
        c.fit(
            502,
            88,
            190,
            2,
            &format!("{active} / {MAX_PAPERS} writing    {ready} ready"),
            if ready > 0 { MINT } else { MUTED },
        );
        self.button(
            c,
            Rect(701, 78, 178, 40),
            "Model map    >",
            Show(Roadmap),
            BOX,
        );

        c.round(Rect(170, 155, 1098, 104), 16, INSET);
        if let Some(kind) = next.project {
            job(c, kind, 181, 169, 76);
        } else {
            icon(c, if serving { 4 } else { 3 }, 181, 169, 76);
        }
        c.fit(269, 166, 683, 0, &next.caption, SKY);
        c.fit(269, 188, 683, 5, &next.title, NAVY);
        c.fit(269, 221, 702, 3, &next.summary, MUTED);
        self.button(c, Rect(992, 181, 253, 49), &next.label, next.action, MINT);
        self.button(
            c,
            Rect(170, 274, 188, 39),
            &format!("Lab papers   {lab_known} / {LAB_COUNT}"),
            Show(Research),
            if serving { BOX } else { NAVY },
        );
        self.button(
            c,
            Rect(370, 274, 207, 39),
            &format!(
                "Serving papers   {serving_known} / {}",
                TECH.len() - LAB_COUNT
            ),
            Show(InferenceTech),
            if serving { NAVY } else { BOX },
        );
        let hint = if let Some(id) = reminder.filter(|&id| next.paper != Some(id)) {
            format!(
                "Reminder for {} on day {}",
                TECH[id].name,
                self.g.paper_rival_day(id)
            )
        } else {
            "Hover to preview. Select a paper to open it.".into()
        };
        c.fit(599, 284, 528, 2, &hint, MUTED);
        c.right(1265, 284, 2, &format!("Day {}", self.g.day), NAVY);

        let shelves = if serving { &SERVING[..] } else { &LAB[..] };
        let focus = next.paper.filter(|&i| folder(i) == self.page);
        let mut hover = None;
        for (row, &Shelf(name, glyph, ids)) in shelves.iter().enumerate() {
            let y = 332 + row as i32 * 76;
            icon(c, glyph, 187, y, 43);
            c.center(208, y + 46, 0, name, MUTED);
            let pitch = 651 / ids.len() as i32;
            for (j, &id) in ids.iter().enumerate() {
                let r = Rect(253 + j as i32 * pitch, y, pitch - 12, 65);
                if self.paper_cell(c, id, r, Some(id) == focus) {
                    hover = Some(id);
                }
            }
            if row + 1 < shelves.len() {
                c.rect(173, y + 70, 717, 1, BOX);
            }
        }
        let first = shelves
            .iter()
            .flat_map(|s| s.2)
            .copied()
            .find(|&i| !self.g.tech[i] && prerequisite(&self.g, i).is_none())
            .unwrap_or(shelves[0].2[0]);
        let id = hover.or(focus).unwrap_or(first);
        paper_preview(c, &self.g, id, hover.is_some());
        if serving {
            c.round(Rect(170, 572, 722, 136), 14, INSET);
            c.text(188, 588, 4, "Deploying a smaller model?", NAVY);
            c.fit(
                188,
                618,
                679,
                3,
                if self.g.tech[6] {
                    "Quantization is available. Preview 8-bit serving on a live API."
                } else {
                    "Learn Quantization in Lab papers to use 8-bit serving."
                },
                MUTED,
            );
            self.button(
                c,
                Rect(187, 650, 282, 41),
                "View Quantization",
                Show(Paper(6)),
                SKY,
            );
            if next.action != Show(Serving) {
                self.button(
                    c,
                    Rect(481, 650, 231, 41),
                    "Open Serving",
                    Show(Serving),
                    BOX,
                );
            }
        }
    }
}
