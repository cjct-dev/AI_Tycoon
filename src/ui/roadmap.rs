//! The positions group related model families. All arrows, alternatives
//! and suggested steps come directly from the campaign's unlock rules.
use super::*;

const COLUMNS: [&[usize]; 4] = [
    &[1, 2, 0, 3, 14],
    &[8, 15, 16, 4, 17],
    &[9, 7, 5, 6],
    &[10, 11, 12, 13],
];
const SHORT: [&str; BRIEFS.len()] = [
    "Inbox",
    "Forecast",
    "Inspector",
    "Captions",
    "Support",
    "Code",
    "Narrator",
    "Frontier",
    "Dispatch",
    "Hybrid",
    "Agent",
    "RSI trial",
    "AGI",
    "ASI",
    "Voice",
    "Reader",
    "Search",
    "Images",
];

fn position(kind: usize) -> Rect {
    for (col, nodes) in COLUMNS.iter().enumerate() {
        if let Some(row) = nodes.iter().position(|&id| id == kind) {
            return Rect(170 + 190 * col as i32, 196 + 90 * row as i32, 155, 70);
        }
    }
    unreachable!("each model has a place on the map")
}

fn requires_model(kind: usize, other: usize) -> bool {
    Game::requirements(kind)
        .iter()
        .any(|group| group.contains(&other))
}

fn next_step(g: &Game, kind: usize) -> Option<usize> {
    g.path_to(kind).first().copied().filter(|&i| i != kind)
}

fn connector(c: &mut Canvas, from: usize, to: usize, focus: usize) {
    let Rect(x0, y0, w, h) = position(from);
    let Rect(x1, y1, ..) = position(to);
    let (color, weight) = if from == focus {
        (LILAC, 3)
    } else if to == focus {
        (SKY, 3)
    } else {
        // Long links are only visible when inspecting either endpoint.
        // Keep the short links on screen as landmarks between branches.
        if (x1 - x0).abs() > 190 || (y1 - y0).abs() > 90 {
            return;
        }
        (0xb6cada, 2)
    };
    let draw = |c: &mut Canvas, points: &[(i32, i32)]| {
        for line in points.windows(2) {
            let ((x, y), (a, b)) = (line[0], line[1]);
            c.stroke(x, y, a, b, weight, color);
        }
        let (x, y) = points[points.len() - 1];
        let (a, b) = points[points.len() - 2];
        let (dx, dy) = ((x - a).signum(), (y - b).signum());
        for sign in [-1, 1] {
            c.stroke(
                x - 6 * dx + sign * 5 * dy,
                y - 6 * dy + sign * 5 * dx,
                x,
                y,
                weight,
                color,
            );
        }
    };
    if x0 == x1 {
        if (y1 - y0).abs() > 90 {
            let (start, end) = (y0 + h / 2, y1 + h / 2);
            let lane = x0 + w + 13;
            draw(
                c,
                &[
                    (x0 + w, start),
                    (lane, start),
                    (lane, end),
                    (x0 + w + 4, end),
                ],
            );
            return;
        }
        let (top, bottom) = if y1 > y0 {
            (y0 + h, y1 - 4)
        } else {
            (y0, y1 + h + 4)
        };
        let x = x0 + w / 2;
        draw(c, &[(x, top), (x, bottom)]);
        return;
    }
    let (left, right) = (x0 + w, x1 - 4);
    let (start, end) = (y0 + h / 2, y1 + h / 2);
    if start == end && x1 - x0 == 190 {
        draw(c, &[(left, start), (right, end)]);
    } else if x1 - x0 == 190 {
        let middle = (left + right) / 2;
        draw(
            c,
            &[(left, start), (middle, start), (middle, end), (right, end)],
        );
    } else {
        // These lanes run through the horizontal and vertical gutters
        // between cards, including the long, optional paths to AGI.
        let lane = if from != focus {
            y1 - 10
        } else if y0 >= 556 {
            y0 - 10
        } else {
            y0 + h + 10
        };
        draw(
            c,
            &[
                (left, start),
                (left + 13, start),
                (left + 13, lane),
                (right - 15, lane),
                (right - 15, end),
                (right, end),
            ],
        );
    }
}

