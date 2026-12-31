use crate::{draw::*, scene};
use Page::*;
use frontier_lab::{catalog::*, sim::*};
mod actions;
mod benchmarks;
mod books;
mod build;
mod calendar;
mod contract_help;
mod hud;
mod inference;
mod navigation;
mod papers;
mod projects;
mod report;
mod reputation;
mod roadmap;
mod serving;
mod staff;
mod strategy;
mod tutorial;
mod work;
use crate::art;
use frontier_lab::fitout::FACILITIES;
use frontier_lab::layout::Zone;
use scene::Prop;
mod academy;
mod demos;
pub(crate) mod development;
mod infrastructure;
mod layout;
mod marketplace;
mod memory;
pub(crate) mod origins;
mod panels;
mod profile;
#[derive(PartialEq, Eq, Copy, Clone, Debug)]
pub enum Page {
    Home,
    Profile,
    Trophies,
    Challenges,
    Saves,
    Build,
    Arrange,
    Help,
    Sell(usize),
    Withdraw,
    Projects,
    Training,
    ComparePlans,
    Experiments,
    Assistants,
    Origins,
    Demo,
    Memory,
    ApiMemory(usize),
    Team,
    Member(usize),
    Applicants(usize),
    PayReview,
    Offer(usize),
    Compute,
    Cards(usize),
    SellCard(usize, usize),
    Power,
    Research,
    Roadmap,
    Paper(usize),
    StopPaper(usize),
    Work,
    Crew(Option<usize>),
    Serving,
    Benchmarks(usize),
    Inference(usize),
    TestSetup(usize),
    InferenceTech,
    SideProjects,
    Contract,
    Library(usize),
    Share(Option<usize>),
    Ledger,
    Reputation,
    Guide,
    History(usize),
    Menu,
    Reset,
    Report,
    Incident,
    Broke,
    Victory,
    Retire(usize),
    Fire(usize),
}
pub const TABS: [Page; 8] = [
    Projects, Team, Compute, Research, Serving, Ledger, Guide, Build,
];
const LABELS: [&str; 8] = [
    "Projects", "Team", "Compute", "Research", "Serving", "Finances", "Academy", "Build",
];
const COLORS: [u32; 8] = [MINT, GOLD, SKY, LILAC, SKY, GOLD, LILAC, MINT];
const ICONS: [usize; 8] = [0, 1, 2, 3, 4, 5, 6, 8];
fn icon(c: &mut Canvas, i: usize, x: i32, y: i32, w: i32) {
    art::paint(c, &format!("icon{i}"), x, y, w)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Show(Page),
    Pilot(development::Command),
    Era(origins::Command),
    Rename,
    Founder(usize),
    Emblem(usize),
    ApplyProfile,
    Lab(usize, crate::save::slots::Choice),
    Lights,
    Exhibit(Option<usize>),
    Speed(i32),
    AwaitStaff,
    AwaitSettlement,
    Select(usize),
    Repeat(usize),
    PreviewPlan(Plan),
    ExplainApproval,
    Focus(Prop),
    Area(Zone),
    Pad(usize),
    Rotate,
    RestorePlan,
    Browse(usize),
    Architecture(usize),
    UseDesign,
    Method(usize),
    Tutorial(u8),
    Publish,
    ShareRun,
    Install(usize),
    Remove(usize),
    ChoosePlan(bool, bool),
    Data(bool),
    Deep(bool),
    Distill(bool),
    Start,
    Review(bool),
    Ship(bool),
    Audit,
    Hire(usize),
    Recruit(usize, usize),
    Teach(usize),
    Class(usize, usize),
    Visit(frontier_lab::careers::Visit),
    Settle(usize, bool),
    Sponsor(usize),
    KeepAll,
    Dismiss(usize),
    Move,
    Slot(usize),
    Bay(usize),
    FitCard(usize),
    Rehouse,
    RemoveCard(usize, usize),
    Room(bool),
    UpgradeFeed,
    DemoView(bool),
    DemoPause,
    DemoSeek(u8),
    PreviewTiming,
    Buy(usize),
    Lease(usize),
    Explore(crate::lesson::Experiment),
    Study(usize),
    MapNode(usize),
    PinGoal(usize),
    PaperStaff(usize),
    PublishPaper(usize),
    CancelPaper(usize),
    ReadPaper(usize),
    WaitPaper(usize),
    Inspect(usize),
    TogglePerson(usize),
    ChooseTeam(frontier_lab::work::Staff),
    UseTeam,
    Assign(usize, usize),
    CancelProject,
    OpenArchive(usize),
    Priority,
    Compact(usize),
    Optimization(usize, usize),
    TrialSwitch(usize),
    TrialPrice,
    TrialPrecision,
    TrialUndo,
    TrialApply,
    Price(usize),
    Drop(usize),
    Loan,
    Resolve(bool),
    Restart,
    Sound,
    Motion,
    Save,
    Quit,
    Screen,
    Learn,
    Rewind,
    Threshold(i32),
}
use Action::*;
pub struct App {
    pub g: Game,
    pub files: crate::save::slots::Slots,
    profile: profile::Edit,
    pub stage: scene::Scene,
    pub area: Zone,
    pub selected: Option<usize>,
    pub speed: i32,
    pub page: Page,
    pub plan: Plan,
    pub slot: usize,
    pub bay: usize,
    pub room: bool,
    pub pending_pad: Option<usize>,
    video: demos::Player,
    // Browsing designs in Model lab and memory never edits the board.
    preview_arch: Option<usize>,
    pub memory_back: Page,
    // Keep the inspected model handy while shopping for hardware.
    shop_back: Option<Page>,
    guide_back: Page,
    dimmed_lab: Option<(Page, Vec<Color>)>,
    trials: Vec<inference::Trial>,
    trial_back: Page,
    // Keep a plan through shop and service visits without committing anybody.
    parked_staff: Option<frontier_lab::work::Staff>,
    pub draft: bool,
    // Detailed trial outcome hints are opt-in. A new decision starts fresh.
    explain_approval: bool,
    pub paper_crew: frontier_lab::work::Staff,
    // A review, incident or pay decision can hide a same-day draft.
    pause_for_draft: bool,
    pub map_node: usize,
    pub squad: frontier_lab::work::Staff,
    pub chapter: usize,
    bench: development::Bench,
    chronicle: origins::Chronicle,
    pub confetti: f32,
    pub highlight: Option<Prop>,
    #[cfg(test)]
    pub buttons: Vec<(Rect, Action)>,
    pub mouse: (i32, i32),
    pub hot: Option<Action>,
    pub toast: String,
    pub timer: f32,
    pub save: bool,
    pub quit: bool,
    pub sound: bool,
    pub screen: bool,
    pub reduced_motion: bool,
    pub sfx: u8,
    pub lesson: crate::lesson::Lesson,
    voice_ms: Option<f32>,
}
const CHAPTERS: [&str; 3] = ["Basics", "Applied", "Frontier"];
const PAGE_SIZE: usize = 6;
fn chapter(i: usize) -> usize {
    ORDER.iter().position(|&j| i == j).unwrap_or(0) / PAGE_SIZE
}
fn job(c: &mut Canvas, i: usize, x: i32, y: i32, size: i32) {
    art::paint(c, &format!("job{i}"), x, y, size)
}
fn chevron(c: &mut Canvas, x: i32, y: i32, color: Color) {
    c.stroke(x - 4, y - 5, x + 1, y, 2, color);
    c.stroke(x + 1, y, x - 4, y + 5, 2, color);
}

