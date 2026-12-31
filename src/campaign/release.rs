//! Publish, host, open or license a completed run and settle its rewards.
use crate::{
    reputation::Reason,
    sim::{Game, Run},
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Channel {
    License,
    Host,
    Publication,
    Open,
}

impl Game {
    /// Northline's independent releases are optional targets. A later team
    /// can reuse Northline's evaluation suite instead of losing access.
    pub fn rival_day(&self, kind: usize) -> Option<i32> {
        match kind {
            8 => Some(42),
            2 => Some(48),
            15 => Some(60),
            3 => Some(72),
            14 => Some(98),
            16 => Some(123),
            4 => Some(200),
            5 => Some(260),
            17 => Some(330),
            6 => Some(395),
            7 => Some(490),
            9 => Some(575),
            10 => Some(685),
            11 => Some(805),
            12 => Some(955),
            13 => Some(1100),
            _ => None,
        }
    }
    pub fn study_discount(&self, add_study: bool) -> i32 {
        let papers = self.published.iter().filter(|&&v| v).count() + usize::from(add_study);
        3 * papers.min(8) as i32
    }
    pub fn discount(&self, kind: usize) -> i32 {
        let open = self.study_discount(false);
        let rival = self
            .rival_day(kind)
            .is_some_and(|d| self.day >= d && !self.first[kind]);
        open + 15 * i32::from(rival)
    }
    pub fn can_publish(&self, r: &Run) -> bool {
        r.plan.kind != 0 && !self.published[r.plan.kind] && r.passed()
    }
    pub fn publish_value(&self, r: &Run) -> i32 {
        self.payout(r) * 3 / 5
    }
    /// One universal prize, independent of the license, host or report choice.
    pub fn grant(&self, r: &Run) -> i32 {
        if r.plan.kind == 3 && r.passed() && !self.passed(3) {
            7000
        } else {
            0
        }
    }
    pub fn share(&mut self) -> crate::sim::Outcome {
        self.finish(Channel::Open)
    }
    pub fn publish(&mut self) -> crate::sim::Outcome {
        self.finish(Channel::Publication)
    }
    pub fn release(&mut self, host: bool) -> crate::sim::Outcome {
        self.finish(if host {
            Channel::Host
        } else {
            Channel::License
        })
    }
    fn finish(&mut self, channel: Channel) -> crate::sim::Outcome {
        let Some(r) = self.run.as_ref() else {
            return Err("No run.".into());
        };
        if r.phase() != 6 {
            return Err("Still training.".into());
        }
        let i = r.plan.kind;
        let score = r.score();
        let passed = r.passed();
        let b = r.brief();
        let report = b.safety > 0 && !passed;
        let open = channel == Channel::Open;
        let version =
            passed.then(|| crate::community::Version::from_run(r, self.day, self.shipped[i] + 1));
        let publish = channel == Channel::Publication;
        let royalty = if publish { self.study_royalty(r) } else { 0 };
        let host = channel == Channel::Host;
        let award = self.grant(r);
        let reward = self.reward(i) - i32::from(self.fitout[2] && !self.passed(i) && !passed)
            + 2 * i32::from(publish)
            + 3 * i32::from(open);
        let pay = award
            + match channel {
                Channel::Open => {
                    if !self.can_open(r) {
                        return Err("Open a passing, previously private model. Updates go through the library.".into());
                    }
                    self.open_grant(r)
                }
                Channel::Publication => {
                    if !self.can_publish(r) {
                        return Err("Publish a passed, previously unpublished study.".into());
                    }
                    self.publish_value(r)
                }
                Channel::Host => {
                    if !self.can_host(r) {
                        return Err(if report {
                            "This candidate cannot be hosted without approval.".into()
                        } else if !self.deployment_fit(&r.plan, r.student).fits() {
                            "Not enough GPU memory. Choose a license or upgrade the hardware."
                                .into()
                        } else {
                            "Retire an API before hosting a ninth model.".into()
                        });
                    }
                    self.payout(r) / 4
                }
                Channel::License => self.payout(r),
            };
        if host {
            self.apis.retain(|a| a.kind != i);
            self.unmonitored_age[i] = 0;
            self.apis.push(crate::sim::Api {
                kind: i,
                score,
                student: r.student,
                arch: r.plan.arch,
                compact: false,
                price: 1,
                age: 0,
            });
            self.inference[i] = self.tuning_for(r.plan);
        }
        if passed && !self.passed(i) && self.rival_day(i).is_some_and(|d| self.day < d) {
            self.first[i] = true;
            self.note(format!("First verified result for {}.", b.title));
        }
        if award > 0 {
            self.note("Earned the $7,000 accessibility grant.");
        }
        self.cash = self.cash.saturating_add(pay);
        self.change_reputation(if open {
            Reason::Shared(i)
        } else if publish {
            Reason::Study(i)
        } else if report {
            Reason::PrivateReport(i)
        } else if !passed {
            Reason::BelowTarget(i)
        } else if host {
            Reason::Hosted(i)
        } else {
            Reason::Licensed(i)
        });
        self.science += reward;
        self.shipped[i] += 1;
        self.best[i] = self.best[i].max(score);
        self.cleared[i] |= passed;
        if (self.company.target == Some(i) || i == 13) && passed {
            self.company.target = None;
        }
        self.published[i] |= publish;
        // Older saves predate publication and private-report channel flags.
        self.publications.resize(self.records.len(), false);
        self.reports.resize(self.records.len(), false);
        self.library
            .record(version, open, royalty, self.records.len());
        self.records.insert(0, (i, score, host, pay));
        self.publications.insert(0, publish);
        self.reports.insert(0, report);
        self.records.truncate(40);
        self.publications.truncate(40);
        self.reports.truncate(40);
        let first_asi = i == 13 && passed && !self.won;
        if first_asi {
            self.won = true;
            self.deadline = self.day + 60;
        }
        if passed {
            self.check_challenges(first_asi);
        }
        let done = self.run.take().expect("checked above");
        self.credit_model(i, done.staff, done.practice_days, done.credited_days);
        self.focus_decision();
        if publish {
            self.refresh_review_discounts();
        }
        let label = if open {
            "Open-sourced"
        } else if publish {
            "Published"
        } else if host {
            "Hosted"
        } else if report {
            "Reported"
        } else {
            "Licensed"
        };
        Ok(self.note(format!(
            "{label} {}. +${pay} and +{reward} research.",
            b.title
        )))
    }
}