impl App {
    pub(super) fn roadmap(&mut self, c: &mut Canvas) {
        let focus = self.map_node;
        self.button(
            c,
            Rect(416, 78, 98, 41),
            "History",
            Era(origins::Command::Project(focus)),
            BOX,
        );
        let pinned = self.g.pinned();
        let path = self.g.path_to(focus);
        let goal = pinned.unwrap_or_else(|| self.g.goal());
        self.button(
            c,
            Rect(520, 78, 173, 41),
            if self.g.won {
                "Contract goal"
            } else if pinned.is_some() {
                "Pinned goal"
            } else {
                "Suggested goal"
            },
            MapNode(goal),
            BOX,
        );
        self.button(
            c,
            Rect(706, 78, 174, 41),
            "Research tree",
            Show(Research),
            LILAC,
        );
        for (i, label) in ["STARTING POINTS", "SPECIALISTS", "SYSTEMS", "MILESTONES"]
            .iter()
            .enumerate()
        {
            c.center(247 + 190 * i as i32, 160, 0, label, MUTED);
        }
        for highlighted in [false, true] {
            for to in ORDER {
                for &group in Game::requirements(to) {
                    for &from in group {
                        if (from == focus || to == focus) == highlighted {
                            connector(c, from, to, focus);
                        }
                    }
                }
            }
        }
        for id in ORDER {
            let r = position(id);
            let Rect(x, y, w, h) = r;
            let hover = self.hit(r, MapNode(id));
            let selected = id == focus;
            let finished = self.g.passed(id);
            let open = self.g.lock(id).is_none();
            let current = self.g.jobs().any(|r| r.plan.kind == id);
            let (status, tone) = if current {
                ("In progress", LILAC)
            } else if finished {
                ("Passed", MINT)
            } else if open {
                ("Unlocked", SKY)
            } else if self.g.prerequisite(id).is_some() {
                ("Locked", MUTED)
            } else if self.g.requires(id).is_some() {
                ("Research", GOLD)
            } else if self.g.program_ready(id) {
                ("Pilots", LILAC)
            } else if self.g.jobs().count() >= frontier_lab::work::MAX_RUNS {
                ("Teams busy", GOLD)
            } else if self.g.raw() >= BRIEFS[id].units && self.g.team.len() >= BRIEFS[id].people {
                ("Needs staff", GOLD)
            } else {
                ("Upgrade lab", GOLD)
            };
            let before = requires_model(focus, id);
            let after = requires_model(id, focus);
            let edge = if selected {
                NAVY
            } else if hover || before {
                SKY
            } else if after {
                LILAC
            } else if finished {
                0x8ac8bc
            } else if open {
                0x91baf4
            } else {
                BORDER
            };
            let fill = if selected {
                NAVY
            } else if hover {
                0xd9ebff
            } else if current {
                0xf0eafe
            } else if finished {
                0xe4f7f0
            } else if open {
                0xeff6ff
            } else {
                INSET
            };
            let d = if before || after || hover { 2 } else { 1 };
            c.round(Rect(x, y + 2, w, h), 13, BOX);
            c.round(r, 13, edge);
            c.round(Rect(x + d, y + d, w - 2 * d, h - 2 * d), 13 - d, fill);
            job(c, id, x + 3, y + 10, 50);
            c.fit(
                x + 55,
                y + 11,
                w - 60,
                3,
                SHORT[id],
                if selected { PAPER } else { NAVY },
            );
            let ink = if selected {
                if finished { 0x78efd5 } else { 0xbbd8ff }
            } else {
                tone
            };
            c.fit(x + 55, y + 39, w - 60, 1, status, ink);
            if let Some(index) = path.iter().position(|&step| step == id) {
                c.oval(x + 11, y + 11, 13, 13, PANEL);
                c.oval(
                    x + 11,
                    y + 11,
                    11,
                    11,
                    if pinned == Some(focus) { MINT } else { SKY },
                );
                c.center(x + 11, y + 2, 0, &(index + 1).to_string(), PAPER);
            }
            if finished {
                c.oval(x + 42, y + 51, 9, 9, MINT);
                c.stroke(x + 38, y + 51, x + 41, y + 54, 2, PAPER);
                c.stroke(x + 41, y + 54, x + 46, y + 48, 2, PAPER);
            }
        }
        c.round(Rect(550, 556, 345, 70), 13, INSET);
        for (i, (label, ink)) in [("Leads here", SKY), ("Opens paths", LILAC)]
            .into_iter()
            .enumerate()
        {
            let x = 567 + 161 * i as i32;
            c.stroke(x, 591, x + 24, 591, 3, ink);
            for sign in [-1, 1] {
                c.stroke(x + 18, 591 + 5 * sign, x + 24, 591, 3, ink);
            }
            c.text(x + 35, 580, 2, label, ink);
        }
        if self.g.won || path.is_empty() {
            c.text(172, 651, 3, "Select any model to trace its branches.", NAVY);
            c.text(
                172,
                681,
                2,
                if self.g.won {
                    "Revisit any project or meet the next client contract."
                } else {
                    "You can reach ASI without passing every project."
                },
                MUTED,
            );
        } else {
            c.fit(
                172,
                646,
                277,
                4,
                &format!(
                    "{} {} to {}",
                    path.len(),
                    if path.len() == 1 { "step" } else { "steps" },
                    SHORT[focus]
                ),
                NAVY,
            );
            c.fit(
                172,
                679,
                283,
                2,
                if pinned == Some(focus) {
                    "Following the numbered route"
                } else {
                    "Numbers show one possible route"
                },
                MUTED,
            );
            self.button(
                c,
                Rect(465, 650, 195, 49),
                if pinned == Some(focus) {
                    "Unpin goal"
                } else if pinned.is_some() {
                    "Switch goal"
                } else {
                    "Pin as goal"
                },
                PinGoal(focus),
                if pinned == Some(focus) { BOX } else { MINT },
            );
        }
        self.button(
            c,
            Rect(672, 650, 223, 49),
            "Back to projects",
            Show(Projects),
            BOX,
        );
        self.roadmap_detail(c, focus);
    }

