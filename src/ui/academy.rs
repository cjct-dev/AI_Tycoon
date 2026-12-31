//! Optional experiments and short field notes. Every topic can be explored
//! ahead of the campaign, while the left rail tracks what the lab has seen.
use super::*;
use crate::lesson::{Experiment as E, PAGE_SIZE, TOPICS, Topic};

mod chapters;
mod classification;
mod feedback;
mod models;
mod operations;
mod perception;
mod reliability;
mod studio;
#[cfg(test)]
mod tests;

use chapters::{application, chapter};

const LEFT: i32 = 422;
const RIGHT: i32 = 1266;
const SPAN: i32 = RIGHT - LEFT;
const ROW_Y: i32 = 241;
fn row_y(i: usize) -> i32 {
    ROW_Y + (i % PAGE_SIZE) as i32 * 39
}

pub(super) fn lesson_name(topic: Topic) -> &'static str {
    chapter(topic).name
}

/// Choose a hands-on exercise for the question this team is facing.
fn experiment(kind: usize) -> Topic {
    match kind {
        0 => Topic::Spam,
        1 | 8 => Topic::Stock,
        2 | 6 => Topic::Vision,
        3 => Topic::Speech,
        4 => Topic::Tokens,
        5 => Topic::Reliability,
        7 => Topic::Training,
        9 => Topic::Structure,
        10 => Topic::Agents,
        11..=13 => Topic::Evidence,
        14 => Topic::Voice,
        15 => Topic::Ocr,
        16 => Topic::Retrieval,
        17 => Topic::Diffusion,
        _ => Topic::Validation,
    }
}

/// A shortcut to an optional exercise, with an exact return destination.
/// Keep the active model and any choices in the lab separate from the lesson.
impl App {
    pub(super) fn related_lesson(&self, source: Page) -> Option<(Topic, &'static str)> {
        Some(match source {
            Memory | ApiMemory(_) => (Topic::Memory, "Model size"),
            Benchmarks(_) => (Topic::Queues, "Benchmarks"),
            Share(_) => (Topic::Openness, "Release options"),
            Training => (
                if BRIEFS[self.plan.kind].phases.contains(&2) {
                    Topic::Training
                } else {
                    Topic::Validation
                },
                "Training method",
            ),
            Demo => (experiment(self.plan.kind), "Model lab"),
            Origins => (self.chronicle.topic(), "AI history"),
            Experiments => {
                let k = self.bench.plan.kind;
                let step = self.selected_study().unwrap_or(0);
                let topic = match (k, step) {
                    (4, 0) => Topic::Tokens,
                    (4, 1) => Topic::Training,
                    (4, 2) | (5 | 6, 1) => Topic::Memory,
                    (4, _) => Topic::Feedback,
                    (7, 3) => Topic::Reliability,
                    (7, _) => Topic::Structure,
                    (10, 0..=1) => Topic::Agents,
                    (10, _) => Topic::Reliability,
                    _ => experiment(k),
                };
                (topic, "Experiments")
            }
            Report => (experiment(self.g.run.as_ref()?.plan.kind), "Training run"),
            _ => return None,
        })
    }

    pub(super) fn open_lesson(&mut self, source: Page) {
        self.guide_back = Home;
        if let Some((topic, _)) = self.related_lesson(source) {
            self.guide_back = source;
            self.lesson.explore(E::Open(topic));
            if topic == Topic::Evidence {
                // The report or history entry can refer to a different model
                // from the player's current draft.
                let project = match source {
                    Experiments => Some(self.bench.plan.kind),
                    Demo => Some(self.plan.kind),
                    Report => self.g.run.as_ref().map(|r| r.plan.kind),
                    Origins => Some(self.chronicle.destination()),
                    _ => None,
                };
                if let Some(kind @ 11..=13) = project {
                    self.lesson.explore(E::Claim(kind - 11));
                }
            }
            if !Availability::new(&self.g).ready(topic) {
                self.lesson.explore(E::Preview);
            }
        }
    }

