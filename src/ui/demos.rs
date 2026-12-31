//! An eight-second animated example per brief. Model lab has its own clock.
//! Pausing it or dragging through a demo never advances a business day.
use super::*;
mod applied;
mod architecture;
mod frontier;
mod perception;
const INK: Color = 0x12263f;
const SEA: Color = 0x57ebcf;
const BLUE: Color = 0x71bbff;
const VIOLET: Color = 0xc4a4ff;
const AMBER: Color = 0xffcf75;
const SOFT: Color = 0xa7c1db;

type Point = (i32, i32);

fn smoothstep(t: f32) -> f32 {
    let a = t.clamp(0., 1.);
    a * a * (3. - 2. * a)
}

fn ease(start: f32, end: f32, t: f32) -> f32 {
    smoothstep((t - start) / (end - start))
}

fn lerp(a: i32, b: i32, p: f32) -> i32 {
    a + ((b - a) as f32 * p).round() as i32
}

fn shade(a: Color, b: Color, p: f32) -> Color {
    mix(a, b, (p.clamp(0., 1.) * 256.) as i32)
}

/// Fill the horizontal span of each row of a convex shape.
fn polygon(c: &mut Canvas, points: &[Point], color: Color) {
    let first = points.iter().map(|p| p.1).min().unwrap();
    let last = points.iter().map(|p| p.1).max().unwrap();
    for y in first..last {
        let (mut l, mut r) = (i32::MAX, i32::MIN);
        for (&(x0, y0), &(x1, y1)) in points.iter().zip(points.iter().cycle().skip(1)) {
            if (y0 > y) != (y1 > y) {
                let x = x0 + (y - y0) * (x1 - x0) / (y1 - y0);
                l = l.min(x);
                r = r.max(x);
            }
        }
        if l <= r {
            c.rect(l, y, r - l + 1, 1, color);
        }
    }
}

/// Fade the result back to the opening frame instead of reversing time.
/// Reuse a single scratch surface during the dissolve, independent of the
/// business clock. Only the inner rectangle of the movie changes.
fn loop_frame<T>(c: &mut Canvas, t: f32, draw: impl Fn(&mut Canvas, f32) -> T) -> T {
    let t = t.rem_euclid(1.);
    let result = draw(c, t);
    if t > 0.91 {
        thread_local! {
            static FIRST:std::cell::RefCell<Canvas>=std::cell::RefCell::new(Canvas::new(W,H));
        }
        FIRST.with_borrow_mut(|first| {
            #[cfg(test)]
            first.labels.clear();
            first.rect(202, 250, 1036, 324, INK);
            draw(first, 0.);
            let f = ((t - 0.91) / 0.09).clamp(0., 1.);
            let opacity = (256. * f * f * (3. - 2. * f)).round() as i32;
            for y in 250..574 {
                let start = (y * c.w + 202) as usize;
                let at = (y * first.w + 202) as usize;
                let row = &mut c.buf[start..start + 1036];
                for (pixel, initial) in row.iter_mut().zip(&first.buf[at..at + 1036]) {
                    *pixel = mix(*pixel, *initial, opacity);
                }
            }
        })
    }
    result
}

#[derive(Default)]
pub(super) struct Player {
    pub(super) architecture: bool,
    pub(super) paused: bool,
    time: f32,
    initialized: bool,
    last: Option<f32>,
}
impl Player {
    pub(super) fn resume_clock(&mut self) {
        // A visit to the Academy or the hardware estimate can last minutes.
        // Continue the film from the frame the player actually left.
        self.last = None;
    }
    pub(super) fn toggle(&mut self) {
        self.paused = !self.paused;
        self.last = None;
    }
    pub(super) fn seek(&mut self, percent: u8) {
        self.time = (percent as f32 / 100.).min(0.995);
        self.paused = true;
        self.last = None;
    }
    fn sample(&mut self, t: f32, still: bool) -> f32 {
        if !self.initialized && still && !self.paused {
            self.seek(87)
        }
        self.initialized = true;
        if !self.paused {
            if let Some(last) = self.last {
                self.time = (self.time + (t - last).max(0.) / 8.).rem_euclid(1.)
            }
            self.last = Some(t);
        }
        self.time
    }
}

pub(super) const PREVIEW: Rect = Rect(1092, 150, 176, 84);
pub(super) const FILM: Rect = Rect(188, 236, 1064, 464);
const TRACK: Rect = Rect(368, 663, 609, 44);
fn seek_percent(x: i32) -> u8 {
    ((x - TRACK.0) * 100 / TRACK.2).clamp(0, 99) as u8
}
impl App {
    pub(super) fn inspected_plan(&self) -> Plan {
        Plan {
            arch: self.preview_arch.unwrap_or(self.plan.arch),
            ..self.plan
        }
    }

    pub(super) fn can_use_design(&self) -> bool {
        self.preview_arch.is_some() && !self.g.jobs().any(|r| r.plan.kind == self.plan.kind)
    }

