//! Lab papers consume research points and staff time. A finished draft frees
//! its authors immediately. Only publication unlocks the method and decides
//! priority. Northline publishes independently on a fixed, visible schedule.
use crate::{
    catalog::{BRIEFS, NAMES, TECH},
    sim::{Game, Outcome},
};
use serde::{Deserialize, Serialize};

pub const MAX_PAPERS: usize = 3;
pub const MAX_AUTHORS: usize = 3;
pub const FIRST_BONUS: i32 = 12;
pub const GRACE_DAYS: i32 = 45;
const MIN_DAYS: i32 = 3;

#[derive(Clone, Copy, Debug)]
pub struct Topic {
    pub title: &'static str,
    pub description: &'static str,
    /// The most relevant specialty. Any author can carry out a study.
    pub role: usize,
    /// Days for a level-one generalist.
    pub days: i32,
    pub rival: i32,
    /// Clients that pay for a first publication, including methods that
    /// improve a delivery without being compulsory for that model family.
    pub projects: &'static [usize],
}

const fn topic(
    title: &'static str,
    description: &'static str,
    role: usize,
    days: i32,
    rival: i32,
    projects: &'static [usize],
) -> Topic {
    Topic {
        title,
        description,
        role,
        days,
        rival,
        projects,
    }
}

// Indexed by the existing technology IDs. A paper is generally available
// several weeks before Northline can ship a model based on that method.
pub const TOPICS: [Topic; TECH.len()] = [
    topic(
        "Which features transfer?",
        "Freeze an encoder, tune its output layer and test which features survive a change of task.",
        1,
        5,
        44,
        &[2, 15, 3, 14],
    ),
    topic(
        "Which words change the answer?",
        "Hide parts of a message and compare how attention and a simple baseline use the remaining context.",
        2,
        7,
        118,
        &[16, 4, 5, 17, 6],
    ),
    topic(
        "Balancing a team of experts",
        "Route each example to a few specialist networks. Measure how often one expert gets too much work.",
        2,
        10,
        430,
        &[7],
    ),
    topic(
        "One batch across many GPUs",
        "Divide examples between GPUs, average their gradients and check that the model learns the same task.",
        4,
        6,
        137,
        &[4, 5, 17],
    ),
    topic(
        "When the network slows training",
        "Time gradient exchanges on a cluster. Overlap communication with the next available calculation.",
        4,
        8,
        343,
        &[6, 7],
    ),
    topic(
        "When small gradients disappear",
        "Compare lower precision with a full precision run. Test whether loss scaling preserves small updates.",
        2,
        9,
        525,
        &[7, 9],
    ),
    topic(
        "How many bits does a model need?",
        "Calibrate the range of each layer. Check which outputs change after rounding the model weights.",
        2,
        6,
        96,
        &[3, 14, 4],
    ),
    topic(
        "Rare failures on a held-out test",
        "Ask independent reviewers to find failures in unfamiliar situations. Reserve fresh cases for the retest.",
        3,
        7,
        369,
        &[6, 7, 11],
    ),
    topic(
        "When the input mix changes",
        "Track shifts in live inputs. Use delayed labels to check whether accuracy has also fallen.",
        1,
        8,
        723,
        &[10, 11, 12],
    ),
    topic(
        "Making plans under uncertainty",
        "Compare delivery routes over several demand forecasts. Count both average costs and missed stops.",
        1,
        5,
        34,
        &[8],
    ),
    topic(
        "A compact memory for long streams",
        "Compare a running state with an attention window. Change the gap between a clue and its question.",
        2,
        9,
        515,
        &[9],
    ),
    topic(
        "When should a tool ask for help?",
        "Test a research assistant on a simulated library. Mark which actions need approval before it proceeds.",
        3,
        9,
        606,
        &[10],
    ),
    topic(
        "Revisions under independent review",
        "Plan a fictional trial with sealed tests, a fixed revision budget and an independent stop decision.",
        3,
        10,
        722,
        &[11],
    ),
    topic(
        "Transfer across unfamiliar tasks",
        "Design a fictional generalization test. Hold out whole task families and check for prior exposure.",
        1,
        11,
        843,
        &[12],
    ),
    topic(
        "Limits of a fictional evaluation",
        "Compare external evaluations and record where the reviewers cannot verify a candidate's answers.",
        3,
        12,
        975,
        &[13],
    ),
    topic(
        "Fewer trips to GPU memory",
        "Fuse adjacent operations and count the intermediate arrays written to memory for each request.",
        2,
        5,
        88,
        &[2, 3, 16],
    ),
    topic(
        "How long should a queue wait?",
        "Replay a burst of requests and change the batching window. Compare throughput and the slowest replies.",
        4,
        5,
        65,
        &[1, 8, 16],
    ),
    topic(
        "Remembering earlier tokens",
        "Reuse keys and values from previous tokens. Measure the extra memory as a conversation grows.",
        2,
        6,
        157,
        &[4, 5],
    ),
    topic(
        "Shared space for growing caches",
        "Give each conversation a sequence of memory blocks. Measure how much reserved space goes unused.",
        4,
        7,
        230,
        &[6, 7],
    ),
    topic(
        "A second model checks the draft",
        "Let a small model suggest a few tokens. Measure how often the larger model accepts them in a single pass.",
        2,
        9,
        210,
        &[5, 7],
    ),
    topic(
        "Splitting a layer across GPUs",
        "Divide a layer between GPUs. Compare the time saved on computation with time spent exchanging results.",
        4,
        8,
        385,
        &[3, 5, 6],
    ),
    topic(
        "Copies closer to customers",
        "Place replicas near a distant client. Compare network delays with the cost of keeping copies online.",
        4,
        8,
        410,
        &[8, 3, 6],
    ),
    topic(
        "Reusing a fixed execution plan",
        "Compile a graph for one input shape. Compare repeated requests with a stream of variable sizes.",
        2,
        7,
        184,
        &[15, 16, 17],
    ),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Study {
    pub tech: usize,
    /// Stable name bits survive changes in team order.
    pub staff: crate::work::Staff,
    pub days: i32,
    pub left: i32,
}

#[derive(Default, Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Papers {
    // Calendar revisions apply to new careers only. Keeping the old dates
    // preserves earned firsts, already public research and active races.
    pub original_schedule: bool,
    pub active: Vec<Study>,
    /// The reminder belongs to this lab, including across a save and reload.
    pub watching: Option<usize>,
    /// Draft, local publication and reading dates. Zero means no record.
    pub ready: [i32; TECH.len()],
    pub published: [i32; TECH.len()],
    pub read: [i32; TECH.len()],
}