    pub(super) fn lesson_button(&mut self, c: &mut Canvas) {
        if self.page == Guide {
            if self.guide_back == Home {
                self.button(
                    c,
                    Rect(633, 78, 247, 41),
                    "AI history   >",
                    Era(origins::Command::Start),
                    BOX,
                );
            } else if let Some((_, label)) = self.related_lesson(self.guide_back) {
                self.button(
                    c,
                    Rect(585, 78, 295, 41),
                    &format!("<   {label}"),
                    Show(self.guide_back),
                    BOX,
                );
            }
        } else if let Some((topic, _)) = self.related_lesson(self.page) {
            self.button(
                c,
                Rect(580, 78, 300, 41),
                &format!("Academy   /   {}  >", lesson_name(topic)),
                Show(Guide),
                BOX,
            );
        }
    }
}

// Build the topic list and its total from one pass through the lab's work.
// A pilot unlocks related lessons without counting as a shipped model.
struct Availability([bool; TOPICS.len()]);

impl Availability {
    fn new(g: &Game) -> Self {
        let mut reached = g.shipped.map(|n| n > 0);
        let kinds = reached.iter().filter(|&&shipped| shipped).count();
        let mut releasing = false;
        for r in g.jobs() {
            reached[r.plan.kind] = true;
            releasing |= r.phase() == 6;
        }
        if let Some(pilot) = g.development.active {
            reached[pilot.result.kind] = true;
        }
        for observation in &g.development.notebook {
            reached[observation.kind] = true;
        }
        let language = [4, 5, 6, 7, 9, 10, 11, 12, 13]
            .into_iter()
            .any(|i| reached[i]);
        Self(TOPICS.map(|topic| match topic {
            Topic::Spam => true,
            Topic::Validation => kinds > 0 || g.run.is_some(),
            Topic::Memory => kinds > 0 || g.raw() > 1,
            Topic::Queues => kinds > 0 || !g.apis.is_empty(),
            Topic::Stock => reached[1] || reached[8] || kinds >= 2,
            Topic::Vision => reached[2] || reached[6],
            Topic::Ocr => reached[15],
            Topic::Speech => reached[3],
            Topic::Voice => reached[14],
            Topic::Retrieval => reached[16],
            Topic::Tokens => language || reached[16],
            Topic::Training | Topic::Feedback => language,
            Topic::Diffusion => reached[17],
            Topic::Decoding => language || g.tech[19],
            Topic::Openness => kinds > 0 || releasing,
            Topic::Structure => reached[7] || reached[9],
            Topic::Agents => reached[10],
            Topic::Reliability => reached[5] || reached[10],
            Topic::Evidence => reached[11],
        }))
    }
    fn ready(&self, topic: Topic) -> bool {
        self.0[topic as usize]
    }
    fn count(&self) -> usize {
        self.0.iter().filter(|&&ready| ready).count()
    }
}

fn checkmark(c: &mut Canvas, x: i32, y: i32, color: Color) {
    c.stroke(x - 6, y - 1, x - 2, y + 3, 3, color);
    c.stroke(x - 2, y + 3, x + 6, y - 5, 3, color);
}

fn note_card(c: &mut Canvas, y: i32, i: usize, (title, text): (&str, &str)) {
    let accent = [MINT, SKY, LILAC][i];
    c.round(Rect(LEFT, y, SPAN, 144), 14, INSET);
    c.round(Rect(LEFT + 20, y + 18, 36, 36), 18, mix(PANEL, accent, 28));
    c.center(LEFT + 38, y + 25, 2, &(i + 1).to_string(), accent);
    c.text(LEFT + 73, y + 20, 4, title, NAVY);
    let _end = c.wrap(LEFT + 73, y + 56, 745, 3, text, MUTED);
    #[cfg(test)]
    assert!(_end <= y + 140, "Field note too tall: {title}");
}