    pub(crate) fn scrub_to(&mut self, x: i32) {
        if self.page == Demo {
            self.video.seek(seek_percent(x));
        }
    }
    pub(super) fn demo_preview(&self, c: &mut Canvas, r: Rect, kind: usize, t: f32) {
        let Rect(x, y, w, h) = r;
        let over = r.has(self.mouse);
        let color = [BLUE, SEA, VIOLET, AMBER][kind % 4];
        c.round(r, 14, if over { 0x213e64 } else { INK });
        for i in 0..12 {
            let f = 0.5 + 0.5 * (t * 3.2 + i as f32 * 1.2 + kind as f32).cos();
            let height = 9 + (f * 38.) as i32;
            c.round(
                Rect(x + 73 + i * 8, y + (h - height) / 2, 4, height),
                2,
                mix(INK, color, 75 + (f * 70.) as i32),
            );
        }
        job(c, kind, x + 1, y + 4, h - 8);
        let (cx, cy) = (x + w - 55, y + h / 2);
        c.oval(cx, cy, 24, 24, 0x173051);
        c.oval(cx, cy, 20, 20, if over { SEA } else { PAPER });
        for i in 0..15 {
            let k = ((15 - i) * 2) / 3;
            c.rect(cx - 5 + i, cy - k, 1, 2 * k + 1, INK);
        }
    }
    pub(super) fn demo(&mut self, c: &mut Canvas, t: f32) {
        let p = self.inspected_plan();
        let kind = p.kind;
        let diag = self.video.architecture;
        let lens = if diag { "Architecture" } else { "Example" };
        self.button(
            c,
            Rect(400, 78, 143, 40),
            "What it does",
            DemoView(false),
            if diag { BOX } else { SKY },
        );
        self.button(
            c,
            Rect(555, 78, 147, 40),
            "Architecture",
            DemoView(true),
            if diag { LILAC } else { BOX },
        );
        if self.can_use_design() {
            self.button(
                c,
                Rect(714, 78, 164, 40),
                "Use this design",
                UseDesign,
                MINT,
            );
        } else if self.preview_arch.is_some() {
            c.center(796, 88, 2, "Preview only", MUTED);
        }
        job(c, kind, 182, 150, 71);
        c.fit(264, 154, 470, 5, BRIEFS[kind].title, NAVY);
        c.fit(
            264,
            187,
            403,
            2,
            &format!(
                "{}   /   {lens}   /   {}",
                BRIEFS[kind].family,
                p.design().name
            ),
            MUTED,
        );
        let (label, action) = self.practice_link(kind);
        self.button(c, Rect(681, 164, 178, 40), label, action, BOX);
        if p.architectures().len() > 1 {
            self.button(
                c,
                Rect(870, 164, 179, 40),
                "Next design   >",
                Architecture((p.arch + 1) % p.architectures().len()),
                BOX,
            );
        }
        self.button(
            c,
            Rect(1060, 164, 190, 40),
            "Model size    >",
            Show(Memory),
            BOX,
        );
        self.hit(TRACK, DemoSeek(seek_percent(self.mouse.0)));
        self.film(c, t);
        self.button(
            c,
            Rect(190, 662, 150, 43),
            if self.video.paused { "Play" } else { "Pause" },
            DemoPause,
            SKY,
        );
        self.button(
            c,
            Rect(1066, 662, 184, 43),
            if self.preview_arch.is_some() {
                "Discard preview"
            } else {
                "Back to plan"
            },
            Show(Projects),
            if self.preview_arch.is_some() {
                BOX
            } else {
                MINT
            },
        );
    }
    pub(super) fn film(&mut self, c: &mut Canvas, t: f32) {
        let p = self.inspected_plan();
        let kind = p.kind;
        let diag = self.video.architecture;
        let position = self.video.sample(t, self.reduced_motion);
        // Hold the finished result instead of the automatic loop dissolve.
        let progress = if self.video.paused {
            position.min(0.91)
        } else {
            position
        };
        // Reset the entire antialiased perimeter, caption and time readout.
        c.rect(188, 236, 1064, 420, PANEL);
        c.rect(355, 665, 709, 35, PANEL);
        c.round(Rect(190, 238, 1060, 348), 18, INK);
        let caption = if diag {
            loop_frame(c, progress, |c, t| architecture::render(c, p, t))
        } else {
            match kind {
                2 | 3 | 6 | 14 | 15 | 17 => {
                    perception::render(c, kind, p.arch, progress);
                    match kind {
                        2 => {
                            "A region can look normal overall and still contain a tiny defect. Check which examples the inspector misses."
                        }
                        3 => {
                            "A speech recognizer turns sound into text. Word boundaries and timing are estimated from the audio."
                        }
                        6 => {
                            "A language model describes the image using visual features. A fluent caption can still invent a detail."
                        }
                        14 => {
                            "Speech synthesis predicts sounds and timing from text. The same spelling can need two different pronunciations."
                        }
                        15 => {
                            "Optical character recognition reads the print. Matching nearby text and positions turns a receipt into a record."
                        }
                        _ => {
                            "Starting from noise, a diffusion model uses the prompt to guide repeated refinements. Check the final details."
                        }
                    }
                }
                7 | 9..=13 => loop_frame(c, progress, |c, t| frontier::render(c, p, t)),
                _ => {
                    applied::render(c, kind, p.arch, progress);
                    if kind == 16 && p.arch == 2 {
                        "The first pass finds similar vectors. A second model reads each question and article together. Changing a known passcode differs from resetting a lost one."
                    } else {
                        applied::insight(kind)
                    }
                }
            }
        };
        c.paragraph(Rect(191, 601, 1055, 53), 3, caption, NAVY);
        let hovering = TRACK.has(self.mouse);
        c.progress(Rect(368, 681, 609, 8), position, SKY);
        c.oval(368 + (position * 609.) as i32, 685, 9, 9, SKY);
        if hovering {
            c.oval(self.mouse.0, 685, 6, 6, LILAC);
        }
        c.fit(991, 674, 72, 1, &format!("{:.1} s", position * 8.), MUTED);
    }
}

#[cfg(test)]
mod tests;