fn money(v: i32) -> String {
    let n = v.unsigned_abs();
    let s = if n < 1000 {
        n.to_string()
    } else if n < 1_000_000 {
        format!("{},{:03}", n / 1000, n % 1000)
    } else {
        format!("{:.2}M", n as f64 / 1e6)
    };
    format!("{}${s}", if v < 0 { "-" } else { "" })
}
fn delta(v: i32) -> String {
    format!("{}{}", if v > 0 { "+" } else { "" }, money(v))
}
impl App {
    pub fn new(g: Game) -> Self {
        let mut a = Self {
            pause_for_draft: g.papers.ready.contains(&g.day),
            g,
            files: Default::default(),
            profile: Default::default(),
            stage: Default::default(),
            area: Zone::Desks,
            selected: None,
            speed: 0,
            page: Home,
            plan: Plan {
                curated: true,
                ..Default::default()
            },
            slot: 0,
            bay: 0,
            room: false,
            pending_pad: None,
            video: Default::default(),
            preview_arch: None,
            memory_back: Projects,
            shop_back: None,
            guide_back: Home,
            dimmed_lab: None,
            trials: Vec::new(),
            trial_back: Home,
            parked_staff: None,
            draft: false,
            explain_approval: false,
            paper_crew: 0,
            map_node: 0,
            squad: 0,
            chapter: 0,
            bench: Default::default(),
            chronicle: Default::default(),
            confetti: 0.,
            highlight: None,
            #[cfg(test)]
            buttons: Vec::new(),
            mouse: (-1, -1),
            hot: None,
            toast: String::new(),
            timer: 0.,
            save: false,
            quit: false,
            sound: true,
            screen: true,
            reduced_motion: false,
            sfx: 0,
            lesson: Default::default(),
            voice_ms: None,
        };
        a.g.recognize();
        a.open(Home);
        a
    }
    pub fn tell(&mut self, s: impl Into<String>) {
        self.toast = s.into();
        self.timer = 3.5
    }
    pub fn animating(&self) -> bool {
        if self.page == Demo {
            return !self.video.paused;
        }
        if self.reduced_motion {
            return false;
        }
        match self.page {
            Projects => true,
            Arrange => self.selected.is_some(),
            Home => {
                self.stage.turning
                    || (self.g.tutorial <= 1
                        && self.g.run.is_none()
                        && self.g.papers.active.is_empty()
                        && self.g.next_draft().is_none()
                        && self.g.development.active.is_none()
                        && self.g.idle_staff() > 0)
                    || self.playing()
                        && (!self.room
                            || (self.g.fitting() || self.g.served() != 0)
                                && self.g.rack_demand() > 0)
            }
            _ => false,
        }
    }