impl Game {
    pub fn paper_rival_day(&self, id: usize) -> i32 {
        const ORIGINAL: [i32; TECH.len()] = [
            44, 118, 263, 137, 248, 326, 96, 246, 378, 34, 325, 358, 390, 425, 470, 88, 65, 157,
            230, 210, 254, 267, 184,
        ];
        if self.papers.original_schedule {
            ORIGINAL[id]
        } else {
            TOPICS[id].rival
        }
    }

    pub fn draft_count(&self) -> usize {
        self.papers.ready.iter().filter(|&&d| d > 0).count()
    }

    /// Point every alert and shortcut to the earliest race we can still win.
    /// Drafts a rival already published can safely wait behind these.
    pub fn next_draft(&self) -> Option<usize> {
        self.papers
            .ready
            .iter()
            .enumerate()
            .filter(|&(_, &day)| day > 0)
            .min_by_key(|&(id, &day)| {
                let rival = self.paper_rival_day(id);
                (self.day >= rival, rival, day, id)
            })
            .map(|(id, _)| id)
    }

    pub fn paper_study(&self, id: usize) -> Option<&Study> {
        self.papers.active.iter().find(|s| s.tech == id)
    }

    pub fn paper_assignment(&self, name: usize) -> Option<usize> {
        if name >= NAMES.len() {
            return None;
        }
        self.papers
            .active
            .iter()
            .find(|s| s.staff & (1 << name) != 0)
            .map(|s| s.tech)
    }

    pub fn paper_days(&self, id: usize, staff: crate::work::Staff) -> i32 {
        let Some(t) = TOPICS.get(id) else { return 0 };
        let mut total = 0;
        let mut lead = 0;
        for p in &self.team {
            if p.name < NAMES.len() && staff & (1 << p.name) != 0 {
                let rate = 100
                    + 20 * (p.level - 1)
                    + if t.role == p.role {
                        45
                    } else {
                        15 * p.rank(t.role).min(3)
                    };
                lead = lead.max(rate);
                total += rate;
            }
        }
        if lead == 0 {
            return t.days;
        }
        // The strongest author leads. Time spent comparing results keeps
        // the second and third authors from tripling the speed of the work.
        let rate = lead + (total - lead) * 3 / 5;
        ((t.days * 100 + rate - 1) / rate).max(MIN_DAYS)
    }