fn grouped(n: u64) -> String {
    let mut value = n.to_string();
    for i in (1..value.len()).rev().skip(2).step_by(3) {
        value.insert(i, ',');
    }
    value
}

impl App {
    #[cfg(test)]
    pub fn academy_count(&self) -> usize {
        Availability::new(&self.g).count()
    }
    pub(super) fn guide(&mut self, c: &mut Canvas) {
        let available = Availability::new(&self.g);
        let current = self.lesson.topic;
        let page = chapter(current);
        c.text(172, 165, 0, "TOPICS", MUTED);
        c.right(
            386,
            165,
            0,
            &format!("{} / {} READY", available.count(), TOPICS.len()),
            MINT,
        );
        let group = current.page();
        for (i, label) in ["01 - 10", "11 - 20"].into_iter().enumerate() {
            self.button(
                c,
                Rect(170 + 114 * i as i32, 193, 106, 36),
                label,
                Explore(E::Open(self.lesson.bookmarks[i])),
                if group == i { MINT } else { BOX },
            );
        }
        for (i, topic) in TOPICS
            .into_iter()
            .enumerate()
            .filter(|(_, topic)| topic.page() == group)
        {
            let y = row_y(i);
            let r = Rect(170, y, 220, 34);
            let hover = self.hit(r, Explore(E::Open(topic)));
            let selected = topic == current;
            let now = available.ready(topic);
            if selected || hover {
                c.round(
                    r,
                    10,
                    if selected {
                        mix(PANEL, MINT, 25)
                    } else {
                        INSET
                    },
                )
            }
            let fg = if selected {
                MINT
            } else if now {
                NAVY
            } else {
                MUTED
            };
            c.text(
                182,
                y + 9,
                0,
                &format!("{:02}", i + 1),
                if now { MINT } else { MUTED },
            );
            c.text(214, y + 6, 2, lesson_name(topic), fg);
            let (done, total) = self.lesson.progress(topic);
            if done == total {
                checkmark(c, 373, y + 18, MINT);
            } else if done > 0 {
                c.right(382, y + 9, 0, &format!("{done}/{total}"), MINT)
            } else if !now {
                c.stroke(372, y + 13, 376, y + 17, 2, fg);
                c.stroke(376, y + 17, 372, y + 21, 2, fg)
            }
        }
        let solved = TOPICS
            .into_iter()
            .filter(|&t| self.lesson.completed(t))
            .count();
        c.text(
            172,
            652,
            1,
            &format!("{solved} of {} topics solved", TOPICS.len()),
            MINT,
        );
        c.text(172, 680, 1, "Free to try. Time is paused.", MUTED);
        c.rect(402, 158, 1, 551, BORDER);
        c.text(LEFT, 163, 5, page.title, NAVY);
        let notes = self.lesson.notes;
        self.button(
            c,
            Rect(997, 159, 138, 38),
            "Experiment",
            Explore(E::Notes(false)),
            if notes { BOX } else { MINT },
        );
        self.button(
            c,
            Rect(1144, 159, 122, 38),
            "Field notes",
            Explore(E::Notes(true)),
            if notes { MINT } else { BOX },
        );
        if notes {
            let connection = application(&self.g, current);
            c.text(LEFT, 205, 0, "IN YOUR LAB", MINT);
            c.text(LEFT + 110, 203, 1, &connection, MUTED);
            #[cfg(test)]
            assert!(
                width(1, &connection) <= SPAN - 110,
                "Lab tip too wide: {connection}"
            );
            for (i, note) in page.notes.into_iter().enumerate() {
                note_card(c, 241 + i as i32 * 155, i, note);
            }
            return;
        }
        let _end = c.wrap(LEFT, 211, SPAN, 3, page.task, MUTED);
        #[cfg(test)]
        assert!(_end <= 263, "Task too tall: {}", page.title);
        if !available.ready(current)
            && !self.lesson.preview[current as usize]
            && self.lesson.progress(current).0 == 0
        {
            c.round(Rect(LEFT, 285, SPAN, 260), 20, INSET);
            let mid = LEFT + SPAN / 2;
            c.center(mid, 319, 0, "COMING UP IN YOUR LAB", MINT);
            c.center(mid, 360, 5, page.unlock, NAVY);
            c.center(
                mid,
                412,
                3,
                "You can also look ahead without changing your company.",
                MUTED,
            );
            self.button(
                c,
                Rect(mid - 125, 463, 250, 44),
                "Try this now",
                Explore(E::Preview),
                MINT,
            );
            note_card(c, 562, 0, page.notes[0]);
            return;
        }
        match current {
            Topic::Spam => self.classifier(c),
            Topic::Validation => self.overfitting(c),
            Topic::Memory => self.memory_lab(c),
            Topic::Queues => self.serve_lab(c),
            Topic::Stock => self.decision_lab(c),
            Topic::Vision => self.vision_lab(c),
            Topic::Ocr => self.scan_lab(c),
            Topic::Speech => self.speech_lab(c),
            Topic::Voice => self.voice_lab(c),
            Topic::Retrieval => self.retrieval_lab(c),
            Topic::Tokens => self.token_lab(c),
            Topic::Training => self.phases_lab(c),
            Topic::Diffusion => self.image_lab(c),
            Topic::Decoding => self.decoding_lab(c),
            Topic::Openness => self.release_lab(c),
            Topic::Structure => self.architecture_lab(c),
            Topic::Agents => self.agent_lab(c),
            Topic::Reliability => self.reliability_lab(c),
            Topic::Feedback => self.feedback_lab(c),
            Topic::Evidence => self.claims_lab(c),
        }
    }
    fn solved_case(&self, c: &mut Canvas, title: &str, progress: &str, body: &str) {
        let (done, total) = self.lesson.progress(self.lesson.topic);
        finding(
            c,
            MINT,
            &format!("{title}    /    {done} of {total} {progress}"),
            body,
        );
    }

