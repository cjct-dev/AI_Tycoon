//! Experiment planning is separate from full-scale run setup. A single
//! shared bench can run alongside training jobs, courses and research papers.
mod assistants;
mod controls;
mod notebook;
#[cfg(test)]
mod tests;

use super::*;
use frontier_lab::{
    careers::SKILLS,
    development::{Assistant, FollowUp, Program, Progress, Quote, Study, Task, program},
    sim::Plan as TrainingPlan,
    work::Staff,
};

const BLUE: Color = 0xe7f0ff;
const TEAL: Color = 0xe1f5ef;
const INK: [Color; 2] = [SKY, LILAC];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Open(usize),
    Propose(usize),
    Seat(usize),
    Rent,
    Launch,
    Advance,
    Use(Assistant),
    Notebook(usize),
    Continue,
    Plan,
}
use Command::*;

#[derive(Clone, Copy)]
struct Proposal {
    step: usize,
    method: usize,
    staff: Staff,
}

pub(super) struct Bench {
    pub back: Page,
    pub finances: bool,
    // A background pilot can finish while a different brief is on the board.
    pub plan: TrainingPlan,
    launched: Option<TrainingPlan>,
    proposals: [Option<Proposal>; BRIEFS.len()],
    method: usize,
    staff: Staff,
    review: Option<usize>,
    pub ready: Option<usize>,
}

impl Default for Bench {
    fn default() -> Self {
        Self {
            back: Projects,
            finances: false,
            plan: TrainingPlan::default(),
            launched: None,
            proposals: [None; BRIEFS.len()],
            method: 0,
            staff: 0,
            review: None,
            ready: None,
        }
    }
}

impl App {
    pub(super) fn selected_study(&self) -> Option<usize> {
        let kind = self.bench.plan.kind;
        let progress = self.g.progress(kind)?;
        self.bench.review.or_else(|| {
            if self.g.needs_program(kind) {
                Some(progress.step)
            } else {
                progress.step.checked_sub(1)
            }
        })
    }

    pub(super) fn open_experiment(&mut self, kind: usize) {
        let Some(p) = program(kind) else { return };
        self.bench.plan = if self.draft && self.plan.kind == kind {
            self.plan
        } else {
            self.bench
                .launched
                .filter(|p| p.kind == kind)
                .unwrap_or_else(|| self.project_plan(kind))
        };
        self.bench.review = None;
        let state = self.g.progress(kind).unwrap();
        let mut missing_staff = false;
        if let Some(active) = self.g.development.active.filter(|a| a.result.kind == kind) {
            self.bench.method = active.result.method;
            self.bench.staff = active.staff;
        } else if let Some(saved) = self.bench.proposals[kind].filter(|d| d.step == state.step) {
            self.bench.method = saved.method;
            self.bench.staff = saved.staff & self.g.idle_staff();
            missing_staff = self.bench.staff != saved.staff;
        } else {
            self.bench.staff = self.g.pilot_team(kind);
            self.bench.method = if state.study(p).task == Task::Architecture {
                self.bench.plan.arch
            } else if state.step >= p.studies.len() && state.achieved[0] >= state.target[0] {
                2
            } else {
                0
            };
        }
        if self.bench.ready == Some(kind) {
            if let Some(design) = self.g.validated_design(kind) {
                self.bench.plan.arch = design;
                self.bench.launched = None;
            }
            self.bench.ready = None;
        }
        if !self.draft || self.plan.kind == kind {
            self.plan = self.bench.plan;
            self.chapter = chapter(kind);
            self.draft = true;
        }
        self.open(Experiments);
        if missing_staff {
            self.tell("Some pilot staff are unavailable. Check your team before launching.");
        }
    }

    fn remember_proposal(&mut self) {
        let kind = self.bench.plan.kind;
        self.bench.proposals[kind] = Some(Proposal {
            step: self.g.progress(kind).unwrap().step,
            method: self.bench.method,
            staff: self.bench.staff,
        });
    }

