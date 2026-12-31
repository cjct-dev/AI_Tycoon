//! Incident forecasts and outcomes use the same targets as the calendar.
use super::{Game, Outcome, Run};
use crate::{catalog::INCIDENTS, reputation::Reason};

impl Game {
    pub(crate) const LABEL_PENALTY: i32 = 4;

    pub fn risk(&self) -> i32 {
        (12 + self.team.len() as i32 * 2
            + self.apis.len() as i32 * 4
            + if self.served() < self.load() { 18 } else { 0 }
            - self.skill(3) * 4
            - self.skill(4) * 2
            - 8 * self.tech[8] as i32)
            .clamp(5, 60)
    }
    pub fn event_cost(&self) -> i32 {
        if self.passed(12) {
            36_000
        } else if self.passed(10) {
            16_000
        } else if self.frontier_scale() {
            6_500
        } else {
            [250, 850, 2400][self.office]
        }
    }
    pub fn event_forecast(&self) -> Option<(i32, &'static str)> {
        let e = self.pending_event?;
        Some(((self.next_event - self.day).max(0), INCIDENTS.get(e)?.0))
    }
    /// A capped invitation or a break for an idle postgame team has no
    /// current decision. Keep the forecast in view in case that changes.
    fn would_skip(&self, event: usize) -> bool {
        match event {
            3 => self.won && self.run.is_none(),
            4 => self.rep == 100,
            9 => self.rep == 100 && self.tech.iter().all(|v| *v),
            _ => false,
        }
    }
    pub fn forecast_needs_attention(&self) -> bool {
        self.pending_event
            .is_some_and(|event| !self.would_skip(event))
    }

    /// Inspecting a job must never transfer its exposure to another one.
    /// Review trials first, then the largest training job. A project that
    /// has already shipped is no longer at risk.
    pub fn incident_target(&self, event: usize) -> Option<&Run> {
        if !matches!(event, 1 | 5 | 7 | 8 | 11) {
            return None;
        }
        self.jobs()
            .filter(|r| !matches!(event, 7 | 8 | 11) || r.brief().safety > 0)
            .filter(|r| event != 1 || !r.plan.curated || self.team_skill(r.staff, 1) < 4)
            .max_by_key(|r| (r.brief().safety, r.brief().units, r.plan.kind))
    }
    fn affected(&mut self, event: usize) -> Option<&mut Run> {
        let id = self.incident_target(event)?.plan.kind;
        self.run
            .iter_mut()
            .chain(&mut self.parallel)
            .find(|r| r.plan.kind == id)
    }
    fn draw_event(&mut self) -> usize {
        // A healthy lab gets more opportunities than crises. Select once at
        // forecast time, so a reload cannot reroll an unfavorable warning.
        let in_trial = self.jobs().any(|r| r.brief().safety > 0);
        let project = self.run.is_some();
        let options: &[usize] = if self.random() % 100 >= self.risk() as u32 + 44 {
            if in_trial {
                &[4, 7, 7, 9]
            } else if self.count() >= 2 {
                &[4, 9]
            } else {
                &[4]
            }
        } else if in_trial {
            &[0, 2, 6, 8, 8, 10, 11, 11]
        } else if self.passed(3) {
            &[0, 1, 2, 3, 5, 6, 10]
        } else {
            &[0, 1, 2, 3]
        };
        match options[self.random() as usize % options.len()] {
            1 | 5 if !project => 3,
            2 | 10 if self.apis.is_empty() => {
                if project {
                    1
                } else {
                    0
                }
            }
            e => e,
        }
    }
    pub(super) fn incidents(&mut self) {
        let warning = 4 + self.skill(3).min(4) + 4 * i32::from(self.tech[8]);
        if self.pending_event.is_none() && self.next_event - self.day <= warning {
            self.pending_event = Some(self.draw_event());
        }
        if self.day < self.next_event || self.paused() {
            return;
        }
        let e = self.pending_event.take().unwrap();
        self.next_event = self.day + 14 + (self.random() % 12) as i32;
        // Finishing a run, retiring a service or preparing staff can avert a
        // forecast incident before its scheduled day.
        if self.would_skip(e) {
            let reason = if e == 3 {
                "No project is running."
            } else {
                "Reputation is at its limit."
            };
            self.note(format!("{} skipped. {reason}", INCIDENTS[e].0));
            return;
        }
        let avoided = match e {
            0 => self.skill(4) >= 4 || self.benefit_days(4) > 0,
            1 => self.benefit_days(1) > 0 || self.incident_target(e).is_none(),
            2 => self.apis.is_empty() || self.tech[8] && self.apis.iter().all(|a| a.age < 60),
            5 => self.run.is_none(),
            8 if self.benefit_days(3) > 0 => true,
            7 | 8 | 11 => self.incident_target(e).is_none(),
            10 => self.apis.is_empty() || self.capacity() >= self.load() * 2,
            _ => false,
        };
        if avoided {
            self.note(format!("{} averted.", INCIDENTS[e].0));
        } else {
            self.event = Some(e);
        }
    }
    pub fn resolve(&mut self, pay: bool) -> Outcome {
        let Some(e) = self.event else {
            return Err("No event.".into());
        };
        if pay {
            self.spend(self.event_cost())?;
            match e {
                4 => self.change_reputation(Reason::Workshop),
                7 => {
                    if let Some(r) = self.affected(e) {
                        r.quality += 2;
                        r.assurance = (r.assurance + 4).min(99);
                    }
                }
                9 => {
                    self.science += 2;
                    self.change_reputation(Reason::Benchmark);
                }
                _ => (),
            }
        } else {
            match e {
                0 | 6 => self.throttle = 6,
                1 | 5 => {
                    if let Some(r) = self.affected(e) {
                        r.quality -= if e == 1 { Self::LABEL_PENALTY } else { 3 }
                    }
                }
                2 => {
                    self.change_reputation(Reason::Drift);
                    for a in &mut self.apis {
                        a.age += 40
                    }
                }
                3 | 11 => self.tired = 6,
                8 => {
                    if let Some(r) = self.affected(e) {
                        r.assurance = (r.assurance - 5).max(1)
                    }
                }
                10 => {
                    self.change_reputation(Reason::UptimePledge);
                    if let Some(a) = self.apis.last_mut() {
                        a.age += 30
                    }
                }
                _ => (),
            }
        }
        self.event = None;
        Ok(self.note(if pay { INCIDENTS[e].2 } else { INCIDENTS[e].3 }))
    }
    fn random(&mut self) -> u32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        self.seed >> 8
    }
}
