//! Choose one useful next action for the home card.
use super::*;

impl App {
    // First deliveries typically earn more research than a repeat job.
    // Display a concrete affordable choice even before the first release.
    fn research_job(&self) -> Option<usize> {
        let g = &self.g;
        ORDER
            .into_iter()
            .filter(|&i| {
                let plan = Plan {
                    kind: i,
                    curated: self.plan.curated,
                    deep: self.plan.deep,
                    ..Default::default()
                };
                g.lock(i).is_none() && g.setup(plan) <= g.cash && g.training_fit(&plan).fits()
            })
            .max_by_key(|&i| {
                (
                    g.reward(i),
                    !g.passed(i),
                    std::cmp::Reverse(BRIEFS[i].budget),
                )
            })
    }
    pub(in crate::ui) fn objective(&self) -> (String, String, &'static str, Action) {
        let g = &self.g;
        let i = g.goal();
        let b = &BRIEFS[i];
        let title = b.title.to_string();
        if g.contract_secured() {
            return (
                "Target secured".into(),
                format!(
                    "{} due on day {}. You can free up capacity for training or start another project.",
                    money(g.contract_award()),
                    g.deadline
                ),
                "View contract",
                Show(Contract),
            );
        }
        if g.won {
            let (_, score, days) = g.challenge();
            if g.contract_out_of_time() {
                return (
                    "Target out of reach".into(),
                    format!(
                        "Too few days left. Set aside up to {} for the fee on day {}. A new contract starts then.",
                        money(g.contract_penalty()),
                        g.deadline
                    ),
                    "View contract",
                    Show(Contract),
                );
            }
            return (
                title,
                format!(
                    "Host at {score}+ for {days} days by day {}. {}. {} of {days} days met. Award {}.",
                    g.deadline,
                    g.contract_condition(),
                    g.reliable_days,
                    money(g.contract_award())
                ),
                "View contract",
                Show(Contract),
            );
        }
        if g.cash < b.budget && g.net() < 0 {
            if let Some((p, q)) = self.planning_copy().repeat_for_cash() {
                return (
                    "Cover the bills".into(),
                    format!(
                        "Another {} license could net {} in {} days. Set aside {} to cover the run and check for incidents.",
                        BRIEFS[p.kind].title,
                        money(q.net()),
                        q.days,
                        money(q.reserve as i32)
                    ),
                    "Preview repeat job",
                    PreviewPlan(p),
                );
            }
            return ("Protect your cash".into(),"Check the daily bill and any spare equipment. A loan buys time if you can repay it before the interest drains your cash.".into(),"Check finances",Show(Ledger));
        }
        if i == 0 {
            return ("Your first model".into(),"Postbird needs a spam filter. Train on labeled emails and sell a license to fund your next project.".into(),"Choose a project",Show(Projects));
        }
        if let Some(index) = g.requires(i) {
            let tech = &TECH[index];
            if g.read_lock(index).is_none() {
                return (
                    title,
                    format!(
                        "Northline has published {}. Adopt it free to unlock new work.",
                        tech.name
                    ),
                    "Read paper",
                    Show(Paper(index)),
                );
            }
            if g.science < tech.price {
                let gap = tech.price - g.science;
                if let Some(job) = self.research_job() {
                    return (
                        "Earn research points".into(),
                        format!(
                            "{} needs {gap} more RP. Completing {} earns {} RP. Northline shares the method on day {}.",
                            tech.name,
                            BRIEFS[job].title,
                            g.reward(job),
                            self.g.paper_rival_day(index)
                        ),
                        if g.passed(job) {
                            "Find a repeat job"
                        } else {
                            "Plan this project"
                        },
                        Repeat(job),
                    );
                }
                return (
                    "Plan your research".into(),
                    format!(
                        "{} needs {gap} more RP. Complete a job to earn points or wait for Northline's paper on day {}. Daily costs continue.",
                        tech.name,
                        self.g.paper_rival_day(index)
                    ),
                    "Check paper options",
                    Show(Paper(index)),
                );
            }
            return (
                title,
                format!(
                    "Use {} in this job. Assign authors for {} RP or wait for the rival paper. {}",
                    tech.name, tech.price, tech.desc
                ),
                "Plan research",
                Show(Paper(index)),
            );
        }
        if g.program_ready(i) {
            let p = frontier_lab::development::program(i).unwrap();
            let state = g.progress(i).unwrap();
            return (
                title,
                format!(
                    "Test small prototypes first. Meet both targets for {} and {} before training the full model.",
                    p.axes[0].to_lowercase(),
                    p.axes[1].to_lowercase()
                ),
                if state.step == 0 {
                    "Run experiments"
                } else {
                    "Continue experiments"
                },
                Pilot(development::Command::Open(i)),
            );
        }
        if b.people > DESKS[g.office] {
            return (
                "Room to grow".into(),
                format!(
                    "{} needs {} people. Move to the {}. Secure daily API income before taking on higher rent.",
                    b.title,
                    b.people,
                    OFFICES[g.office + 1]
                ),
                "Expand your lab",
                Show(Build),
            );
        }
        if g.team.len() < b.people {
            return (
                title,
                format!(
                    "This job requires a team of {}. You have {}. Hire specialists or train staff to improve your scores.",
                    b.people,
                    g.team.len()
                ),
                "Meet candidates",
                Show(Team),
            );
        }
        if g.raw() < b.units {
            let ceiling = POWER
                .iter()
                .enumerate()
                .rev()
                .find(|&(j, _)| g.hardware_lock(j).is_none())
                .map_or(1, |(_, v)| *v);
            if g.needs_power(i) {
                return (
                    title,
                    format!(
                        "The server room reserves {} of {} kW. Increase power and cooling for a larger fleet.",
                        g.rack_demand(),
                        g.supply()
                    ),
                    "Upgrade the room",
                    Show(Power),
                );
            }
            if ceiling * (SLOTS[g.office] as i32) < b.units {
                let next = [3, 4, 5].into_iter().find(|&j| !g.tech[j]);
                if let Some(j) = next {
                    return (
                        "More powerful chips".into(),
                        format!(
                            "{} needs {} owned CU. Research {} to unlock higher-capacity hardware.",
                            b.title, b.units, TECH[j].name
                        ),
                        "Choose research",
                        Show(Research),
                    );
                }
            }
            return (
                title,
                format!(
                    "Install {} more compute units (CU). You own {} of {}. Rentals speed up training once you qualify.",
                    b.units - g.raw(),
                    g.raw(),
                    b.units
                ),
                "Shop for hardware",
                Show(Compute),
            );
        }
        if let Some(lock) = g.lock(i) {
            if let Some(a) = g.assignments.active {
                let mut returned = g.clone();
                returned.assignments.active = None;
                if returned.lock(i).is_none() {
                    let name = NAMES[a.person];
                    let task = frontier_lab::assignments::project(a.role).unwrap().name;
                    let day = g.day + a.days;
                    return (
                        title,
                        format!(
                            "{lock}. {name} returns from {task} on day {day}. Bills continue while you wait."
                        ),
                        "Wait for return",
                        AwaitStaff,
                    );
                }
            }
            return (
                title,
                format!(
                    "{lock}. Hire or train the right staff. People on courses contribute again once they return."
                ),
                "Check the team",
                Show(Team),
            );
        }
        let msg = if i == 3 {
            "Pass this job to earn a one-time $7,000 accessibility grant. Hosting the model can help cover a bigger office.".into()
        } else if b.safety > 0 {
            format!(
                "Target {} score and {} assurance. Train safety staff and plan for review costs. A failed trial stays private.",
                b.target, b.safety
            )
        } else {
            format!(
                "{} needs your help. {}. Aim for {} points. Finish on time for a bonus.",
                b.client,
                b.prompt.split('.').next().unwrap_or(b.title),
                b.target
            )
        };
        (title, msg, "Plan a project", Show(Projects))
    }
    pub(in crate::ui) fn next_staff_return(&self) -> Option<(i32, &'static str)> {
        let g = &self.g;
        g.team
            .iter()
            .enumerate()
            .filter_map(|(i, p)| {
                let days = p.course.max(g.assignment_days(i));
                (days > 0).then_some((days, NAMES[p.name]))
            })
            .min()
    }
}
