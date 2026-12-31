//! The board keeps the current brief, draft and launch decision in one place.
//! Price comparisons and training-method details are optional, paused views.
use super::*;
use super::{contract_help, memory::mb};
use frontier_lab::{
    memory::Placement,
    training::Forecast,
    work::{MAX_RUNS, Staff},
};

mod compare;
mod estimate;

const LEFT: i32 = 522;
const END: i32 = 1269;
const WIDTH: i32 = END - LEFT;
const SELECTED: Color = 0xe6f0ff;

fn data(p: Plan) -> &'static str {
    if p.curated { "Curated" } else { "Basic" }
}

fn duration(p: Plan) -> &'static str {
    if p.deep { "Extended" } else { "Standard" }
}

fn draft_details(p: Plan) -> String {
    [p.design().name, p.training().name, data(p), duration(p)].join(" / ")
}

fn reserve(quote: &Forecast) -> String {
    money(quote.reserve.min(i64::from(i32::MAX)) as i32)
}

fn check(c: &mut Canvas, x: i32, y: i32, color: Color) {
    c.stroke(x - 6, y, x - 2, y + 4, 2, color);
    c.stroke(x - 2, y + 4, x + 5, y - 4, 2, color);
}

impl App {
    pub(super) fn projects(&mut self, c: &mut Canvas, t: f32) {
        let i = self.plan.kind;
        let crew = self.g.jobs().find(|r| r.plan.kind == i).map(|r| r.staff);
        if crew.is_some() {
            self.button(
                c,
                Rect(463, 78, 190, 41),
                "Active projects",
                Show(Work),
                BOX,
            );
        } else {
            use frontier_lab::development::{Assistant, program};
            let tools = self.g.passed(5) || self.g.passed(10);
            if program(i).is_some() {
                let label = if self.g.needs_program(i) {
                    "Experiments"
                } else {
                    "Pilot log"
                };
                self.button(
                    c,
                    Rect(450, 78, if tools { 125 } else { 203 }, 41),
                    label,
                    Pilot(development::Command::Open(i)),
                    if tools { BOX } else { LILAC },
                );
            }
            if tools {
                let helper = self.g.development.helper;
                let label = match helper {
                    Assistant::Off => "Tools / Manual".into(),
                    other => format!(
                        "{} fee +{}%",
                        if other == Assistant::Code {
                            "Code"
                        } else {
                            "Agent"
                        },
                        other.rate()
                    ),
                };
                self.button(c, Rect(585, 78, 154, 41), &label, Show(Assistants), LILAC);
            }
        }
        if self.g.team.len() > 1 {
            self.project_team(c, crew);
        }

        self.project_list(c);
        self.project_brief(c, t);
        if crew.is_some() {
            self.running_project(c, i);
            return;
        }

        let fit = self.g.training_fit(&self.plan);
        self.model_design(c, fit);
        self.project_options(c);
        self.project_estimate(c, fit);
    }

    fn project_team(&mut self, c: &mut Canvas, crew: Option<Staff>) {
        let kind = self.plan.kind;
        let n = match crew {
            Some(0) => self.g.team.len(),
            Some(staff) => staff.count_ones() as usize,
            None => self.g.planning_team().count_ones() as usize,
        };
        let tools = crew.is_none() && (self.g.passed(5) || self.g.passed(10));
        let label = if tools {
            "Team"
        } else if crew.is_some() {
            "Run team"
        } else {
            "Assign team"
        };
        self.button(
            c,
            if tools {
                Rect(749, 78, 130, 41)
            } else {
                Rect(669, 78, 210, 41)
            },
            &format!("{label}    {n}   >"),
            Show(Crew(crew.map(|_| kind))),
            if n < BRIEFS[kind].people { GOLD } else { BOX },
        );
    }

    // Fixed choices behave like switches. A tick keeps selection visible even
    // when the blue tint or a hover highlight is hard to distinguish.
    fn project_switch(
        &mut self,
        c: &mut Canvas,
        r: Rect,
        label: &str,
        action: Action,
        selected: bool,
    ) {
        let hover = self.hit(r, action);
        let Rect(x, y, w, h) = r;
        let (fill, ink) = if selected {
            (SELECTED, SKY)
        } else if hover {
            (BOX, SKY)
        } else {
            (INSET, NAVY)
        };
        c.panel(r, fill, if selected { SKY } else { fill });
        let marker = if selected { 23 } else { 0 };
        let size = if width(2, label) + marker + 10 <= w {
            2
        } else {
            1
        };
        let mid = x + (w + marker) / 2;
        if selected {
            check(c, mid - width(size, label) / 2 - 15, y + h / 2, SKY);
        }
        c.center(mid, y + (h - SIZES[size]) / 2 - 2, size, label, ink);
    }