    pub(super) fn bench_action(&mut self, cmd: Command) {
        if self.forced() != Home {
            return;
        }
        match cmd {
            Open(kind) => self.open_experiment(kind),
            Use(helper) => match self.g.set_helper(helper) {
                Ok(_) => self.save = true,
                Err(reason) => self.tell(reason),
            },
            Propose(method) if method < 3 => {
                self.bench.method = method;
                self.remember_proposal();
            }
            Rent => {
                self.g.development.rent ^= true;
                self.save = true;
            }
            Seat(name) if name < NAMES.len() && self.g.idle_staff() & (1 << name) != 0 => {
                let proposed = self.bench.staff ^ (1 << name);
                if proposed.count_ones() <= 2 {
                    self.bench.staff = proposed;
                    self.remember_proposal();
                } else {
                    self.tell("Choose up to two people. Click a selected portrait to free a seat.");
                }
            }
            Notebook(step) => self.bench.review = Some(step),
            Continue => self.bench.review = None,
            Plan => {
                if self.plan.kind != self.bench.plan.kind {
                    self.g.selection = None;
                    self.parked_staff = None;
                }
                self.plan = self.bench.plan;
                self.chapter = chapter(self.plan.kind);
                self.draft = true;
                self.open(Projects);
            }
            Launch => {
                match self
                    .g
                    .start_pilot(self.bench.plan.kind, self.bench.staff, self.bench.method)
                {
                    Ok(note) => {
                        self.bench.launched = Some(self.bench.plan);
                        self.bench.proposals[self.bench.plan.kind] = None;
                        self.speed = self.speed.max(1);
                        self.save = true;
                        self.open(Home);
                        self.tell(note);
                    }
                    Err(reason) => self.tell(reason),
                }
            }
            Advance => self.await_pilot(),
            _ => {}
        }
    }

    fn await_pilot(&mut self) {
        if let Some(pilot) = self.g.development.active {
            self.advance_days(pilot.left);
        }
    }

    pub(super) fn pilot_card(&mut self, c: &mut Canvas) {
        let a = self.g.development.active.unwrap();
        let trial = a.result;
        let kind = trial.kind;
        let study = trial.study();
        c.card(Rect(1030, 99, 389, 324));
        c.text(1055, 121, 0, "PILOT IN PROGRESS", LILAC);
        c.right(1393, 119, 2, &format!("{}d left", a.left), NAVY);
        c.progress(
            Rect(1055, 154, 338, 8),
            (trial.days - a.left) as f32 / trial.days as f32,
            LILAC,
        );
        c.fit(1055, 179, 339, 6, BRIEFS[kind].title, NAVY);
        c.fit(
            1055,
            227,
            339,
            4,
            study.method_name(kind, trial.method),
            LILAC,
        );
        let location = self.bench_location(a);
        c.fit(
            1055,
            260,
            337,
            2,
            &format!("{}    /    {location}", self.g.roster(a.staff)),
            MUTED,
        );
        self.button(
            c,
            Rect(1055, 299, 339, 41),
            "View experiment",
            Pilot(Open(kind)),
            BOX,
        );
        self.button(
            c,
            Rect(1055, 352, 339, 47),
            "Advance to next decision",
            Pilot(Advance),
            MINT,
        );
    }