    /// A paused tour and a floor selection move in whole pixels. Skip
    /// both the room redraw and texture upload until the next visible step.
    pub fn motion_due(&self, previous: f32, t: f32) -> bool {
        self.animating()
            && (self.stage.turning
                || self.stage.cheer > 0.
                || match self.page {
                    Home => self.playing() || tutorial::offset(previous) != tutorial::offset(t),
                    Arrange => layout::pulse(previous) != layout::pulse(t),
                    _ => true,
                })
    }

    /// Advance visual effects independent of the business clock. Static
    /// notifications need a fresh frame only when they disappear.
    pub fn effects(&mut self, dt: f32) -> bool {
        let preview = self.voice_ms.is_some();
        if let Some(ms) = self.voice_ms {
            let next = ms + 1000. * dt;
            self.voice_ms = (next < self.lesson.voice.duration() as f32).then_some(next);
        }
        let toast = self.timer > 0.;
        let particles =
            self.confetti > 0. && !self.reduced_motion && matches!(self.page, Home | Victory);
        self.timer = (self.timer - dt).max(0.);
        self.confetti = (self.confetti - dt).max(0.);
        toast && self.timer == 0. || particles || preview
    }

    /// On frames with no input or simulation changes the whole project board
    /// stays fixed except for the preview. Preserve the existing hit targets.
    pub fn draw_motion(&mut self, c: &mut Canvas, t: f32) -> Option<Rect> {
        match self.page {
            Projects => {
                let Rect(x, y, w, h) = demos::PREVIEW;
                c.rect(x, y, w, h, PANEL);
                self.demo_preview(c, demos::PREVIEW, self.plan.kind, t);
                Some(demos::PREVIEW)
            }
            Demo => {
                #[cfg(test)]
                c.labels.clear();
                self.film(c, t);
                Some(demos::FILM)
            }
            _ => {
                self.draw(c, t);
                None
            }
        }
    }
    pub fn playing(&self) -> bool {
        self.page == Home && !self.g.paused() && self.speed > 0
    }
    pub fn draw(&mut self, c: &mut Canvas, t: f32) {
        let t = if self.reduced_motion && self.page != Demo {
            0.
        } else {
            t
        };
        self.hot = None;
        #[cfg(test)]
        self.buttons.clear();
        #[cfg(test)]
        c.labels.clear();
        let modal = !matches!(self.page, Home | Arrange);
        // A modal freezes the office. Reuse it while only the foreground
        // changes, and invalidate on actions that can alter the lab or HUD.
        if modal
            && let Some((page, pixels)) = &self.dimmed_lab
            && *page == self.page
        {
            c.buf.copy_from_slice(pixels);
        } else {
            self.dimmed_lab = None;
            self.stage.planning = self.page == Arrange;
            self.stage.server_room = self.g.office > 0
                && if self.stage.planning {
                    self.area == Zone::Racks
                } else {
                    self.room
                };
            self.stage.frozen = !self.playing() || self.reduced_motion;
            self.stage.cheer = if self.reduced_motion {
                0.
            } else {
                self.confetti
            };
            let over = self.stage.draw(
                c,
                &self.g,
                t,
                self.g.run.is_some() && self.playing(),
                if self.page == Home {
                    self.mouse
                } else {
                    (-100, -100)
                },
            );
            if let Some((prop, r)) = over {
                self.hit(r, Focus(prop));
                self.tooltip(c, prop, r);
            }
            if self.page == Arrange {
                self.arrange(c, t)
            } else {
                let mouse = self.mouse;
                if modal {
                    self.mouse = (-100, -100);
                }
                self.hud(c, t);
                self.mouse = mouse;
            }
            if modal {
                self.hot = None;
                #[cfg(test)]
                self.buttons.clear();
                #[cfg(test)]
                c.labels.clear();
                c.tint(Rect(0, 0, W, H), 0x0d1f3c, 156);
                self.dimmed_lab = Some((self.page, c.buf.clone()));
            }
        }
        if modal {
            self.modal(c, t);
        }
        if !self.reduced_motion && self.confetti > 0. && matches!(self.page, Home | Victory) {
            self.celebrate(c);
        }
        if self.timer > 0. {
            let w = (width(2, &self.toast) + 50).min(W - 32);
            let (x, y) = if matches!(self.page, Home | Arrange) {
                (23, 652)
            } else {
                ((W - w) / 2, 751)
            };
            c.glass(Rect(x, y, w, 43), 18, NAVY, 246);
            c.oval(x + 18, y + 21, 4, 4, 0x56e4be);
            c.fit(x + 31, y + 11, w - 44, 2, &self.toast, PAPER);
        } else if self.page != Home {
            self.tour_hint(c);
        }
    }
    fn hit(&mut self, r: Rect, a: Action) -> bool {
        #[cfg(test)]
        self.buttons.push((r, a));
        let over = r.has(self.mouse);
        if over {
            self.hot = Some(a)
        }
        over
    }
    fn button(&mut self, c: &mut Canvas, r: Rect, label: &str, a: Action, accent: u32) {
        let over = self.hit(r, a);
        let pale = matches!(accent, BOX | PANEL | INSET | PAPER);
        let fill = if over {
            mix(
                accent,
                if pale { SKY } else { PAPER },
                if pale { 38 } else { 22 },
            )
        } else {
            accent
        };
        let ink = if pale { NAVY } else { PAPER };
        let Rect(x, y, w, h) = r;
        let radius = if h >= 44 { 14 } else { 10 };
        let bottom = if pale {
            if over { mix(SKY, PANEL, 90) } else { 0xc8d6e6 }
        } else {
            mix(accent, 0x09213e, 100)
        };
        let depth = if h < 36 {
            1
        } else if over {
            4
        } else {
            3
        };
        c.round(Rect(x, y + depth, w, h), radius, bottom);
        c.round(r, radius, fill);
        c.glass(Rect(x + radius / 2, y + 1, w - radius, 1), 0, PAPER, 45);
        let mut f = if h >= 44 { 4 } else { 2 };
        while f > 0 && width(f, label) > w - 14 {
            f -= 1
        }
        c.center(x + w / 2, y + (h - SIZES[f]) / 2 - 2, f, label, ink);
    }
    fn menu_button(&mut self, c: &mut Canvas, x: i32, y: i32) {
        self.button(c, Rect(x, y, 43, 39), "", Show(Menu), BOX);
        for k in 0..3 {
            let line = y + 13 + k * 6;
            c.stroke(x + 13, line, x + 30, line, 2, NAVY)
        }
    }
    fn close(&mut self, c: &mut Canvas, r: Rect, a: Action) {
        self.button(c, r, "", a, BOX);
        let (x, y) = (r.0 + r.2 / 2, r.1 + r.3 / 2);
        c.stroke(x - 6, y - 6, x + 6, y + 6, 3, NAVY);
        c.stroke(x - 6, y + 6, x + 6, y - 6, 3, NAVY);
    }
    fn celebrate(&self, c: &mut Canvas) {
        let t = 3. - self.confetti;
        // Two short bursts from the edges of the miniature.
        for n in 0..86 {
            let age = t - ((n * 17) % 11) as f32 / 48.;
            if age <= 0. {
                continue;
            }
            let side = if n % 2 == 0 { 1. } else { -1. };
            let x = if side > 0. {
                90.
            } else {
                if self.page == Victory { 1350. } else { 950. }
            };
            let x = (x + side * (100. + (n * 127 % 410) as f32) * age) as i32;
            let y = (636. - age * (640. + (n * 97 % 620) as f32) + 660. * age * age) as i32;
            if !(80..695).contains(&y) {
                continue;
            }
            let phase = age * 9.3 + n as f32;
            c.stroke(
                x,
                y,
                x + (phase.sin() * 7.) as i32,
                y + (phase.cos() * 7.) as i32,
                5,
                [0xffba39, 0x18c79f, 0xff6563, 0x538efa, 0xb681ff][n % 5],
            )
        }
    }
}