    // Secondary links have the same full hit area as a button without
    // competing with the paid action at the bottom of the board.
    fn project_link(&mut self, c: &mut Canvas, r: Rect, label: &str, page: Page, ink: Color) {
        let over = self.hit(r, Show(page));
        let Rect(x, y, w, h) = r;
        if over {
            c.round(r, 9, mix(PANEL, ink, 28));
        }
        let font = if width(2, label) + 32 > w { 1 } else { 2 };
        let mid = x + w / 2 - 10;
        c.center(mid, y + (h - SIZES[font]) / 2 - 2, font, label, ink);
        chevron(c, mid + width(font, label) / 2 + 17, y + h / 2, ink);
    }

    fn project_list(&mut self, c: &mut Canvas) {
        let goal = self.g.goal();
        let tab = Rect(170, 156, 315, 43);
        c.round(tab, 12, INSET);
        for (j, label) in CHAPTERS.iter().enumerate() {
            let r = Rect(173 + 103 * j as i32, 159, 103, 37);
            let hover = self.hit(r, Browse(j));
            let picked = self.chapter == j;
            if picked || hover {
                c.round(r, 10, if picked { NAVY } else { BOX });
            }
            c.center(r.0 + 51, 167, 2, label, if picked { PAPER } else { NAVY });
        }

        for (pos, &id) in ORDER
            .iter()
            .skip(self.chapter * PAGE_SIZE)
            .take(PAGE_SIZE)
            .enumerate()
        {
            let y = 209 + pos as i32 * 65;
            let r = Rect(170, y, 315, 61);
            let hover = self.hit(r, Select(id));
            let picked = id == self.plan.kind;
            let passed = self.g.passed(id);
            let running = self.g.jobs().any(|r| r.plan.kind == id);
            let lock = self.g.lock(id);
            let locked = lock.is_some() && !passed && !running;
            if picked {
                c.round(r, 12, SELECTED);
                c.round(Rect(r.0, y + 9, 4, 43), 2, SKY);
            } else if hover {
                c.round(r, 12, INSET);
            }
            job(c, id, 179, y + 6, 48);
            if passed {
                c.oval(218, y + 46, 10, 10, MINT);
                check(c, 218, y + 46, PAPER);
            }
            let title = if picked {
                SKY
            } else if locked && !hover {
                MUTED
            } else {
                NAVY
            };
            if locked && !picked && !hover && goal != id {
                // Keep future work discoverable. Its exact requirement appears
                // on hover and remains visible on the selected brief.
                c.fit(237, y + 18, 213, 3, BRIEFS[id].title, title);
                c.oval(460, y + 28, 6, 7, MUTED);
                c.oval(460, y + 28, 4, 5, PANEL);
                c.round(Rect(452, y + 27, 16, 12), 3, MUTED);
            } else {
                c.fit(237, y + 6, 211, 4, BRIEFS[id].title, title);
                let (status, color) = if running {
                    ("In progress".into(), LILAC)
                } else if passed {
                    (format!("Best {}    /    Replay", self.g.best[id]), MUTED)
                } else if let Some(reason) = lock {
                    (reason, GOLD)
                } else if self.g.shipped[id] != 0 {
                    ("Try again".into(), GOLD)
                } else {
                    ("Available".into(), MINT)
                };
                c.fit(237, y + 32, 237, 1, &status, color);
                if goal == id {
                    icon(c, 10, 446, y + 6, 28);
                } else if self.g.first[id] {
                    icon(c, 9, 446, y + 6, 28);
                }
            }
        }
        c.rect(172, 604, 310, 1, BORDER);
        self.project_link(c, Rect(170, 615, 140, 40), "Model map", Roadmap, SKY);
        self.project_link(
            c,
            Rect(312, 615, 173, 40),
            "Model library",
            Library(self.chapter),
            SKY,
        );
        if self.g.won {
            self.button(
                c,
                Rect(170, 666, 315, 40),
                "Service contract",
                Show(Contract),
                BOX,
            );
        } else {
            let passed = self.g.completed();
            c.text(
                175,
                664,
                1,
                &format!("{passed} of {} projects passed", ORDER.len()),
                MUTED,
            );
            c.progress(
                Rect(175, 693, 300, 7),
                passed as f32 / ORDER.len() as f32,
                MINT,
            );
        }
        c.rect(502, 158, 1, 552, BORDER);
    }