    pub(super) fn experiments(&mut self, c: &mut Canvas) {
        let k = self.bench.plan.kind;
        let (Some(p), Some(state)) = (program(k), self.g.progress(k)) else {
            return;
        };
        self.button(
            c,
            Rect(484, 78, 179, 41),
            "AI history",
            Era(origins::Command::Project(k)),
            BOX,
        );
        let (label, action) = self.practice_link(k);
        self.button(c, Rect(675, 78, 205, 41), label, action, BOX);
        if state.passed(p) || self.bench.review.is_some() || !self.g.needs_program(k) {
            self.notebook(c, p, state);
            return;
        }
        if let Some(pilot) = self.g.development.active.filter(|a| a.result.kind == k) {
            let last = pilot.result;
            self.evidence(c, p, state, last.gains, last.method);
            self.live_pilot(c, pilot);
            return;
        }
        let study = state.study(p);
        let correction = state.step >= p.studies.len();
        c.fit(539, 161, 728, 5, study.question, NAVY);
        let role = SKILLS[study.role];
        let rank = self.g.team_skill(self.bench.staff, study.role);
        // Preview the same proposal on the bars and the hardware estimate.
        let quotes =
            [0, 1, 2].map(|method| self.g.pilot_quote(k, self.bench.staff, method).unwrap());
        let mut preview = self.bench.method;
        for (m, &quote) in quotes.iter().enumerate() {
            if self.proposal(c, study, m, quote) {
                preview = m;
            }
        }
        if study.task == Task::Architecture {
            let plan = frontier_lab::sim::Plan {
                arch: preview,
                ..self.bench.plan
            };
            let fit = self.g.training_fit(&plan);
            let note = format!(
                "Full run +3 score   /   {} setup   /   {} per GPU   /   {}   /   API {} CU",
                money(self.g.setup(plan)),
                memory::mb(fit.per_device),
                fit.label(),
                self.g.deployment_load(plan, false)
            );
            c.fit(
                539,
                204,
                728,
                2,
                &note,
                if fit.fits() { MUTED } else { RED },
            );
        } else if let Some(link) = state.follow_up() {
            let note = format!(
                "{}    /    +{} {} included. {}",
                study.method_name(k, link.method),
                FollowUp::BONUS,
                ["A", "B"][link.axis],
                link.reason
            );
            c.fit(539, 204, 728, 2, &note, MINT);
        } else {
            let note = if correction {
                "Close the shortfall on fresh cases. The gains here are exact."
            } else {
                "Choose one test. Get both metrics to target before the full run."
            };
            c.fit(539, 204, 728, 2, note, MUTED);
        }
        let q = quotes[self.bench.method];
        self.evidence(c, p, state, quotes[preview].gains, preview);
        c.text(539, 526, 3, "Pilot team   /   Pick one or two", NAVY);
        let bonus = if q.specialist && !correction {
            "    +1 to both"
        } else {
            ""
        };
        c.right(
            1269,
            528,
            2,
            &format!("{role} rank   {rank}/{}{bonus}", p.specialist_rank()),
            if q.specialist { MINT } else { MUTED },
        );
        self.seats(c, study.role);
        self.bench_controls(c, q);
    }

    fn bench_location(&self, pilot: frontier_lab::development::Pilot) -> String {
        let usage = self.g.pilot_capacity(pilot.staff, pilot.cu);
        let mut text = if pilot.cu == 0 {
            "Rental".into()
        } else {
            format!("Bench {} CU", usage.bench_loss)
        };
        if usage.systems_loss > 0 {
            text.push_str(&format!("   /   Staff -{} CU", usage.systems_loss));
        }
        text
    }

