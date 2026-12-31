//! A historical companion to the product graph. Dates are publication or
//! demonstration dates. Players remain free to build products in another order.
use super::*;
use crate::lesson::Topic;

mod dates;
mod examples;
use dates::{CHAPTERS, MILESTONES};
use examples::Example;

#[derive(Clone, Copy)]
struct Milestone {
    year: &'static str,
    label: &'static str,
    title: &'static str,
    discovery: &'static str,
    consequence: &'static str,
    credit: &'static str,
    project: usize,
    lesson: Topic,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Command {
    Start,
    Try,
    Choose(usize),
    Project(usize),
    Practice(usize),
    Read(usize),
}

pub(super) struct Chronicle {
    pub back: Page,
    selected: usize,
    example_choice: Option<usize>,
    // A cross-cutting milestone may relate to several specific projects.
    origin: Option<(usize, usize)>,
}

impl Default for Chronicle {
    fn default() -> Self {
        Self {
            back: Guide,
            selected: 0,
            example_choice: None,
            origin: None,
        }
    }
}

fn related(kind: usize, step: Option<usize>) -> usize {
    let name = match (kind, step) {
        (0, _) => "Learning a boundary",
        (1, _) => "Boosting",
        (8, _) => "Values and actions",
        (2, _) => "Deep vision",
        (3, _) => "Speech sequences",
        (14, _) => "Speech synthesis",
        (4, Some(0)) | (9, Some(0)) => "Pretraining",
        (4, Some(1)) | (7, Some(0)) => "Scaling laws",
        (4, Some(2)) | (5 | 6, Some(1)) => "Serving at scale",
        (4, None) => "Transformer",
        (4, _) => "Post-training",
        (7, Some(2 | 4)) => "Distributed training",
        (7, Some(3)) => "Verified feedback",
        (7, _) => "Sparse experts",
        (10, Some(2..)) => "Real tasks",
        (10, _) => "Act and observe",
        (11..=13, _) => "Beyond the evidence",
        _ => {
            return MILESTONES
                .iter()
                .rposition(|m| m.project == kind)
                .unwrap_or(0);
        }
    };
    entry(name)
}

// Connect the lab's method to relevant historical work. Several papers can
// share a milestone. A lab prerequisite is not a date of invention.
const PAPER_LINKS: [&str; TECH.len()] = [
    "Feature reuse",
    "Transformer",
    "Sparse experts",
    "Distributed training",
    "Distributed training",
    "Smaller numbers",
    "Smaller numbers",
    "Red teaming",
    "Live systems",
    "Values and actions",
    "Sequence alternatives",
    "Act and observe",
    "Beyond the evidence",
    "Beyond the evidence",
    "Beyond the evidence",
    "Memory traffic",
    "Serving benchmarks",
    "Prefill and decode",
    "Serving at scale",
    "Prefill and decode",
    "Distributed training",
    "Serving benchmarks",
    "Memory traffic",
];

pub(crate) fn entry(name: &str) -> usize {
    MILESTONES
        .iter()
        .position(|m| m.label == name)
        .expect("history link exists")
}

impl Chronicle {
    pub(super) fn destination(&self) -> usize {
        self.origin
            .filter(|&(entry, _)| entry == self.selected)
            .map_or(MILESTONES[self.selected].project, |(_, id)| id)
    }
    pub(super) fn topic(&self) -> Topic {
        MILESTONES[self.selected].lesson
    }
}

const PER_CHAPTER: usize = 6;
const SPECULATION: usize = MILESTONES.len() - 1;

impl App {
    fn project_card(&self, kind: usize) -> usize {
        let step = if self.page == Experiments {
            self.selected_study()
        } else {
            None
        };
        related(kind, step)
    }

    // Use the experiment about this decision where one exists. Otherwise
    // the Academy already has the nearest relevant exercise.
    pub(super) fn practice_link(&self, kind: usize) -> (&'static str, Action) {
        match Example::for_card(MILESTONES[self.project_card(kind)]) {
            Some(task) => {
                let title = match task {
                    Example::Scaling if kind == 7 => "Try dense baseline",
                    Example::Forecast => "Try sales forecast",
                    _ => task.title(),
                };
                (title, Era(Command::Practice(kind)))
            }
            None => ("Try in Academy", Show(Guide)),
        }
    }