    fn project_brief(&mut self, c: &mut Canvas, t: f32) {
        let i = self.plan.kind;
        let b = &BRIEFS[i];
        let preview = demos::PREVIEW;
        self.demo_preview(c, preview, i, t);
        self.hit(preview, Show(Demo));
        self.project_link(c, Rect(1092, 236, 176, 34), "Watch demo", Demo, SKY);

        c.fit(LEFT, 151, 340, 6, b.title, NAVY);
        c.right(1069, 157, 3, b.client, MUTED);
        c.paragraph(Rect(LEFT, 191, 548, 53), 3, b.prompt, NAVY);
        let people = if b.people == 1 {
            "1 person".into()
        } else {
            format!("{} staff", b.people)
        };
        let data = format!("{}    /    {people}    /    {} CU", b.data, b.units);
        c.fit(LEFT, 243, 356, 1, &data, MUTED);
        // The first two briefs have no alternative designs or serving
        // trade-offs. Their hardware details remain in Model memory.
        if self.plan.architectures().len() > 1 || !self.g.apis.is_empty() {
            let fit = self.g.deployment_fit(&self.plan, false);
            let load = self.g.deployment_load(self.plan, false);
            let (service, tone) = if !fit.fits() {
                ("Too large to serve".into(), RED)
            } else if fit.speed < 100 {
                (format!("Serve {load} CU at {}%", fit.speed), GOLD)
            } else {
                (format!("Serve {load} CU"), MUTED)
            };
            c.right(1069, 243, 1, &service, tone);
        }
        c.rect(LEFT, 274, WIDTH, 1, BORDER);
    }

    fn model_design(&mut self, c: &mut Canvas, fit: Placement) {
        let p = self.plan;
        let choices = p.architectures();
        let single = choices.len() == 1;
        let (memory, color) = if !fit.fits() {
            ("Needs memory".to_owned(), RED)
        } else if fit.speed < 100 {
            (format!("GPU speed   {}%", fit.speed), GOLD)
        } else if single {
            ("Model memory".to_owned(), SKY)
        } else {
            (format!("{} per GPU", mb(fit.per_device)), SKY)
        };
        self.project_link(
            c,
            Rect(1081, if single { 291 } else { 279 }, 188, 33),
            &memory,
            Memory,
            color,
        );
        if self.hot == Some(Show(Memory)) {
            let specs = format!(
                "{}    /    {} x {}    /    Serving load {} CU",
                p.size_label(),
                fit.shards,
                mb(fit.per_device),
                self.g.deployment_load(p, false)
            );
            c.fit(LEFT, if single { 329 } else { 362 }, WIDTH, 2, &specs, SKY);
        } else if single {
            c.text(LEFT, 329, 3, p.design().desc, MUTED);
        } else {
            c.fit(LEFT, 362, WIDTH, 1, p.design().desc, MUTED);
        }
        if single {
            c.text(LEFT, 294, 5, p.design().name, NAVY);
            return;
        }
        c.fit(LEFT, 285, 267, 2, BRIEFS[p.kind].family, NAVY);
        if p.recipes().len() > 1 {
            self.project_link(
                c,
                Rect(792, 279, 280, 33),
                &format!("Training    {}", p.training().name),
                Training,
                SKY,
            );
        }
        for (j, d) in choices.iter().enumerate() {
            let title = if self.g.validated_design(p.kind) == Some(j) {
                format!("{}   +3", d.name)
            } else {
                d.name.into()
            };
            self.project_switch(
                c,
                Rect(LEFT + j as i32 * 252, 316, 243, 39),
                &title,
                Architecture(j),
                j == p.arch,
            );
        }
    }

