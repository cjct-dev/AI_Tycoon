//! Longer-running goals and choices about public distribution.
use super::*;
use frontier_lab::{
    assignments::project,
    community::{CONTRIBUTION_THRESHOLD, GROUPS, Version, family},
    reputation::Reason,
};

impl App {
    pub(super) fn assignments(&mut self, c: &mut Canvas) {
        c.text(171,158,2,"Choose a specialist or anyone with rank 3 in that skill. One project at a time. Benefits last 20 days.",MUTED);
        for (role, &role_name) in ROLES.iter().enumerate().skip(1) {
            let spec = project(role).unwrap();
            let y = 199 + (role as i32 - 1) * 112;
            c.round(Rect(170, y, 1099, 104), 16, INSET);
            c.text(189, y + 10, 4, spec.name, NAVY);
            c.text(189, y + 46, 2, role_name, MUTED);
            c.wrap(422, y + 10, 522, 1, spec.description, MUTED);
            c.wrap(422, y + 56, 522, 2, spec.benefit, MINT);
            let days = self.g.benefit_days(role);
            if days > 0 {
                c.text(189, y + 73, 0, &format!("ACTIVE     {days} DAYS"), MINT);
                c.progress(Rect(977, y + 43, 268, 12), days as f32 / 20., MINT);
                c.center(1110, y + 66, 2, "Benefit active", MINT);
                continue;
            }
            if let Some(a) = self.g.assignments.active.filter(|a| a.role == role) {
                c.text(
                    189,
                    y + 74,
                    0,
                    &format!("RETURNS DAY {}", self.g.day + a.days),
                    LILAC,
                );
                self.button(
                    c,
                    Rect(977, y + 8, 268, 41),
                    &format!("Wait {}d for {}", a.days, NAMES[a.person]),
                    AwaitStaff,
                    MINT,
                );
                self.button(
                    c,
                    Rect(977, y + 56, 268, 39),
                    "Cancel without refund",
                    CancelProject,
                    BOX,
                );
                continue;
            }
            let workers: Vec<_> = self
                .g
                .team
                .iter()
                .enumerate()
                .filter_map(|(i, p)| Some((i, p.name, p.side_project_days(role)?)))
                .collect();
            if workers.is_empty() {
                self.button(
                    c,
                    Rect(977, y + 29, 268, 42),
                    "Train or recruit",
                    Show(Team),
                    BOX,
                );
            } else {
                let cols = if workers.len() > 6 {
                    3
                } else if workers.len() > 1 {
                    2
                } else {
                    1
                };
                let w = 274 / cols;
                let rows = workers.len().div_ceil(cols as usize) as i32;
                let h = if rows == 1 {
                    42
                } else if rows == 2 {
                    37
                } else {
                    26
                };
                for (j, (i, name, duration)) in workers.into_iter().enumerate() {
                    let x = 977 + (j as i32 % cols) * w;
                    let dy = y + (104 - rows * (h + 6)) / 2 + (j as i32 / cols) * (h + 6);
                    let locked = self.g.assignment_lock(i, role);
                    let label = format!("{}    {duration}d", NAMES[name]);

                    self.button(
                        c,
                        Rect(x, dy, w - 6, h),
                        &label,
                        Assign(i, role),
                        if locked.is_none() { LILAC } else { BOX },
                    );
                }
                c.text(
                    189,
                    y + 74,
                    0,
                    &format!("PROJECT COST    {}", money(self.g.assignment_cost())),
                    GOLD,
                );
            }
        }
        let preview = if let Some(Assign(i, role)) = self.hot {
            self.g
                .assignment_lock(i, role)
                .map(|s| (s, true))
                .or_else(|| super::staff::absence(&self.g, 1 << self.g.team[i].name))
        } else {
            None
        };
        if let Some((message, short)) = preview {
            c.fit(173, 665, 794, 2, &message, if short { RED } else { GOLD });
        } else {
            c.text(
                173,
                665,
                2,
                if self.g.assignments.active.is_some() {
                    "Bills continue. Waiting stops for decisions, alerts and staff returns."
                } else {
                    "Choose a person to begin. More experienced specialists finish sooner."
                },
                MUTED,
            );
        }
        self.button(c, Rect(978, 657, 289, 44), "Back to team", Show(Team), MINT)
    }
    pub(super) fn contract(&mut self, c: &mut Canvas) {
        let g = &self.g;
        let (kind, quality, days) = g.challenge();
        let b = &BRIEFS[kind];
        c.round(Rect(170, 157, 646, 553), 16, INSET);
        job(c, kind, 186, 170, 108);
        c.text(
            307,
            180,
            2,
            &format!(
                "{}    /    Day {} of {}",
                g.contract_name(),
                g.day,
                g.deadline
            ),
            MUTED,
        );
        c.fit(307, 219, 458, 6, b.title, NAVY);
        c.text(195, 296, 2, "Qualifying service days", NAVY);
        c.right(
            790,
            296,
            2,
            &format!("{} / {days}", g.reliable_days.min(days)),
            MINT,
        );
        c.progress(
            Rect(195, 334, 590, 13),
            g.reliable_days.min(days) as f32 / days as f32,
            MINT,
        );
        let terms = if g.contract_secured() {
            [
                format!("All {days} qualifying service days recorded."),
                format!(
                    "{} due on day {}. No more service required.",
                    money(g.contract_award()),
                    g.deadline
                ),
                "You can retire or change any API now.".into(),
            ]
        } else {
            [
                format!("Host {} with a score of {quality} or higher.", b.title),
                "Keep it under 60 days old. Meet demand for every API.".to_owned(),
                g.contract_condition(),
            ]
        };
        for (j, s) in terms.into_iter().enumerate() {
            let y = 376 + 41 * j as i32;
            c.oval(201, y + 11, 4, 4, SKY);
            c.text(219, y, 3, &s, NAVY);
        }
        let state = g.contract_status();
        c.fit(
            194,
            532,
            591,
            4,
            &state,
            if g.contract_secured() || (g.contract_ready() && !g.contract_out_of_time()) {
                MINT
            } else {
                GOLD
            },
        );
        c.text(
            195,
            578,
            2,
            &format!("{} days until settlement.", g.deadline - g.day),
            MUTED,
        );
        c.round(Rect(832, 157, 435, 553), 16, INSET);
        c.text(854, 181, 5, "Contract terms", NAVY);
        c.text(
            854,
            232,
            3,
            &format!(
                "Win   +{} and up to 10 reputation",
                money(g.contract_award())
            ),
            MINT,
        );
        c.wrap(
            854,
            272,
            390,
            2,
            &format!(
                "Miss   Lose up to 15 reputation. The fee is {} or 10% of cash, whichever is less.",
                money(g.contract_penalty())
            ),
            GOLD,
        );
        c.rect(854, 344, 390, 1, BORDER);
        icon(c, 9, 848, 366, 101);
        let medal = g.service_medal();
        c.text(
            957,
            375,
            4,
            if medal.is_empty() {
                "Service medals"
            } else {
                medal
            },
            NAVY,
        );
        c.text(
            957,
            412,
            2,
            &format!("{} wins    /    Goal {}", g.wins, g.service_goal()),
            MUTED,
        );
        c.wrap(854,476,391,2,"At 12, 24 and 36 wins you earn bronze, silver and gold medals with cash awards. Contracts keep rotating after gold.",MUTED);
        c.wrap(854,583,391,2,&format!("Competition puts API rates at {}% of their original level. The next period will pay {}%.",g.service_market(),g.service_market_next()),SKY);
        let speed_target = matches!(
            g.contract_requirement(),
            frontier_lab::contracts::Requirement::Performance(_)
        );
        let (label, action) = if speed_target && g.pursuing_contract() {
            if let Some(slot) = g.apis.iter().position(|a| a.kind == kind && a.age < 60) {
                ("Test API settings", Show(TestSetup(slot)))
            } else {
                ("Check speed targets", Show(Benchmarks(kind)))
            }
        } else {
            ("Check serving", Show(Serving))
        };
        self.button(c, Rect(194, 638, 284, 48), label, action, BOX);
        let project = self.g.contract_project();
        let advance = self.can_await_settlement();
        if advance {
            c.fit(
                195,
                604,
                593,
                1,
                if self.g.contract_out_of_time() {
                    "The fee applies at settlement. Bills and events continue."
                } else {
                    "Bills continue. Time stops for decisions, service gaps and payment."
                },
                MUTED,
            );
        } else if let Some(api) = self.g.apis.iter().find(|a| a.kind == kind && a.age < 60)
            && let Some(advice) = self.g.performance_barrier(api)
        {
            c.fit(195, 604, 593, 1, &advice, GOLD);
        }
        self.button(
            c,
            Rect(493, 638, 292, 48),
            if advance {
                "Advance to next alert"
            } else if !self.g.pursuing_contract() {
                "Project board"
            } else if project != kind {
                "Train partner model"
            } else {
                "Train a model"
            },
            if advance {
                AwaitSettlement
            } else if self.g.pursuing_contract() && (!self.draft || self.plan.kind != project) {
                Repeat(project)
            } else {
                Show(Projects)
            },
            MINT,
        );
    }