    pub(super) fn history_action(&mut self, cmd: Command) {
        use Command::*;
        if let Choose(i) = cmd {
            if self.chronicle.example_choice.is_some() && i < Example::OPTIONS {
                self.chronicle.example_choice = Some(i);
            }
            return;
        }
        if cmd == Try {
            if Example::for_card(MILESTONES[self.chronicle.selected]).is_some() {
                let state = &mut self.chronicle.example_choice;
                *state = state.is_none().then_some(0);
                return;
            }
            self.open(Guide);
            self.open_lesson(Origins);
            return;
        }
        self.chronicle.example_choice = None;
        if let Read(index) = cmd {
            if index < MILESTONES.len() {
                self.chronicle.selected = index;
            }
            return;
        }
        self.chronicle.back = self.page;
        self.chronicle.origin = None;
        if cmd == Start {
            match self.page {
                Paper(id) => {
                    self.chronicle.selected = entry(PAPER_LINKS[id]);
                    if let Some(&kind) = frontier_lab::papers::TOPICS[id].projects.first() {
                        self.chronicle.origin = Some((self.chronicle.selected, kind));
                    }
                }
                Power => self.chronicle.selected = entry("Graphics processors"),
                Serving => self.chronicle.selected = entry("Prefill and decode"),
                _ => {}
            }
        }
        if let Project(id) | Practice(id) = cmd {
            if id >= BRIEFS.len() {
                return;
            }
            self.chronicle.selected = self.project_card(id);
            if cmd == Practice(id)
                && Example::for_card(MILESTONES[self.chronicle.selected]).is_some()
            {
                self.chronicle.example_choice = Some(0);
            }
            self.chronicle.origin = Some((self.chronicle.selected, id));
        }
        self.open(Origins);
    }

    pub(super) fn origins(&mut self, c: &mut Canvas) {
        let current = self.chronicle.selected;
        let item = MILESTONES[current];
        let page = current / PER_CHAPTER;
        let tint = if current == SPECULATION { LILAC } else { SKY };
        self.button(
            c,
            Rect(625, 78, 253, 41),
            match self.chronicle.back {
                Experiments => "<   Experiments",
                Demo => "<   Model lab",
                Roadmap => "<   Model map",
                Power => "<   Power & cooling",
                Paper(_) => "<   Research paper",
                Serving => "<   Serving",
                _ => "<   Academy",
            },
            Show(self.chronicle.back),
            BOX,
        );
        for (n, &label) in CHAPTERS.iter().enumerate() {
            let step = 1109 / CHAPTERS.len() as i32;
            let x = 169 + step * n as i32;
            self.button(
                c,
                Rect(x, 158, step - 7, 44),
                label,
                Era(Command::Read(PER_CHAPTER * n)),
                if n == page { NAVY } else { BOX },
            );
        }
        for (i, m) in MILESTONES
            .iter()
            .enumerate()
            .skip(page * PER_CHAPTER)
            .take(PER_CHAPTER)
        {
            let y = 228 + (i % PER_CHAPTER) as i32 * 67;
            let r = Rect(170, y, 365, 58);
            let over = self.hit(r, Era(Command::Read(i)));
            let ink = if current == i { PAPER } else { NAVY };
            let accent = if current == i {
                0xd3f0ff
            } else if i == SPECULATION {
                LILAC
            } else {
                SKY
            };
            c.round(
                r,
                12,
                if current == i {
                    tint
                } else if over {
                    0xdceefa
                } else {
                    INSET
                },
            );
            c.fit(184, y + 17, 82, 2, m.year, accent);
            c.fit(270, y + 16, 251, 3, m.label, ink);
        }
        c.panel(Rect(555, 228, 715, 393), INSET, BOX);
        let example = Example::for_card(item);
        let lesson_button = if let Some((task, choice)) = example.zip(self.chronicle.example_choice)
        {
            task.draw(self, c, choice);
            "Back to history".to_owned()
        } else {
            self.read_entry(c, item, page, current, tint);
            match example {
                Some(task) => task.title().to_owned(),
                None => format!("Academy   /   {}", academy::lesson_name(item.lesson)),
            }
        };
        let next = (current + 1) % MILESTONES.len();
        self.button(
            c,
            Rect(170, 648, 365, 49),
            if next == 0 {
                "Back to the beginning"
            } else {
                "Next milestone   >"
            },
            Era(Command::Read(next)),
            BOX,
        );
        self.button(
            c,
            Rect(555, 648, 308, 49),
            &lesson_button,
            Era(Command::Try),
            LILAC,
        );
        let project = self.chronicle.destination();
        self.button(
            c,
            Rect(876, 648, 394, 49),
            &format!("View project    /    {}", BRIEFS[project].title),
            Repeat(project),
            MINT,
        );
    }

