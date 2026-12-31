//! Optional silent capture for the local build. Feed full, unscaled game
//! frames to ffmpeg. A pointer is drawn since SDL's system cursor is outside
//! the software framebuffer. The shipping binary contains none of this code.
use super::*;
use std::{
    io::Write,
    process::{ChildStdin, Command, Stdio},
};

const FPS: i32 = 30;
struct Recorder {
    feed: ChildStdin,
    frame: usize,
    clock: f32,
    pixels: Vec<u8>,
    pulse: Option<(i32, i32, usize)>,
}
fn pointer(c: &mut Canvas, x: i32, y: i32) {
    // Right-handed pointer with a dark border for light backgrounds.
    let path = [
        (0, 0),
        (1, 23),
        (7, 17),
        (12, 27),
        (16, 25),
        (11, 16),
        (20, 15),
        (0, 0),
    ];
    for p in path.windows(2) {
        c.stroke(x + p[0].0, y + p[0].1, x + p[1].0, y + p[1].1, 4, NAVY);
    }
    for j in 1..22 {
        let span = if j < 16 { j * 4 / 3 } else { 23 - j };
        c.rect(x + 1, y + j, span, 1, PAPER)
    }
    c.stroke(x + 6, y + 11, x + 14, y + 25, 4, PAPER);
}
impl Recorder {
    fn next(&mut self, p: &mut Player) {
        let a = &mut p.app;
        let dt = 1. / FPS as f32;
        a.timer = (a.timer - dt).max(0.);
        a.confetti = (a.confetti - dt).max(0.);
        if a.playing() {
            self.clock += a.speed as f32 * dt;
            if self.clock >= 2. {
                a.tick();
                self.clock -= 2.;
            }
        }
        let c = &mut p.canvas;
        a.draw(c, self.frame as f32 * dt);
        let (x, y) = a.mouse;
        if let Some((cx, cy, at)) = self.pulse
            && self.frame - at < 9
        {
            let r = (self.frame - at) as i32 * 2 + 7;
            c.glass(
                Rect(cx - r, cy - r, 2 * r, 2 * r),
                r,
                0x48eddb,
                140 - (r - 7) * 8,
            )
        }
        if x >= 0 && y >= 0 {
            pointer(c, x, y)
        }
        for (rgba, pixel) in self.pixels.as_chunks_mut::<4>().0.iter_mut().zip(&c.buf) {
            rgba.copy_from_slice(&pixel.to_le_bytes());
        }
        self.feed.write_all(&self.pixels).unwrap();
        self.frame += 1;
    }
    fn hold(&mut self, p: &mut Player, seconds: f32) {
        for _ in 0..(seconds * FPS as f32).round() as usize {
            self.next(p)
        }
    }
    fn aim(&mut self, p: &mut Player, to: (i32, i32), seconds: f32) {
        let from = p.app.mouse;
        let frames = (seconds * FPS as f32).ceil() as i32;
        for i in 1..=frames {
            let t = i as f32 / frames as f32;
            let ease = t * t * (3. - 2. * t);
            let lerp = |a: i32, b: i32| a + ((b - a) as f32 * ease).round() as i32;
            p.app.mouse = (lerp(from.0, to.0), lerp(from.1, to.1));
            self.next(p);
        }
    }
    fn hover(&mut self, p: &mut Player, what: Action, seconds: f32) {
        p.app.draw(&mut p.canvas, self.frame as f32 / FPS as f32);
        let Rect(x, y, w, h) = p
            .app
            .buttons
            .iter()
            .rev()
            .find(|(_, a)| *a == what)
            .unwrap_or_else(|| {
                panic!(
                    "Missing {what:?} on {:?} at frame {}",
                    p.app.page, self.frame
                )
            })
            .0;
        self.aim(p, (x + w / 2, y + h / 2), seconds);
        assert_eq!(p.app.hot, Some(what), "Frame {}", self.frame)
    }
    fn click(&mut self, p: &mut Player, what: Action) {
        self.hover(p, what, 0.45);
        let (x, y) = p.app.mouse;
        self.pulse = Some((x, y, self.frame));
        self.hold(p, 0.10);
        assert_eq!(p.app.hot, Some(what));
        p.app.act(what);
        self.hold(p, 0.18);
    }
    fn wait_report(&mut self, p: &mut Player) {
        for _ in 0..420 {
            if p.app.page == Report {
                break;
            }
            self.next(p)
        }
        assert_eq!(p.app.page, Report);
        self.hold(p, 1.6);
    }
    fn clip(&mut self, chapter: Chapter, state: &Player) {
        let mut player = Player::new();
        let p = &mut player;
        p.app = App::new(state.app.g.clone());
        p.app.page = state.app.page;
        p.app.mouse = (882, 595);
        self.clock = 0.;
        self.pulse = None;
        eprintln!(
            "Recording {chapter:?} at {:.2}s",
            self.frame as f32 / FPS as f32
        );
        match chapter {
            Chapter::Opening => {
                self.hold(p, 1.6);
                self.click(p, Tutorial(1));
                self.hold(p, 1.6);
                self.click(p, Start);
                self.click(p, Speed(8));
                self.aim(p, (913, 564), 0.6);
                self.wait_report(p);
                self.click(p, Review(true));
                self.wait_report(p);
                self.click(p, Ship(false));
                self.aim(p, (873, 533), 0.6);
                self.hold(p, 1.35);
                self.click(p, Show(Guide));
                self.hold(p, 1.2);
                self.click(p, Learn);
                self.click(p, Threshold(10));
                self.hold(p, 1.2);
            }
            Chapter::FirstTeam => {
                self.click(p, Show(Team));
                self.hold(p, 0.8);
                self.click(p, Show(Member(0)));
                self.hover(p, Class(0, 1), 0.6);
                self.hold(p, 1.25);
                self.click(p, Show(Team));
                self.click(p, Show(Applicants(1)));
                self.hold(p, 1.3);
                self.click(p, Hire(1));
                self.hold(p, 0.7);
                self.click(p, Show(Home));
                self.hold(p, 1.);
                self.click(p, Show(Compute));
                self.hold(p, 1.1);
                self.click(p, Show(Cards(0)));
                self.hover(p, FitCard(1), 0.5);
                self.hold(p, 1.2);
                self.click(p, FitCard(1));
                self.hold(p, 1.15);
                self.click(p, Show(Home));
                self.hold(p, 1.2);
                self.click(p, Show(Projects));
                self.click(p, Show(Roadmap));
                self.aim(p, (865, 635), 0.65);
                self.hold(p, 2.1);
            }
            Chapter::Voice => {
                while let Some(t) = p.app.g.requires(14) {
                    p.research(t)
                }
                p.click(Show(Projects));
                if p.app.chapter != 1 {
                    p.click(Browse(1))
                }
                p.click(Select(14));
                self.hold(p, 1.5);
                self.click(p, Show(Demo));
                self.aim(p, (1218, 714), 0.65);
                self.hold(p, 3.8);
                self.click(p, DemoView(true));
                self.aim(p, (1109, 185), 0.65);
                self.hold(p, 2.35);
                self.click(p, Show(Projects));
                self.click(p, Show(Training));
                self.hold(p, 1.35);
                self.click(p, Method(1));
                self.hold(p, 1.2);
            }
            Chapter::Development => {
                use ui::{development::Command as Test, origins::Command as History};
                p.brief(4);
                self.hold(p, 1.);
                self.click(p, Pilot(Test::Open(4)));
                self.hold(p, 1.6);
                let method = crate::tests::pilots::choose(&p.app.g, 4, p.app.g.pilot_team(4), 0);
                self.click(p, Pilot(Test::Propose(method)));
                self.click(p, Pilot(Test::Launch));
                self.aim(p, (912, 475), 0.45);
                self.hold(p, 1.);
                while p.app.g.development.active.is_some() {
                    p.day();
                }
                self.hold(p, 1.35);
                self.click(p, Era(History::Project(4)));
                self.hold(p, 1.55);
                self.click(p, Era(History::Try));
                self.hold(p, 0.8);
                self.click(p, Era(History::Choose(2)));
                self.hold(p, 0.75);
                self.click(p, Era(History::Choose(1)));
                self.hold(p, 1.6);
            }
            Chapter::Studio => {
                self.hold(p, 1.7);
                self.click(p, Show(Projects));
                self.click(p, Show(Library(p.app.chapter)));
                if p.app.chapter != 1 {
                    self.click(p, Show(Library(1)))
                }
                self.hold(p, 1.1);
                self.click(p, Show(Share(Some(5))));
                self.hold(p, 1.8);
                self.click(p, OpenArchive(5));
                self.hold(p, 0.85);
            }
            Chapter::Teamwork => {
                let researcher = 3;
                let bit = 1 << p.app.g.team[researcher].name;
                let topic = (0..15)
                    .find(|&id| {
                        p.app.g.paper_lock(id, bit).is_none() && p.app.g.read_lock(id).is_some()
                    })
                    .unwrap();
                p.click(Show(Research));
                self.hold(p, 1.45);
                self.click(p, Show(Paper(topic)));
                self.hold(p, 1.);
                self.click(p, PaperStaff(researcher));
                self.hold(p, 1.35);
                self.click(p, Study(topic));
                // Leave the researcher on the paper. One team revisits the
                // filter, while the others prepare a fresh forecast.
                p.click(Show(Projects));
                if p.app.chapter != 0 {
                    p.click(Browse(0));
                }
                p.click(Select(0));
                self.click(p, Show(Crew(None)));
                let small = p
                    .app
                    .g
                    .smallest_team(p.app.plan, p.app.g.idle_staff())
                    .unwrap();
                self.click(p, ChooseTeam(small));
                self.hold(p, 1.2);
                self.click(p, UseTeam);
                self.click(p, Start);
                p.click(Show(Projects));
                p.click(Show(Projects));
                if p.app.chapter != 0 {
                    p.click(Browse(0));
                }
                p.click(Select(1));
                self.click(p, Start);
                self.aim(p, (877, 604), 0.6);
                self.hold(p, 1.);
                self.click(p, Show(Projects));
                assert_eq!(p.app.g.jobs().count(), 2);
                self.hold(p, 2.3);
            }
            Chapter::Tools => {
                use frontier_lab::development::Assistant;
                use ui::development::Command as Test;
                p.brief(11);
                p.click(Select(10));
                self.hold(p, 0.85);
                self.click(p, Show(Demo));
                self.aim(p, (1220, 720), 0.6);
                self.hold(p, 6.55);
                self.click(p, Show(Projects));
                self.click(p, Select(11));
                self.click(p, Pilot(Test::Open(11)));
                self.hold(p, 1.65);
                self.click(p, Show(Assistants));
                self.hold(p, 1.7);
                self.click(p, Pilot(Test::Use(Assistant::Agent)));
                self.hold(p, 1.15);
                self.click(p, Show(Experiments));
                self.hover(p, Pilot(Test::Propose(2)), 0.7);
                self.hold(p, 1.45);
            }
            Chapter::Trial => {
                p.prepare(13);
                self.hold(p, 1.6);
                self.click(p, Show(Memory));
                self.hold(p, 2.);
                self.click(p, Show(Projects));
                self.click(p, Start);
                self.click(p, Speed(8));
                self.aim(p, (872, 576), 0.8);
                self.hold(p, 1.6);
                if p.app.page == Home {
                    self.click(p, Speed(0));
                    self.click(p, Room(true));
                    self.aim(p, (807, 647), 0.55);
                    self.hold(p, 2.25);
                    self.click(p, Room(false));
                    self.click(p, Speed(8));
                }
                if p.app.page == Incident {
                    self.hold(p, 1.55);
                    self.click(p, Resolve(true));
                    self.hold(p, 0.6);
                }
                // Cut from model fitting to the real council review in this
                // run. The intervening days use the same decisions as the test.
                for _ in 0..250 {
                    if p.app.playing() {
                        p.day();
                    } else if p.app.g.run.as_ref().is_some_and(|r| r.post_review) {
                        p.click(Distill(false));
                    } else {
                        break;
                    }
                }
                assert!(p.app.g.run.as_ref().is_some_and(|r| r.decision));
                p.app.mouse = (1118, 185);
                self.hold(p, 2.4);
                self.click(p, ExplainApproval);
                self.hold(p, 1.55);
                self.click(p, Review(true));
                self.hold(p, 1.15);
            }
            Chapter::Finale => {
                p.app.confetti = state.app.confetti;
                self.hold(p, 2.15);
                self.click(p, Show(Home));
                self.hold(p, 1.8);
            }
            Chapter::Services => {
                let kind = p.app.g.challenge().0;
                let slot = p.app.g.apis.iter().position(|a| a.kind == kind).unwrap();
                if p.app.page != Home {
                    p.click(Show(Home));
                }
                self.click(p, Speed(1));
                self.click(p, Room(true));
                self.aim(p, (807, 647), 0.55);
                self.hold(p, 2.4);
                self.click(p, Room(false));
                self.click(p, Speed(0));
                p.click(Show(Research));
                p.click(Show(InferenceTech));
                self.hold(p, 1.6);
                self.click(p, Show(Serving));
                self.hold(p, 1.3);
                self.click(p, Show(Inference(slot)));
                self.hover(p, Optimization(slot, 1), 0.5);
                self.hold(p, 1.9);
                self.click(p, Show(TestSetup(slot)));
                self.hold(p, 0.6);
                for tech in [1, 0, 2, 5] {
                    self.click(p, TrialSwitch(tech));
                    self.hold(p, 0.37);
                }
                self.aim(p, (995, 303), 0.6);
                self.hold(p, 1.8);
                self.click(p, TrialApply);
                self.hold(p, 0.85);
                self.click(p, Show(Benchmarks(kind)));
                self.hold(p, 2.);
                self.click(p, Show(Serving));
                self.click(p, Show(Home));
                self.aim(p, (850, 604), 0.5);
                self.hold(p, 1.75);
            }
        }
    }
}
#[test]
#[ignore = "Set FRONTIER_RECORD to an MP4 path. Requires ffmpeg with libx264."]
fn record() {
    let Some(path) = std::env::var_os("FRONTIER_RECORD") else {
        return;
    };
    let mut child = Command::new("ffmpeg")
        .args([
            "-v",
            "error",
            "-nostdin",
            "-y",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "bgr0",
            "-s",
            &format!("{W}x{H}"),
            "-r",
            &FPS.to_string(),
            "-i",
            "pipe:0",
            "-an",
            "-c:v",
            "libx264",
            "-crf",
            "16",
            "-preset",
            "fast",
            "-threads",
            "5",
            "-pix_fmt",
            "yuv420p",
            "-movflags",
            "+faststart",
        ])
        .arg(path)
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    let mut r = Recorder {
        feed: child.stdin.take().unwrap(),
        frame: 0,
        clock: 0.,
        pixels: vec![0; (4 * W * H) as usize],
        pulse: None,
    };
    play_campaign(|s, p| r.clip(s, p));
    drop(r);
    assert!(child.wait().unwrap().success());
}