    fn roadmap_detail(&mut self, c: &mut Canvas, id: usize) {
        let b = &BRIEFS[id];
        let groups = Game::requirements(id);
        let met = |group: &[usize]| group.iter().any(|&model| self.g.passed(model));
        let done = groups.iter().filter(|group| met(group)).count();
        c.round(Rect(916, 155, 353, 552), 16, INSET);
        c.round(Rect(916, 155, 353, 92), 16, NAVY);
        c.rect(916, 221, 353, 26, NAVY);
        job(c, id, 924, 166, 65);
        c.fit(994, 170, 255, 5, b.title, PAPER);
        let target = if b.safety > 0 {
            format!("Score {}    /    Assurance {}", b.target, b.safety)
        } else {
            format!("Score {}    /    {} RP", b.target, self.g.reward(id))
        };
        c.fit(994, 205, 255, 2, &target, 0xc2dcff);
        if groups.is_empty() {
            c.text(934, 263, 3, "No earlier model needed", MINT);
            c.paragraph(Rect(934, 300, 318, 74), 2, b.prompt, NAVY);
        } else {
            c.text(934, 263, 3, "Pass one from each row", NAVY);
            c.right(
                1250,
                263,
                2,
                &format!("{done} / {}", groups.len()),
                if done == groups.len() { MINT } else { SKY },
            );
        }
        for (index, &group) in groups.iter().enumerate() {
            let y = 297 + 44 * index as i32;
            let passed = group.iter().any(|&k| self.g.passed(k));
            c.oval(947, y + 17, 12, 12, if passed { MINT } else { 0xd6e4f3 });
            if passed {
                c.stroke(941, y + 17, 945, y + 21, 3, PAPER);
                c.stroke(945, y + 21, 953, y + 13, 3, PAPER);
            } else {
                c.center(947, y + 7, 2, &(index + 1).to_string(), SKY);
            }
            let w = (286 + 28) / group.len() as i32 - 28;
            for (j, &previous) in group.iter().enumerate() {
                let x = 966 + (w + 28) * j as i32;
                if j > 0 {
                    c.center(x - 14, y + 10, 0, "OR", MUTED);
                }
                let ink = if self.g.passed(previous) { MINT } else { PAPER };
                self.button(
                    c,
                    Rect(x, y, w, 34),
                    SHORT[previous],
                    MapNode(previous),
                    ink,
                );
            }
        }
        if groups.len() <= 2 {
            let children = ORDER
                .into_iter()
                .filter(|&other| requires_model(other, id))
                .collect::<Vec<_>>();
            if children.is_empty() {
                c.paragraph(
                    Rect(935, 389, 314, 64),
                    2,
                    "Pass this final milestone to open continuing service contracts.",
                    LILAC,
                );
            } else {
                c.text(935, 386, 0, "LEADS TOWARD", LILAC);
                for (j, &next) in children.iter().enumerate() {
                    let x = 934 + (j % 3) as i32 * 108;
                    let y = 409 + (j / 3) as i32 * 36;
                    self.button(c, Rect(x, y, 101, 30), SHORT[next], MapNode(next), PAPER);
                }
            }
        }
        c.rect(933, 486, 318, 1, BORDER);
        if let Some(tech) = self.g.requires(id) {
            let t = &TECH[tech];
            let action = if let Some(study) = self.g.paper_study(tech) {
                format!("{}d left", study.left)
            } else if self.g.papers.ready[tech] > 0 {
                "Publish".into()
            } else if self.g.read_lock(tech).is_none() {
                "Read free".into()
            } else {
                format!("{} RP", t.price)
            };
            self.button(
                c,
                Rect(933, 498, 318, 39),
                &format!("{}  /  {action}  >", t.name),
                Show(Paper(tech)),
                LILAC,
            );
        } else {
            icon(c, 3, 935, 496, 39);
            c.text(
                980,
                506,
                2,
                if b.research.is_empty() {
                    "No research required"
                } else {
                    "Research complete"
                },
                MINT,
            );
        }
        let seats = if b.people == 1 { "person" } else { "people" };
        c.text(
            935,
            554,
            2,
            &format!("{} {seats}    /    {} CU", b.people, b.units),
            NAVY,
        );
        if self.g.passed(id) {
            c.right(1250, 554, 2, &format!("Best {}", self.g.best[id]), MINT);
        }
        let current = self.g.jobs().any(|r| r.plan.kind == id);
        if let Some(step) = next_step(&self.g, id) {
            self.button(
                c,
                Rect(933, 593, 318, 40),
                &format!("Try {} first  >", BRIEFS[step].title),
                MapNode(step),
                SKY,
            );
        } else {
            let (state, ink) = if current {
                ("Training in progress.".to_owned(), LILAC)
            } else if let Some(reason) = self.g.lock(id) {
                (reason, GOLD)
            } else if self.g.passed(id) {
                ("Replay for income or research.".to_owned(), MINT)
            } else {
                ("Project unlocked.".to_owned(), MINT)
            };
            c.fit(935, 603, 316, 2, &state, ink);
        }
        self.button(
            c,
            Rect(933, 645, 318, 45),
            if current {
                "View active run"
            } else if self.g.lock(id).is_none() {
                "Plan this project"
            } else {
                "Preview this project"
            },
            if current { Inspect(id) } else { Repeat(id) },
            NAVY,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggestions_skip_satisfied_groups_including_alternatives() {
        let mut g = Game::default();
        for id in [11, 15, 5] {
            g.best[id] = BRIEFS[id].target;
            g.cleared[id] = true;
        }
        // The AGI trial still needs an audio precedent. The passed document
        // reader and code assistant already cover the other choice groups.
        assert!(matches!(next_step(&g, 12), Some(3 | 14)));
        g.best[14] = BRIEFS[14].target;
        assert_eq!(next_step(&g, 12), None);
    }

    #[test]
    fn every_model_and_alternative_is_reachable_without_spending() {
        let mut a = App::new(Game::default());
        let mut c = Canvas::new(W, H);
        a.act(Show(Projects));
        a.act(Show(Roadmap));
        let before = serde_json::to_vec(&a.g).unwrap();
        for id in ORDER {
            let Rect(x, y, w, h) = position(id);
            a.mouse = (x + w / 2, y + h / 2);
            a.draw(&mut c, 0.);
            assert_eq!(a.hot, Some(MapNode(id)));
            a.act(MapNode(id));
            a.draw(&mut c, 0.);
            assert_eq!(a.map_node, id);
            assert!(a.buttons.iter().any(|b| b.1 == Repeat(id)));
            for &group in Game::requirements(id) {
                for &k in group {
                    assert!(a.buttons.iter().any(|b| b.0.0 > 916 && b.1 == MapNode(k)));
                }
            }
            if let Some(tech) = a.g.requires(id) {
                assert!(a.buttons.iter().any(|b| b.1 == Show(Paper(tech))));
            }
        }
        a.act(Repeat(13));
        assert_eq!(a.page, Projects);
        assert_eq!(a.plan.kind, 13);
        assert_eq!(before, serde_json::to_vec(&a.g).unwrap());
    }
}