    fn read_entry(
        &self,
        c: &mut Canvas,
        item: Milestone,
        page: usize,
        current: usize,
        tint: Color,
    ) {
        job(c, self.chronicle.destination(), 567, 247, 76);
        c.text(
            660,
            247,
            1,
            if current == SPECULATION {
                "GAME FICTION"
            } else {
                "RESEARCH HISTORY"
            },
            tint,
        );
        c.right(
            1240,
            247,
            1,
            &format!(
                "Theme    /    {}          {} of {}",
                CHAPTERS[page],
                current + 1,
                MILESTONES.len()
            ),
            MUTED,
        );
        c.fit(659, 276, 585, 5, item.title, NAVY);
        c.paragraph(Rect(580, 336, 657, 89), 3, item.discovery, NAVY);
        c.text(580, 440, 1, "IN YOUR LAB", MINT);
        c.paragraph(Rect(580, 469, 660, 86), 3, item.consequence, MUTED);
        c.rect(579, 567, 662, 1, BORDER);
        c.fit(580, 581, 658, 1, item.credit, MUTED);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_sources_and_explanations_fit_their_cards() {
        let mut a = App::new(Game::default());
        let mut canvas = Canvas::new(W, H);
        for (i, item) in MILESTONES.iter().enumerate() {
            a.chronicle.selected = i;
            canvas.labels.clear();
            a.origins(&mut canvas);
            for field in [item.title, item.label, item.credit] {
                assert!(
                    canvas.labels.iter().any(|(_, label)| label == field),
                    "{field}"
                );
            }
            for (start, stop, body) in [(336, 439, item.discovery), (469, 567, item.consequence)] {
                let lines: Vec<_> = canvas
                    .labels
                    .iter()
                    .filter(|(r, _)| r.0 == 580 && (start..stop).contains(&r.1))
                    .map(|(r, label)| {
                        assert!(r.1 + r.3 < stop, "{} overflows", item.label);
                        label.as_str()
                    })
                    .collect();
                assert_eq!(lines.join(" "), body, "{}", item.label);
            }
        }
    }

    #[test]
    fn paper_history_explains_the_method_and_keeps_the_writing_team() {
        let mut a = App::new(Game::default());
        let mut c = Canvas::new(W, H);
        for (id, &label) in PAPER_LINKS.iter().enumerate() {
            a.act(Show(Paper(id)));
            a.draw(&mut c, 0.);
            assert!(a.buttons.iter().any(|b| b.1 == Era(Command::Start)));
            a.paper_crew = 1;
            a.act(Era(Command::Start));
            assert_eq!(a.page, Origins);
            assert_eq!(MILESTONES[a.chronicle.selected].label, label);
            a.act(Era(Command::Try));
            assert_eq!(a.page, Guide);
            a.key(27);
            assert_eq!(a.page, Origins);
            a.key(27);
            assert_eq!((a.page, a.paper_crew), (Paper(id), 1));
        }
    }

    #[test]
    fn hardware_and_serving_link_to_relevant_history_and_return() {
        let mut a = App::new(crate::tests::late_lab());
        for (page, label) in [
            (Power, "Graphics processors"),
            (Serving, "Prefill and decode"),
        ] {
            a.act(Show(page));
            a.act(Era(Command::Start));
            assert_eq!(a.page, Origins);
            assert_eq!(a.chronicle.selected, entry(label));
            a.key(27);
            assert_eq!(a.page, page);
        }
    }

    #[test]
    fn lessons_and_the_history_book_always_have_a_way_back() {
        let mut a = App::new(Game::default());
        a.act(Show(Guide));
        a.act(Era(Command::Start));
        a.act(Era(Command::Read(entry("Post-training"))));
        a.act(Era(Command::Try));
        assert_eq!(a.page, Guide);
        assert_eq!(a.lesson.topic, Topic::Feedback);
        for expected in [Origins, Guide, Home] {
            a.key(27);
            assert_eq!(a.page, expected);
        }
    }

    #[test]
    fn every_map_and_study_link_has_a_destination() {
        let mut a = App::new(Game::default());
        for id in ORDER {
            a.act(Show(Roadmap));
            a.map_node = id;
            a.act(Era(Command::Project(id)));
            assert_eq!(a.chronicle.destination(), id);
            a.key(27);
            assert_eq!((a.page, a.map_node), (Roadmap, id));
            if let Some(p) = frontier_lab::development::program(id) {
                for step in 0..=p.studies.len() {
                    assert!(related(id, Some(step)) < MILESTONES.len());
                }
            }
        }
        assert_eq!(MILESTONES[related(7, Some(3))].label, "Verified feedback");
        for (step, expected) in [
            "Pretraining",
            "Scaling laws",
            "Serving at scale",
            "Post-training",
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(MILESTONES[related(4, Some(step))].label, expected);
        }
    }
}