    fn method_lock(&self, id: usize) -> Option<String> {
        let Some(t) = TECH.get(id) else {
            return Some("Choose a paper.".into());
        };
        if self.tech[id] {
            return Some("This method is already available.".into());
        }
        if self.papers.ready[id] != 0 {
            return Some("Publish your completed draft.".into());
        }
        if self.paper_study(id).is_some() {
            return Some("Your team is working on this paper.".into());
        }
        if let Some(parent) = t.parent
            && !self.tech[parent]
        {
            return Some(format!("Learn {} first.", TECH[parent].name));
        }
        None
    }

    pub fn paper_lock(&self, id: usize, staff: crate::work::Staff) -> Option<String> {
        if let Some(reason) = self.method_lock(id) {
            return Some(reason);
        }
        if self.papers.active.len() >= MAX_PAPERS {
            return Some("Three papers are in progress. Finish or cancel one first.".into());
        }
        let cost = TECH[id].price;
        if self.science < cost {
            return Some(format!("Need {} more RP to start.", cost - self.science));
        }
        if staff & !crate::work::VALID_STAFF != 0
            || staff == 0
            || staff.count_ones() as usize > MAX_AUTHORS
        {
            return Some("Choose one to three available authors.".into());
        }
        for (name, label) in NAMES.iter().enumerate() {
            if staff & (1 << name) == 0 {
                continue;
            }
            if !self.team.iter().any(|p| p.name == name) {
                return Some("Choose authors from the current team.".into());
            }
            if self.staff_busy(name) {
                return Some(format!("{label} is already on another task."));
            }
        }
        None
    }

    pub fn begin_paper(&mut self, id: usize, staff: crate::work::Staff) -> Outcome {
        if let Some(reason) = self.paper_lock(id, staff) {
            return Err(reason);
        }
        if self.papers.watching == Some(id) {
            self.papers.watching = None;
        }
        let days = self.paper_days(id, staff);
        self.science -= TECH[id].price;
        self.papers.active.push(Study {
            tech: id,
            staff,
            days,
            left: days,
        });
        Ok(self.note(format!(
            "Started {}. Draft due day {}.",
            TECH[id].name,
            self.day + days
        )))
    }

    pub fn cancel_paper(&mut self, id: usize) -> Outcome {
        let Some(index) = self.papers.active.iter().position(|s| s.tech == id) else {
            return Err("This paper is not in progress.".into());
        };
        self.papers.active.remove(index);
        Ok(self.note(format!(
            "Cancelled {}. Authors available again. RP spent.",
            TECH[id].name
        )))
    }

    /// The main simulation and project forecasts each call this after the
    /// billing day closes and the calendar advances to the following day.
    pub(crate) fn advance_papers(&mut self) {
        let mut index = 0;
        while index < self.papers.active.len() {
            let paper = &mut self.papers.active[index];
            paper.left -= 1;
            if paper.left > 0 {
                index += 1;
                continue;
            }
            let work = self.papers.active.remove(index);
            let id = work.tech;
            self.practice(work.staff, TOPICS[id].role, work.days as u16);
            self.papers.ready[id] = self.day;
            self.note(format!(
                "{} draft ready. Publish in Research.",
                TECH[id].name
            ));
        }
    }

    pub fn publish_lock(&self, id: usize) -> Option<String> {
        if !self.papers.ready.get(id).is_some_and(|&day| day > 0) {
            return Some("Complete the paper before publishing.".into());
        }
        None
    }

    fn learn_method(&mut self, id: usize) {
        if id == 8 {
            // Traffic incidents also age a deployment, so the unlock date
            // alone cannot distinguish earlier losses from later ones.
            for api in &self.apis {
                self.unmonitored_age[api.kind] = api.age;
            }
        }
        self.tech[id] = true;
    }

    pub fn publish_paper(&mut self, id: usize) -> Outcome {
        if let Some(reason) = self.publish_lock(id) {
            return Err(reason);
        }
        self.papers.ready[id] = 0;
        self.papers.published[id] = self.day;
        self.learn_method(id);
        self.check_challenges(false);
        let news = if self.paper_first(id) {
            format!(
                "First paper! +{FIRST_BONUS}% on linked first deliveries through day {}.",
                self.paper_end(id)
            )
        } else {
            "Northline published first. The method is available.".into()
        };
        Ok(self.note(format!("Published {}. {news}", TECH[id].name)))
    }