    fn choices(
        &mut self,
        c: &mut Canvas,
        r: Rect,
        labels: &[&str],
        choice: usize,
        event: fn(usize) -> E,
    ) {
        let gap = 7;
        let w = (r.2 + gap) / labels.len() as i32;
        for (i, &label) in labels.iter().enumerate() {
            self.button(
                c,
                Rect(r.0 + i as i32 * w, r.1, w - gap, r.3),
                label,
                Explore(event(i)),
                if choice == i { SKY } else { BOX },
            );
        }
    }
    fn cases(
        &mut self,
        c: &mut Canvas,
        r: Rect,
        labels: &[&str],
        choice: usize,
        event: fn(usize) -> E,
    ) {
        self.choices(c, r, labels, choice, event);
        let w = (r.2 + 7) / labels.len() as i32;
        for i in 0..labels.len() {
            if self.lesson.solved_case(self.lesson.topic, i) {
                checkmark(
                    c,
                    r.0 + w * (i + 1) as i32 - 23,
                    r.1 + r.3 / 2,
                    if choice == i { INSET } else { MINT },
                );
            }
        }
    }
}

// Only the chosen answer reveals feedback. Other options stay neutral.
fn answer_color<T: PartialEq>(picked: Option<T>, candidate: T, correct: T) -> Color {
    if picked.is_none_or(|choice| choice != candidate) {
        BOX
    } else if candidate == correct {
        MINT
    } else {
        GOLD
    }
}

fn finding(c: &mut Canvas, color: Color, title: &str, body: &str) {
    c.round(Rect(LEFT, 617, SPAN, 89), 13, mix(PANEL, color, 17));
    c.round(Rect(LEFT + 16, 633, 4, 57), 2, color);
    c.text(LEFT + 34, 628, 2, title, color);
    let _end = c.wrap(LEFT + 34, 654, SPAN - 54, 1, body, NAVY);
    #[cfg(test)]
    assert!(_end <= 703, "Finding too tall: {title}");
}