    fn project_options(&mut self, c: &mut Canvas) {
        let p = self.plan;
        let score = |curated, deep| self.g.quality(Plan { curated, deep, ..p });
        let data_gain = score(true, p.deep) - score(false, p.deep);
        let time_gain = score(p.curated, true) - score(p.curated, false);
        c.text(LEFT, 394, 2, "Data quality", NAVY);
        if BRIEFS[p.kind].safety > 0 {
            let bonus = self.g.assurance(Plan { curated: true, ..p })
                - self.g.assurance(Plan {
                    curated: false,
                    ..p
                });
            c.right(
                LEFT + 360,
                395,
                1,
                &format!("Curated  {bonus:+} assurance"),
                MINT,
            );
        }
        c.text(LEFT + 387, 394, 2, "Training time", NAVY);
        if (Plan { deep: true, ..p }).overfit_gap() > 0 {
            c.right(END, 395, 1, "Overfitting risk", GOLD);
        }
        let gain = |title: &str, points: i32| {
            let unit = if points.abs() == 1 { "pt" } else { "pts" };
            format!("{title}  {points:+} {unit}")
        };
        let curated = gain("Curated", data_gain);
        let extended = gain("Extended", time_gain);
        for (j, (label, action, selected)) in [
            ("Basic", Data(false), !p.curated),
            (curated.as_str(), Data(true), p.curated),
            ("Standard", Deep(false), !p.deep),
            (extended.as_str(), Deep(true), p.deep),
        ]
        .into_iter()
        .enumerate()
        {
            let x = LEFT + 387 * (j as i32 / 2) + 185 * (j as i32 % 2);
            self.project_switch(c, Rect(x, 420, 175, 40), label, action, selected);
        }
    }

    /// An active brief has a committed plan and roster. Keep its live
    /// status separate from estimates for another, unstaffed draft.
    fn running_project(&mut self, c: &mut Canvas, kind: usize) {
        let Some(run) = self.g.jobs().find(|r| r.plan.kind == kind) else {
            return;
        };
        let p = run.plan;
        let b = run.brief();
        let fraction = if run.phase() == 6 {
            1.
        } else {
            (run.done / run.work()).min(1.)
        };
        c.round(Rect(522, 294, 747, 111), 14, NAVY);
        c.text(543, 308, 5, run.phase_name(), PAPER);
        let status = if run.awaiting_input() {
            "Decision ready".to_string()
        } else if run.fitting() {
            format!("{:.1} CU assigned", self.g.fit_share(run))
        } else {
            "Staff work".into()
        };
        c.right(1247, 310, 4, &status, 0x88e8d9);
        c.progress(Rect(544, 349, 701, 11), fraction, 0x42cbb3);
        c.text(
            544,
            372,
            2,
            &format!("Stage progress   {:.0}%", 100. * fraction),
            PAPER,
        );
        let finish = self.g.timing(run).finish;
        c.right(
            1246,
            372,
            2,
            &format!("Finish ~day {finish}   /   Due day {}", run.due),
            if finish > run.due { 0xffca87 } else { 0xc4dcfa },
        );
        c.fit(524, 424, 744, 4, &draft_details(p), NAVY);
        c.fit(
            524,
            456,
            744,
            2,
            &format!(
                "{}     /     {} per GPU     /     Spent {}",
                p.size_label(),
                mb(self.g.training_fit(&p).per_device),
                money(run.spent)
            ),
            MUTED,
        );
        c.round(Rect(522, 496, 747, 118), 14, INSET);
        for (j, person) in self
            .g
            .team
            .iter()
            .filter(|person| run.staff == 0 || run.staff & (1 << person.name) != 0)
            .enumerate()
        {
            let x = 535 + j as i32 * 91;
            art::paint(c, &format!("portrait{}", person.name), x + 7, 501, 70);
            c.center(x + 42, 579, 2, NAMES[person.name], NAVY);
        }
        c.text(
            524,
            644,
            4,
            &format!("Score    {} / {}", run.score(), b.target),
            NAVY,
        );
        if b.safety > 0 {
            c.text(
                524,
                675,
                3,
                &format!("Assurance    {} / {}", run.assurance, b.safety),
                MUTED,
            );
        }
        self.button(
            c,
            Rect(945, 640, 324, 57),
            "View active run",
            Inspect(kind),
            SKY,
        );
    }
}
#[cfg(test)]
mod tests;
