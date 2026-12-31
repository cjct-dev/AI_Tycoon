//! Recruitment, skill development, time away and retention. Portrait IDs
//! stay stable when the roster changes. Courses and visits use the same
//! off-duty clock so payroll, staffing and the office scene agree.
use crate::{
    catalog::{DESKS, HIRE, NAMES, ROLES, SALARY},
    reputation::Reason,
    sim::{Game, Outcome, Person},
};
use serde::{Deserialize, Serialize};

pub const SKILLS: [&str; 5] = ["Leadership", "Data", "ML", "Safety", "Systems"];
pub const MAX_RANK: i32 = 4;
pub const TRACKS: [&str; 3] = ["Apprentice", "Specialist", "Senior"];
const NEXT: [u16; 4] = [30, 46, 80, 128];
const REVIEWS: [u8; 4] = [2, 5, 8, 11];
/// Experience counts time spent on the job, up to this cap per assignment.
pub const MAX_PRACTICE_DAYS: u16 = 12;
const INCREASES: [i32; 4] = [12, 18, 24, 30];

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum Visit {
    Conference,
    Press,
}
impl Visit {
    pub fn label(self) -> &'static str {
        match self {
            Self::Conference => "Conference",
            Self::Press => "Media interview",
        }
    }
    pub fn days(self) -> i32 {
        match self {
            Self::Conference => 4,
            Self::Press => 2,
        }
    }
    pub fn cost(self) -> i32 {
        match self {
            Self::Conference => 320,
            Self::Press => 0,
        }
    }
    pub fn reputation(self) -> i32 {
        match self {
            Self::Conference => 9,
            Self::Press => 5,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Career {
    /// The person's specialty still lives in Person.level. Only the
    /// additional disciplines are stored here. Leadership is founder-only.
    ranks: [u8; 4],
    xp: [u16; 5],
    gains: u8,
    reviews: u8,
    premium: i32,
    /// A missing course target in an old save means a specialty class.
    studying: Option<usize>,
    pub visit: Option<Visit>,
    pub next_invite: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Alumnus {
    person: Person,
    departed: i32,
}

impl Alumnus {
    pub fn name(&self) -> usize {
        self.person.name
    }
}

#[derive(Clone, Debug)]
pub struct Applicant {
    pub person: Person,
    pub fee: i32,
    pub track: usize,
    pub returning: bool,
}

/// A specialist may trade half a raise for a place on a course. The skill
/// and fee are known before accepting. The normal away clock and tuition apply.
#[derive(Clone, Copy, Debug)]
pub struct CourseOffer {
    pub skill: usize,
    pub fee: i32,
    pub raise: i32,
}

impl Person {
    pub fn course_offer(&self) -> Option<CourseOffer> {
        let raise = self.requested_raise()? / 2;
        // Strengthen a specialty first. At the rank cap, develop the other
        // field where this person has the most practice towards a promotion.
        (1..SKILLS.len())
            .filter_map(|skill| {
                self.course_price(skill)
                    .map(|fee| CourseOffer { skill, fee, raise })
            })
            .min_by_key(|o| {
                (
                    o.skill != self.role,
                    std::cmp::Reverse(self.experience(o.skill).0),
                    o.skill,
                )
            })
    }

    pub fn rank(&self, skill: usize) -> i32 {
        if skill == self.role {
            self.level
        } else if (1..SKILLS.len()).contains(&skill) {
            self.career.ranks[skill - 1] as i32
        } else {
            0
        }
    }
    pub fn salary(&self) -> i32 {
        SALARY[self.role] + self.career.premium
    }
    pub fn experience(&self, skill: usize) -> (u16, u16) {
        let required = NEXT.get(self.rank(skill) as usize).copied().unwrap_or(0);
        (self.career.xp[skill], required)
    }
    pub fn gaining(&self) -> u8 {
        self.career.gains
    }
    pub fn until_review(&self) -> Option<u8> {
        if self.role == 0 {
            return None;
        }
        REVIEWS
            .get(self.career.reviews as usize)
            .map(|n| n.saturating_sub(self.career.gains))
    }
    pub fn requested_raise(&self) -> Option<i32> {
        (self.until_review() == Some(0)).then(|| INCREASES[self.career.reviews as usize])
    }
    pub fn course_price(&self, skill: usize) -> Option<i32> {
        if skill >= SKILLS.len() || skill == 0 && self.role != 0 || self.rank(skill) >= MAX_RANK {
            return None;
        }
        let (xp, target) = self.experience(skill);
        // The school credits prior practice, up to half the fee.
        let price = 450 * self.rank(skill).max(1);
        Some(price - price * i32::from(xp) / (2 * i32::from(target)))
    }
    pub fn studying(&self) -> Option<usize> {
        (self.course > 0 && self.career.visit.is_none())
            .then_some(self.career.studying.unwrap_or(self.role))
    }
    pub fn away_label(&self) -> String {
        let label = match self.career.visit {
            Some(v) => v.label().to_owned(),
            None => format!(
                "{} course",
                SKILLS[self.career.studying.unwrap_or(self.role)]
            ),
        };
        format!("{label}   /   {}d", self.course)
    }
    fn promote(&mut self, skill: usize) {
        if self.role == skill {
            self.level += 1;
        } else {
            self.career.ranks[skill - 1] += 1;
        }
        self.career.xp[skill] = 0;
        self.career.gains += 1;
    }
    fn practice(&mut self, skill: usize, amount: u16) -> bool {
        let (xp, target) = self.experience(skill);
        if target == 0 || amount == 0 {
            return false;
        }
        let progress = xp + amount;
        if progress < target {
            self.career.xp[skill] = progress;
            return false;
        }
        self.promote(skill);
        if self.rank(skill) < MAX_RANK {
            self.career.xp[skill] = progress - target;
        }
        true
    }
    pub fn valid_career(&self) -> bool {
        let c = &self.career;
        if self.role >= SKILLS.len()
            || !(1..=MAX_RANK).contains(&self.level)
            || c.ranks.iter().any(|&n| i32::from(n) > MAX_RANK)
            || self.role > 0 && c.ranks[self.role - 1] != 0
            || self.role > 0 && (c.xp[0] > 0 || c.visit.is_some() || c.next_invite != 0)
            || !(0..=100_000_040).contains(&c.next_invite)
            || c.gains > 19
            || c.reviews as usize > REVIEWS.len()
            || c.reviews > 0 && c.gains < REVIEWS[c.reviews as usize - 1]
            || !(0..=160).contains(&c.premium)
            || self.role == 0 && (c.premium != 0 || c.reviews != 0)
            || c.studying.is_some() && (self.course <= 0 || c.visit.is_some())
        {
            return false;
        }
        if let Some(v) = c.visit {
            if !(1..=v.days()).contains(&self.course) {
                return false;
            }
        } else if let Some(skill) = self.studying()
            && self.course_price(skill).is_none()
        {
            return false;
        }
        (0..SKILLS.len()).all(|s| {
            let (xp, target) = self.experience(s);
            xp < target.max(1)
        })
    }
    pub fn migrate_salary(&mut self) {
        if self.role != 0 && (1..=MAX_RANK).contains(&self.level) {
            self.career.premium = (self.level - 1) * 8;
        }
    }
}

/// Primary learning opportunity of each contract, also shown in the planner.
pub fn practice_field(kind: usize) -> usize {
    match kind {
        0 | 1 | 2 | 3 | 15 | 16 => 1,
        7 | 9 => 4,
        8 | 10..=13 => 3,
        _ => 2,
    }
}

/// Data, ML, safety and systems. Requirements belong to the assigned
/// people. A trained generalist can stand in for a missing specialist.
pub fn requirements(kind: usize) -> [i32; 4] {
    match kind {
        5 => [0, 1, 0, 0],
        6 | 17 => [1, 1, 0, 0],
        7 => [1, 2, 0, 0],
        9 => [0, 2, 0, 1],
        10 | 11 => [1, 2, 1, 0],
        12 => [1, 2, 2, 0],
        13 => [1, 2, 3, 1],
        _ => [0; 4],
    }
}

impl Game {
    /// Each person has one career. Vacancies filter the same local pool.
    /// The second name in a pair covers an accepted offer or a departure.
    pub fn shortlist(&self, role: usize) -> Vec<Applicant> {
        // Name, second field. All 24 paired profiles have permanent roles.
        const POOL: [[[(usize, usize); 2]; 3]; 4] = [
            [[(1, 3), (5, 2)], [(8, 2), (16, 4)], [(12, 4), (20, 3)]],
            [[(2, 1), (7, 4)], [(9, 3), (17, 1)], [(13, 1), (21, 4)]],
            [[(3, 4), (6, 1)], [(10, 1), (18, 2)], [(14, 2), (22, 4)]],
            [[(4, 2), (0, 1)], [(11, 3), (19, 2)], [(15, 1), (23, 3)]],
        ];
        if !(1..ROLES.len()).contains(&role) {
            return vec![];
        }
        let mut leads = Vec::new();
        let mut reserves = Vec::new();
        for (track, pair) in POOL[role - 1].iter().enumerate() {
            let mut first = true;
            for &(name, other) in pair {
                if self.team.iter().any(|p| p.name == name) {
                    continue;
                }
                let old = self.alumni.iter().find(|a| a.person.name == name);
                let fee = HIRE[role] + [0, 550, 1600][track];
                let person = if let Some(a) = old {
                    if self.day < a.departed + 30 || a.person.role != role {
                        continue;
                    }
                    a.person.clone()
                } else {
                    let mut career = Career::default();
                    match track {
                        0 => career.xp[other] = 15,
                        1 => {
                            career.ranks[other - 1] = 1;
                            career.premium = 10;
                        }
                        _ => {
                            career.ranks[other - 1] = 1;
                            career.xp[other] = 23;
                            career.premium = 29;
                        }
                    }
                    Person {
                        name,
                        role,
                        level: if track == 2 { 2 } else { 1 },
                        course: 0,
                        career,
                    }
                };
                let candidate = Applicant {
                    person,
                    fee,
                    track,
                    returning: old.is_some(),
                };
                if first {
                    leads.push(candidate)
                } else {
                    reserves.push(candidate)
                }
                first = false;
            }
        }
        leads.extend(reserves.into_iter().take(TRACKS.len() - leads.len()));
        leads
    }
    pub fn applicant(&self, role: usize, slot: usize) -> Option<Applicant> {
        self.shortlist(role).into_iter().nth(slot)
    }
    pub fn recruit(&mut self, role: usize, slot: usize) -> Outcome {
        if self.team.len() >= DESKS[self.office] {
            return Err("Move to a larger office first.".into());
        }
        let Applicant { person, fee, .. } = self
            .applicant(role, slot)
            .ok_or("Choose an available applicant.")?;
        self.spend(fee)?;
        self.alumni.retain(|a| a.person.name != person.name);
        let label = format!(
            "{} joined as {} for ${}/day.",
            NAMES[person.name],
            ROLES[role],
            person.salary()
        );
        self.team.push(person);
        Ok(self.note(label))
    }
    /// A former employee keeps all skills and their last outside offer.
    /// An immediate rehire must not bypass a pay request.
    pub(crate) fn part_ways(&mut self, i: usize) -> Person {
        let mut person = self.team.remove(i);
        while let Some(raise) = person.requested_raise() {
            person.career.premium += raise;
            person.career.reviews += 1;
        }
        self.alumni.push(Alumnus {
            person: person.clone(),
            departed: self.day,
        });
        person
    }
    pub fn valid_alumni(&self) -> bool {
        self.alumni.len() < NAMES.len()
            && self.alumni.iter().enumerate().all(|(i, a)| {
                let p = &a.person;
                p.name < NAMES.len()
                    && p.role != 0
                    && p.course == 0
                    && p.valid_career()
                    && (1..=self.day).contains(&a.departed)
                    && !self.team.iter().any(|e| e.name == p.name)
                    && !self.alumni[..i]
                        .iter()
                        .any(|other| other.person.name == p.name)
            })
    }
    pub fn hire(&mut self, role: usize) -> Outcome {
        self.recruit(role, 0)
    }
    pub fn course_days(&self) -> i32 {
        if self.fitout[0] { 3 } else { 5 }
    }
    pub fn teach(&mut self, i: usize) -> Outcome {
        let p = self.team.get(i).ok_or("Choose a staff member.")?;
        self.train_skill(i, p.role)
    }
    pub fn train_skill(&mut self, i: usize, skill: usize) -> Outcome {
        let p = self.team.get(i).ok_or("Choose a staff member.")?;
        if self.staff_busy(p.name) {
            return Err("Finish their current assignment or absence first.".into());
        }
        self.book_course(i, skill)
    }

    fn book_course(&mut self, i: usize, skill: usize) -> Outcome {
        let p = &self.team[i];
        let price = p.course_price(skill).ok_or("Course unavailable.")?;
        let name = p.name;
        self.spend(price)?;
        let days = self.course_days();
        self.team[i].course = days;
        self.team[i].career.studying = Some(skill);
        self.assignments.courses[name] = days;
        Ok(self.note(format!(
            "{} is studying {} off site until day {}.",
            NAMES[name],
            SKILLS[skill],
            self.day + days
        )))
    }
    pub fn visit_lock(&self, visit: Visit) -> Option<String> {
        let founder = &self.team[0];
        if self.staff_busy(founder.name) {
            return Some("Founder is busy".into());
        }
        if self.day < founder.career.next_invite {
            return Some(format!("Next invite on day {}", founder.career.next_invite));
        }
        if self.completed() < if visit == Visit::Conference { 1 } else { 3 } {
            return Some(
                if visit == Visit::Conference {
                    "Pass a brief"
                } else {
                    "Pass 3 briefs"
                }
                .into(),
            );
        }
        if visit == Visit::Press && self.rep >= 100 {
            return Some("Reputation at 100".into());
        }
        if self.cash < visit.cost() {
            return Some("Need $320".into());
        }
        None
    }
    pub fn visit(&mut self, visit: Visit) -> Outcome {
        if let Some(reason) = self.visit_lock(visit) {
            return Err(reason);
        }
        self.spend(visit.cost())?;
        let founder = &mut self.team[0];
        founder.course = visit.days();
        founder.career.visit = Some(visit);
        founder.career.next_invite = self.day + if visit == Visit::Conference { 30 } else { 20 };
        Ok(self.note(format!(
            "{} booked. Your founder returns on day {}.",
            visit.label(),
            self.day + visit.days()
        )))
    }
    pub fn pay_due(&self) -> Option<usize> {
        self.team
            .iter()
            .position(|p| p.requested_raise().is_some() && !self.committed(p.name))
    }
    pub fn sponsor_course(&mut self, i: usize) -> Outcome {
        let p = self.team.get(i).ok_or("Choose a team member.")?;
        let offer = p.course_offer().ok_or("No course offer.")?;
        if self.committed(p.name) {
            return Err("Finish the assignment first.".into());
        }
        // A failed tuition payment must leave the original offer outstanding.
        self.book_course(i, offer.skill)?;
        let p = &mut self.team[i];
        p.career.premium += offer.raise;
        p.career.reviews += 1;
        let message = format!(
            "{} stayed for +${}/day and a {} course. Returns on day {}.",
            NAMES[p.name],
            offer.raise,
            SKILLS[offer.skill],
            self.day + p.course
        );
        Ok(self.note(message))
    }

    pub fn match_all_offers(&mut self) -> Outcome {
        let before = self.payroll();
        if self.pay_due().is_none() {
            return Err("No pay requests.".into());
        }
        while let Some(i) = self.pay_due() {
            self.settle_pay(i, true)?;
        }
        Ok(format!(
            "Matched all offers. Payroll increased by ${} per day.",
            self.payroll() - before
        ))
    }
    pub fn settle_pay(&mut self, i: usize, retain: bool) -> Outcome {
        let p = self.team.get(i).ok_or("Choose a team member.")?;
        let raise = p.requested_raise().ok_or("No pay request.")?;
        if self.committed(p.name) {
            return Err("Finish the assignment first.".into());
        }
        let name = NAMES[p.name];
        if retain {
            let p = &mut self.team[i];
            p.career.premium += raise;
            p.career.reviews += 1;
            Ok(self.note(format!(
                "{name} accepted ${}/day and stayed.",
                self.team[i].salary()
            )))
        } else {
            self.part_ways(i);
            Ok(self.note(format!("{name} took another offer. A desk is free.")))
        }
    }
    pub(crate) fn advance_careers(&mut self) {
        for i in 0..self.team.len() {
            let p = &mut self.team[i];
            if p.course == 0 {
                continue;
            }
            p.course -= 1;
            if p.course > 0 {
                continue;
            }
            self.assignments.courses[p.name] = 0;
            let label = NAMES[p.name];
            if let Some(v) = p.career.visit.take() {
                let before = self.rep;
                match v {
                    Visit::Conference => {
                        self.science += 1;
                        self.change_reputation(Reason::Conference);
                    }
                    Visit::Press => self.change_reputation(Reason::Interview),
                }
                self.note(format!(
                    "{label} returned from {}. +{} reputation{}.",
                    v.label(),
                    self.rep - before,
                    if v == Visit::Conference {
                        " and 1 RP"
                    } else {
                        ""
                    }
                ));
            } else {
                let s = p.career.studying.take().unwrap_or(p.role);
                p.promote(s);
                let rank = p.rank(s);
                self.note(format!(
                    "{label} finished a course. {} reached rank {rank}.",
                    SKILLS[s]
                ));
            }
        }
    }
    /// Credit days actually worked, including a person's own specialty.
    /// A single long project can't teach an entire discipline. Reassigning
    /// someone who joined just before shipping gives them no free practice.
    pub(crate) fn practice(&mut self, staff: crate::work::Staff, field: usize, days: u16) {
        self.practice_since(staff, field, days.min(MAX_PRACTICE_DAYS), 0)
    }
    pub(crate) fn practice_since(
        &mut self,
        staff: crate::work::Staff,
        field: usize,
        total: u16,
        credited: u16,
    ) {
        let days = total.saturating_sub(credited);
        let extra = total.div_ceil(2).saturating_sub(credited.div_ceil(2));
        if staff == 0 || days == 0 {
            return;
        }
        let mut messages = Vec::new();
        for p in &mut self.team {
            if staff & (1 << p.name) == 0 {
                continue;
            }
            let role = p.role;
            for (s, amount) in [(role, days), (field, extra)] {
                if p.practice(s, amount) {
                    messages.push(format!(
                        "{} reached {} rank {} through practice.",
                        NAMES[p.name],
                        SKILLS[s],
                        p.rank(s)
                    ));
                }
            }
        }
        for msg in messages {
            self.note(msg);
        }
    }
}