    pub fn reminder_lock(&self, id: usize) -> Option<String> {
        self.method_lock(id).or_else(|| {
            (self.day >= self.paper_rival_day(id)).then(|| "The paper is ready to read.".into())
        })
    }

    pub fn read_lock(&self, id: usize) -> Option<String> {
        if let Some(reason) = self.method_lock(id) {
            return Some(reason);
        }
        let day = self.paper_rival_day(id);
        (self.day < day).then(|| format!("Northline publishes on day {day}."))
    }

    pub fn read_paper(&mut self, id: usize) -> Outcome {
        if let Some(reason) = self.read_lock(id) {
            return Err(reason);
        }
        if self.papers.watching == Some(id) {
            self.papers.watching = None;
        }
        self.papers.read[id] = self.day;
        self.learn_method(id);
        Ok(self.note(format!(
            "Learned {} from Northline's paper at no RP cost.",
            TECH[id].name
        )))
    }

    pub fn paper_first(&self, id: usize) -> bool {
        TOPICS
            .get(id)
            .is_some_and(|_| (1..self.paper_rival_day(id)).contains(&self.papers.published[id]))
    }

    pub fn paper_end(&self, id: usize) -> i32 {
        TOPICS
            .get(id)
            .map_or(0, |_| self.paper_rival_day(id) + GRACE_DAYS)
    }

    /// Percentage of the fee for an as-yet unpassed brief. The caller checks
    /// approval of the current result. Multiple papers never stack.
    pub fn paper_bonus(&self, kind: usize) -> i32 {
        if kind >= BRIEFS.len() || self.passed(kind) {
            return 0;
        }
        for (id, &date) in self.papers.published.iter().enumerate() {
            if date > 0
                && date <= self.day
                && self.paper_first(id)
                && self.day <= self.paper_end(id)
                && TOPICS[id].projects.contains(&kind)
            {
                return FIRST_BONUS;
            }
        }
        0
    }

    /// Legacy unlocks have no dates. New records must describe a single
    /// route per method, and no active author can have a second assignment.
    pub fn valid_papers(&self) -> bool {
        let papers = &self.papers;
        if let Some(id) = papers.watching
            && self.method_lock(id).is_some()
        {
            return false;
        }
        if papers.active.len() > MAX_PAPERS {
            return false;
        }
        for (id, tech) in TECH.iter().enumerate() {
            let ready = papers.ready[id];
            let published = papers.published[id];
            let read = papers.read[id];
            if [ready, published, read].iter().filter(|&&v| v != 0).count() > 1
                || ready != 0 && (self.tech[id] || !(1 + MIN_DAYS..=self.day).contains(&ready))
                || published != 0
                    && (!self.tech[id] || !(1 + MIN_DAYS..=self.day).contains(&published))
                || read != 0
                    && (!self.tech[id] || !(self.paper_rival_day(id)..=self.day).contains(&read))
            {
                return false;
            }
            let date = ready.max(published).max(read);
            if date > 0
                && let Some(p) = tech.parent
                && (!self.tech[p] || papers.published[p].max(papers.read[p]) > date)
            {
                return false;
            }
        }
        if papers.active.is_empty() {
            return true;
        }
        let mut occupied = 0;
        for (i, s) in papers.active.iter().enumerate() {
            if s.tech >= TOPICS.len()
                || self.tech[s.tech]
                || papers.ready[s.tech] != 0
                || TECH[s.tech].parent.is_some_and(|p| !self.tech[p])
                || papers.active[..i].iter().any(|other| other.tech == s.tech)
                || !(MIN_DAYS..=TOPICS[s.tech].days).contains(&s.days)
                || !(1..=s.days).contains(&s.left)
                || self.day <= s.days - s.left
                || s.staff & !crate::work::VALID_STAFF != 0
                || s.staff == 0
                || s.staff.count_ones() as usize > MAX_AUTHORS
                || occupied & s.staff != 0
            {
                return false;
            }
            occupied |= s.staff;
        }
        (0..NAMES.len()).all(|name| {
            occupied & (1 << name) == 0
                || self.team.iter().any(|p| p.name == name && p.course == 0)
                    && self.assignments.active.is_none_or(|a| a.person != name)
                    && self.model_job(name).is_none()
                    && self.pilot_assignment(name).is_none()
        })
    }
}