    fn evidence(
        &mut self,
        c: &mut Canvas,
        p: &'static Program,
        s: Progress,
        gains: [i32; 2],
        method: usize,
    ) {
        let kind = self.bench.plan.kind;
        c.panel(Rect(166, 157, 341, 415), INSET, BOX);
        job(c, kind, 178, 169, 54);
        c.fit(241, 172, 251, 4, BRIEFS[kind].title, NAVY);
        let n = p.studies.len();
        let caption = if s.step >= n {
            format!("Re-test   {}", s.step - n + 1)
        } else {
            format!("Pilot   {} of {n}", s.step + 1)
        };
        let preview = method != self.bench.method && self.hot == Some(Pilot(Propose(method)));
        if preview {
            let name = s.study(p).method_name(kind, method);
            c.fit(241, 202, 254, 1, &format!("Preview   /   {name}"), MINT);
        } else if s.step == 0 && self.g.passed(p.transfer) {
            c.fit(
                241,
                202,
                254,
                1,
                &format!("1/{n}   +1 each from {}", BRIEFS[p.transfer].title),
                MINT,
            );
        } else {
            c.text(241, 202, 1, &caption, MUTED);
        }
        for (i, &ink) in INK.iter().enumerate() {
            let y = 242 + i as i32 * 68;
            let goal = s.target[i];
            let have = s.achieved[i];
            let after = (have + gains[i]).min(goal);
            c.fit(
                184,
                y,
                170,
                3,
                &format!("{}   {}", ["A", "B"][i], p.axes[i]),
                ink,
            );
            c.right(485, y, 3, &format!("{have}  +{}  /  {goal}", gains[i]), ink);
            let w = |x: i32| (x * 302 / goal).clamp(0, 302);
            c.round(Rect(184, y + 33, 302, 11), 5, 0xd7e2ef);
            if after > 0 {
                c.round(Rect(184, y + 33, w(after), 11), 5, [0x9ec4f6, 0xc9b9f3][i]);
            }
            if have > 0 {
                c.round(Rect(184, y + 33, w(have), 11), 5, ink);
            }
        }
        c.fit(
            184,
            379,
            302,
            1,
            if preview {
                "Preview only. Click the test to select it."
            } else if s.step < p.studies.len() {
                "Current + expected gain / target    (+/- 1)"
            } else {
                "Current + gain / target"
            },
            if preview { MINT } else { MUTED },
        );
        c.rect(183, 412, 304, 1, BORDER);
        let next;
        let (label, text) = if let Some(link) = s.study(p).methods[method].follow_up {
            let follow = p.studies[s.step + 1].method_name(kind, link.method);
            next = format!(
                "{follow} will gain {} extra points in {}. {}",
                FollowUp::BONUS,
                p.axes[link.axis],
                link.reason
            );
            ("NEXT STUDY".into(), next.as_str())
        } else if let Some(last) = s.last {
            (
                format!("LAST RESULT    +{}  /  +{}", last.gains[0], last.gains[1]),
                last.study().lesson,
            )
        } else if (11..=13).contains(&kind) {
            (
                "FICTIONAL TRIAL".into(),
                "These targets belong to a fictional sponsor. Real researchers have no agreed test for this milestone.",
            )
        } else {
            (
                "BEFORE YOU SCALE".into(),
                "Use small models to compare ideas. People earn experience on the pilot. Keep fresh examples aside for the final evaluation.",
            )
        };
        c.fit(184, 429, 302, 1, &label, MINT);
        c.paragraph(Rect(184, 458, 302, 101), 2, text, NAVY);
        if s.last.is_some() {
            let over = self.hit(Rect(172, 415, 330, 149), Pilot(Notebook(s.step - 1)));
            c.right(486, 429, 1, "View log  >", if over { NAVY } else { SKY });
        }
    }

    fn live_pilot(&mut self, c: &mut Canvas, pilot: frontier_lab::development::Pilot) {
        let trial = pilot.result;
        let study = trial.study();
        c.fit(543, 166, 704, 5, study.question, NAVY);
        c.text(
            543,
            218,
            4,
            study.method_name(trial.kind, trial.method),
            SKY,
        );
        c.paragraph(
            Rect(543, 258, 702, 75),
            3,
            study.methods[trial.method].test,
            MUTED,
        );
        c.panel(Rect(539, 346, 723, 186), INSET, BOX);
        c.text(562, 373, 4, &self.g.roster(pilot.staff), NAVY);
        c.right(1239, 373, 4, &format!("{}d left", pilot.left), MINT);
        c.progress(
            Rect(562, 417, 676, 13),
            (trial.days - pilot.left) as f32 / trial.days as f32,
            MINT,
        );
        let bench = self.bench_location(pilot);
        c.fit(
            562,
            450,
            676,
            3,
            &format!(
                "{} paid     /     {bench}     /     {}",
                money(trial.fee),
                trial.helper.name()
            ),
            NAVY,
        );
        c.fit(562, 493, 676, 2, trial.helper.task_note(study.task), MUTED);
        c.paragraph(Rect(546, 557, 703, 63), 3, "Other teams can keep working. Advancing pays the usual bills and stops for decisions or the pilot result.", MUTED);
        self.button(c, Rect(544, 645, 328, 53), "Return to lab", Show(Home), BOX);
        self.button(
            c,
            Rect(888, 645, 374, 53),
            "Advance to next decision",
            Pilot(Advance),
            MINT,
        );
    }
}

fn saved(days: i32) -> String {
    match days.cmp(&0) {
        std::cmp::Ordering::Greater => format!("Tools saved {days}d."),
        std::cmp::Ordering::Less => format!("Review added {}d.", -days),
        std::cmp::Ordering::Equal => "No change in time from tools.".into(),
    }
}