    pub(super) fn library(&mut self, c: &mut Canvas, n: usize) {
        for (j, label) in CHAPTERS.iter().enumerate() {
            self.button(
                c,
                Rect(170 + j as i32 * 145, 155, 137, 37),
                label,
                Show(Library(j)),
                if j == n { NAVY } else { BOX },
            );
        }
        let lib = &self.g.library;
        c.right(
            1265,
            164,
            2,
            &format!(
                "{} approved    /    {} open source    /    {} downloads",
                lib.models.len(),
                lib.repositories.len(),
                lib.downloads()
            ),
            MINT,
        );
        for (j, &id) in ORDER.iter().skip(n * PAGE_SIZE).take(PAGE_SIZE).enumerate() {
            let x = 170 + (j % 2) as i32 * 557;
            let y = 209 + (j / 2) as i32 * 133;
            let g = &self.g;
            let public = g.library.public(id);
            c.round(Rect(x, y, 540, 124), 15, INSET);
            job(c, id, x + 10, y + 16, 87);
            c.text(x + 107, y + 10, 4, BRIEFS[id].title, NAVY);
            if let Some(m) = g.library.latest(id) {
                c.fit(
                    x + 107,
                    y + 45,
                    408,
                    2,
                    &format!(
                        "v{}   /   {}   /   Score {}",
                        m.number,
                        m.architecture(),
                        m.score
                    ),
                    MUTED,
                );
                let fresh = public.is_some_and(|r| r.model.number == m.number);
                let status = if let Some(r) = public {
                    format!("Open v{}   /   {} downloads", r.model.number, r.downloads)
                } else {
                    "Private checkpoint".into()
                };
                c.fit(
                    x + 107,
                    y + 86,
                    246,
                    1,
                    &status,
                    if public.is_some() { MINT } else { MUTED },
                );
                let label = if fresh {
                    "View details"
                } else if public.is_some() {
                    "Update source"
                } else {
                    "Open source"
                };
                self.button(
                    c,
                    Rect(x + 359, y + 74, 165, 39),
                    label,
                    Show(Share(Some(id))),
                    if fresh { BOX } else { LILAC },
                );
            } else {
                c.fit(x + 107, y + 46, 397, 1, BRIEFS[id].family, MUTED);
                c.text(x + 107, y + 84, 2, "Pass to save a model.", MUTED);
                self.button(
                    c,
                    Rect(x + 359, y + 74, 165, 39),
                    "View project",
                    Repeat(id),
                    BOX,
                )
            }
        }
        c.wrap(172,622,799,2,"The library keeps the latest approved version of each model. Open-source projects let other teams use and modify your work. Publishing a study alone keeps the model private.",MUTED);
        self.button(
            c,
            Rect(1004, 644, 263, 47),
            "Project board",
            Show(Projects),
            MINT,
        )
    }
    pub(super) fn sharing(&mut self, c: &mut Canvas, id: Option<usize>) {
        let g = &self.g;
        let (m, pay, action, back) = if let Some(i) = id {
            let Some(m) = g.library.latest(i) else { return };
            (
                *m,
                -g.packaging_fee(i),
                OpenArchive(i),
                Show(Library(chapter(i))),
            )
        } else {
            let Some(r) = &g.run else { return };
            (
                Version::from_run(r, g.day, g.shipped[r.plan.kind] + 1),
                g.open_grant(r) + g.grant(r),
                ShareRun,
                Show(Report),
            )
        };
        let public = g.library.public(m.kind);
        let current = public.is_some_and(|r| r.model.number == m.number);
        let b = &BRIEFS[m.kind];
        c.round(Rect(170, 158, 411, 553), 17, INSET);
        job(c, m.kind, 299, 173, 150);
        c.center(375, 340, 5, &format!("{}   v{}", b.title, m.number), NAVY);
        c.center(375, 383, 2, m.architecture(), MUTED);
        c.center(
            375,
            422,
            3,
            &format!("Score {}    /    Target {}", m.score, b.target),
            MINT,
        );
        c.rect(195, 473, 357, 1, BORDER);
        c.text(196, 500, 0, "COMMUNITY", LILAC);
        let downloads = public.map_or(0, |v| v.downloads);
        c.text(196, 537, 4, &format!("{downloads} downloads"), NAVY);
        c.progress(
            Rect(196, 579, 357, 12),
            downloads as f32 / CONTRIBUTION_THRESHOLD as f32,
            MINT,
        );
        c.wrap(196,613,346,2,"Earn a research point when the project reaches 500 downloads. Each project earns this once.",MUTED);
        let next = g.library.bonus_after_open(m.kind);
        let archive_points = g.reputation_change(Reason::Archive(m.kind));
        let note = if current {
            "This version is already public.".into()
        } else if pay > 0 {
            format!(
                "Community grant {} including any prize. +{} RP and {:+} reputation. No license or hosted API for this run.",
                money(pay),
                g.reward(m.kind) + 3,
                g.reputation_change(Reason::Shared(m.kind))
            )
        } else if g.archive_royalty(m.kind) > 0 {
            let royalty = g.archive_royalty(m.kind);
            let benefit = if public.is_some() {
                "This update keeps existing downloads.".to_owned()
            } else {
                format!("First public release earns +1 RP and {archive_points:+} reputation.")
            };
            format!(
                "The {} total includes {} for packaging and a {} study royalty. {benefit}",
                money(-pay),
                money(-pay - royalty),
                money(royalty)
            )
        } else if public.is_some() {
            format!(
                "Pay {} for a new public version. Earlier releases stay available and downloads carry over.",
                money(-pay)
            )
        } else {
            format!(
                "Pay {} to clear the rights and package this version. +1 RP and {archive_points:+} reputation.",
                money(-pay)
            )
        };
        for(j,(title,description))in[
            ("What's included","Share the weights, source code, training recipe, evaluation and data documentation. Clear redistribution rights so others can use, modify and share the model.".to_owned()),
            ("An open ecosystem",format!("Reuse shared tools for a {next}% fitting speed bonus in {}. Self-hosting competes with your paid service, cutting API revenue for {} by 15%.",GROUPS[family(m.kind)],b.title)),
            ("Release terms",note),
        ].into_iter().enumerate(){
            let y=168+j as i32*138;
            c.text(615,y,5,title,NAVY);
            c.wrap(615,y+43,628,3,&description,MUTED);
        }
        if !current {
            c.text(615, 596, 2, "Open releases are permanent.", GOLD)
        }
        self.button(c, Rect(615, 648, 258, 47), "Back", back, BOX);
        if !current {
            self.button(
                c,
                Rect(888, 648, 361, 47),
                "Release open source",
                action,
                LILAC,
            )
        }
    }
}
