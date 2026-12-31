//! A license forecast includes paid checks and lab bills. A trial quotes
//! approval at the threshold, never a predicted post-council score.
use super::*;
use frontier_lab::training::TrialAdvice;

fn explain_advice(advice: TrialAdvice) -> (String, &'static str, Action) {
    use TrialAdvice::*;
    match advice {
        Draft(p) => (
            format!("This plan falls short. Try {}.", draft_details(p)),
            "Preview suggested draft",
            PreviewPlan(p),
        ),
        Labels => (
            "No passing draft yet. A Label audit adds 3 score to curated runs for 20 days.".into(),
            "Staff projects   /   Label audit",
            Show(SideProjects),
        ),
        Preflight => (
            "No passing draft yet. A Safety preflight adds 4 assurance for 20 days.".into(),
            "Staff projects   /   Safety preflight",
            Show(SideProjects),
        ),
        Station => (
            "Reviews need stronger evidence. An Audit station adds 3 assurance to new runs.".into(),
            "Build   /   Audit station",
            Show(Build),
        ),
        Skill(role) => (
            format!(
                "No passing draft with this crew. Improve {} through training or practice.",
                frontier_lab::careers::SKILLS[role]
            ),
            "Develop team",
            Show(Team),
        ),
        Hardware => (
            "This draft cannot pass. Check memory for the other designs.".into(),
            "Check GPU memory",
            Show(Memory),
        ),
    }
}

fn metric(c: &mut Canvas, bounds: (i32, i32), label: &str, value: &str, note: &str, ink: Color) {
    let (x, w) = bounds;
    if x > LEFT {
        c.rect(x, 515, 1, 60, BORDER);
    }
    c.fit(x + 14, 507, w - 20, 1, label, MUTED);
    c.fit(x + 14, 528, w - 20, 5, value, ink);
    c.fit(x + 14, 557, w - 20, 1, note, MUTED);
}

impl App {
    fn project_numbers(&self, c: &mut Canvas, fit: Placement, quote: Option<&Forecast>) {
        let p = self.plan;
        let g = &self.g;
        let b = &BRIEFS[p.kind];
        let trial = b.safety > 0;
        if let Some(audit) = quote.and_then(|q| q.rescue) {
            c.fit(
                LEFT,
                473,
                555,
                2,
                &format!(
                    "Needs {} and a {} audit to pass",
                    audit.review,
                    money(audit.fee)
                ),
                GOLD,
            );
        } else if trial && quote.is_some() && (11..=13).contains(&p.kind) {
            let paths = g.trial_paths(p, None);
            let tone = match paths.count {
                0 => RED,
                1 => GOLD,
                _ => NAVY,
            };
            let label = format!(
                "Starting scores   /   {} of {} review paths can pass with audit",
                paths.count, paths.total
            );
            c.fit(LEFT, 473, 555, 2, &label, tone);
        } else {
            let caption = if !fit.fits() {
                "Preview   /   More memory needed"
            } else if quote.is_none() {
                "Preview   /   Requirements"
            } else if trial {
                "Starting scores   /   Budget includes paid review"
            } else {
                "Forecast with paid review"
            };
            c.text(LEFT, 473, 2, caption, NAVY);
        }
        c.round(Rect(LEFT, 500, WIDTH, 84), 13, INSET);

        let cols = if trial { 5 } else { 4 };
        let cell = |index| (LEFT + WIDTH * index / cols, WIDTH / cols);
        let start = g.quality(p);
        if trial {
            let assurance = g.assurance(p);
            metric(
                c,
                cell(0),
                "Score",
                &start.to_string(),
                &format!("Target {}", b.target),
                NAVY,
            );
            metric(
                c,
                cell(1),
                "Assurance",
                &assurance.to_string(),
                &format!("Target {}", b.safety),
                NAVY,
            );
        } else if let Some(q) = quote {
            metric(
                c,
                cell(0),
                "Score / target",
                &format!("{} / {}", q.score, b.target),
                &format!("Starts at {start}"),
                if q.can_pass { MINT } else { RED },
            );
        } else {
            metric(
                c,
                cell(0),
                "Starting score",
                &start.to_string(),
                &format!("Target {}", b.target),
                NAVY,
            );
        }

        let Some(quote) = quote else {
            metric(
                c,
                cell(cols - 3),
                "Setup",
                &money(self.g.setup(p)),
                "Before reviews",
                NAVY,
            );
            metric(
                c,
                cell(cols - 2),
                "Need per GPU",
                &mb(fit.per_device),
                &format!(
                    "{} GPU{}",
                    fit.shards,
                    if fit.shards == 1 { "" } else { "s" }
                ),
                if fit.fits() { NAVY } else { RED },
            );
            metric(
                c,
                cell(cols - 1),
                "Have per GPU",
                &mb(fit.available),
                "Installed",
                NAVY,
            );
            return;
        };

        let due = g.due(p);
        let finish = g.day + quote.days;
        metric(
            c,
            cell(cols - 3),
            if g.pursuing_contract() && p.kind == g.goal() {
                "License date"
            } else {
                "Finish"
            },
            &format!("Day {finish}"),
            &if finish > due {
                format!("Due day {due}, late")
            } else {
                format!("Due day {due}")
            },
            if finish > due { RED } else { NAVY },
        );
        metric(
            c,
            cell(cols - 2),
            "Cash needed",
            &reserve(quote),
            &if trial {
                format!("Checks {}", money(quote.checks))
            } else {
                format!("Review {}", money(quote.checks))
            },
            if quote.reserve > i64::from(g.cash) {
                RED
            } else {
                NAVY
            },
        );
        let source = if trial && !quote.can_pass {
            "Report"
        } else if p.kind == 3 && !g.passed(3) && quote.can_pass {
            "With grant"
        } else if trial {
            "On pass"
        } else {
            "License"
        };
        metric(
            c,
            cell(cols - 1),
            "Net from start",
            &delta(quote.net()),
            &format!("{source} {}", money(quote.offer)),
            if quote.net() < 0 { RED } else { MINT },
        );
    }

    // The highlighted option has no effect until clicked. Compare only
    // changed terms against the visible plan while its numbers stay put.
    fn option_preview(&self, current: &Forecast) -> Option<(String, Color)> {
        let p = self.plan;
        let (other, label) = match self.hot? {
            Data(curated) if curated != p.curated => (
                Plan { curated, ..p },
                if curated { "Curated" } else { "Basic" },
            ),
            Deep(deep) if deep != p.deep => (
                Plan { deep, ..p },
                if deep { "Extended" } else { "Standard" },
            ),
            Architecture(arch) if arch != p.arch => {
                let other = Plan { arch, ..p };
                (other, other.design().name)
            }
            _ => return None,
        };
        if !self.g.training_fit(&other).fits() {
            return Some((
                format!("{label} needs more GPU memory than you have."),
                GOLD,
            ));
        }
        let q = self.g.forecast(other);
        let days = q.days - current.days;
        let timing = if days == 0 {
            "Same finish".to_owned()
        } else {
            let unit = if days.abs() == 1 { "day" } else { "days" };
            format!("{days:+} {unit}")
        };
        let change = if q.rescue.is_some() && current.rescue.is_none() {
            "    /    Needs audit"
        } else if q.rescue.is_none() && current.rescue.is_some() && q.can_pass {
            "    /    No audit"
        } else if q.can_pass == current.can_pass {
            ""
        } else if q.can_pass {
            "    /    Can pass"
        } else {
            "    /    Falls short"
        };
        Some((
            format!(
                "{label}    /    Setup {}    /    {timing}    /    Net change {}{change}",
                delta(q.setup - current.setup),
                delta(q.net() - current.net())
            ),
            SKY,
        ))
    }

    fn project_unlock(&self) -> (&'static str, Action) {
        let g = &self.g;
        let i = self.plan.kind;
        let b = &BRIEFS[i];
        if g.jobs().count() >= MAX_RUNS {
            ("View active projects", Show(Work))
        } else if g.missing_domain(i).is_some_and(|group| group.len() > 1) {
            ("Choose a prerequisite", Show(Roadmap))
        } else if let Some(id) = g.prerequisite(i) {
            ("View prerequisite", Select(id))
        } else if let Some(id) = g.requires(i) {
            ("Open research paper", Show(Paper(id)))
        } else if g.program_ready(i) {
            ("Run experiments", Pilot(development::Command::Open(i)))
        } else if b.people > DESKS[g.office] {
            ("Expand office", Show(Build))
        } else if g.team.len() < b.people {
            ("Hire specialists", Show(Team))
        } else if g.needs_power(i) {
            ("Upgrade power & cooling", Show(Power))
        } else if g.raw() < b.units {
            ("Shop for compute", Show(Compute))
        } else if g.team_lock(i, g.idle_staff()).is_none() {
            ("Assign team", Show(Crew(None)))
        } else if (g.idle_staff().count_ones() as usize) < b.people || g.jobs().next().is_some() {
            ("View assignments", Show(Work))
        } else {
            ("Manage team", Show(Team))
        }
    }

    pub(super) fn project_estimate(&mut self, c: &mut Canvas, fit: Placement) {
        self.project_link(
            c,
            Rect(1092, 465, 177, 34),
            "Compare runs",
            ComparePlans,
            SKY,
        );
        let plan = self.plan;
        let g = &self.g;
        let i = plan.kind;
        let b = &BRIEFS[i];
        let lock = g.lock(i);
        let forecast = (lock.is_none() && fit.fits()).then(|| g.forecast(plan));
        self.project_numbers(c, fit, forecast.as_ref());
        let primary = Rect(945, 640, 324, 57);
        let Some(forecast) = forecast else {
            let (label, action, reason, tone) = if let Some(why) = lock {
                let (label, action) = self.project_unlock();
                (label, action, why, SKY)
            } else {
                (
                    "Check GPU memory",
                    Show(Memory),
                    "Choose a smaller design or add memory.".to_owned(),
                    GOLD,
                )
            };
            c.text(LEFT, 639, 1, "To unlock this project", MUTED);
            c.fit(LEFT, 667, 410, 4, &reason, NAVY);
            self.button(c, primary, label, action, tone);
            return;
        };

        let goal = g.goal();
        let days = forecast.days;
        let net = forecast.net();
        let late = g.day + days > g.due(plan);
        let delay = g.project_delay(plan);
        let at_risk = delay.is_some_and(|d| d.misses_deadline());
        let contract = g.contract_targets(plan);
        let wrong_design = contract.is_some_and(|t| t.full.is_none() && t.student.is_none());
        let partner = g.pursuing_contract() && goal != i && g.contract_project() == i;
        let required = contract.or_else(|| {
            partner.then_some(frontier_lab::contracts::ContractTargets {
                full: Some(b.target),
                student: None,
            })
        });
        let service = required.and_then(|t| g.earliest_service(plan, t));
        let short_score = !wrong_design && required.is_some() && service.is_none();
        let last = g.deadline - (g.challenge().2 - g.reliable_days);
        let waiting = g.pursuing_contract() && !g.contract_ready();
        let late_service = waiting && service.is_some_and(|s| s.day > last);
        let short_cash = service.is_some_and(|s| s.reserve > i64::from(g.cash));

        // Name the most important consequence, then keep any disruption to
        // existing services and projects visible alongside the launch action.
        let blocked_trial = b.safety > 0 && !forecast.can_pass && required.is_none();
        let advice = if !blocked_trial {
            None
        } else if self.explain_approval {
            g.trial_advice(plan).map(explain_advice)
        } else {
            Some((
                "This plan falls short after reviews. Compare the score and assurance targets."
                    .to_owned(),
                "Ask the team for a hint",
                ExplainApproval,
            ))
        };
        let spare = i64::from(g.cash) - forecast.reserve;
        let fragile = spare >= 0 && spare < i64::from(g.cash_buffer());
        let tip = if let Some(warn) = forecast.runway_warning(g) {
            Some((warn, RED))
        } else if short_score {
            Some((
                "Even paid checks miss the contract. Try another design, team or training plan."
                    .into(),
                RED,
            ))
        } else if late_service {
            Some((
                format!("This API must be ready by day {last}. Try a faster plan."),
                RED,
            ))
        } else if let Some(s) = service.filter(|_| short_cash) {
            Some((
                format!(
                    "About ${} short for the fastest qualifying route. Check Finances.",
                    s.reserve - i64::from(g.cash)
                ),
                RED,
            ))
        } else if let Some(targets) = contract {
            Some((
                contract_help::plan(g, targets),
                if wrong_design { RED } else { NAVY },
            ))
        } else if partner {
            Some((
                format!(
                    "Host this model at {}+ alongside a fresh {} API.",
                    b.target, BRIEFS[goal].title
                ),
                NAVY,
            ))
        } else if let Some((reason, _, _)) = &advice {
            Some((reason.clone(), RED))
        } else if !forecast.can_pass {
            Some((
                format!(
                    "A paid review falls {} points short. Compare runs or train your team.",
                    b.target - forecast.score
                ),
                RED,
            ))
        } else if forecast.rescue.is_some() {
            Some(("The budget includes one extra audit. Order it at release for +5 score and +12 assurance.".into(), GOLD))
        } else if fragile {
            Some((
                format!(
                    "Only {} spare. Keep {} for a setback and two days of bills.",
                    money(spare as i32),
                    money(g.cash_buffer())
                ),
                GOLD,
            ))
        } else if plan.overfit_gap() > 0 {
            Some((plan.training_hint().to_owned(), GOLD))
        } else if forecast.short_days > 0 || forecast.swapping_days > 0 {
            // The finish date and net already flag a delayed or losing plan.
            // Give service interruptions the full line in this case.
            None
        } else if late {
            Some((
                "A late license pays 85% of the fee. Finishing on time pays 110%.".into(),
                GOLD,
            ))
        } else if net < 0 {
            Some((
                "The license would lose money. Compare runs or try a cheaper design.".into(),
                GOLD,
            ))
        } else if i == 3 && !g.passed(3) {
            Some((
                "Your first pass includes a $7,000 accessibility grant with any release.".into(),
                NAVY,
            ))
        } else if (11..=13).contains(&i) {
            Some(("Approval depends on your reviews. An independent audit adds 5 score and 12 assurance.".into(), NAVY))
        } else if g.shipped[i] > 0 {
            Some((
                "Repeat fees decline. Rehosting replaces the existing API and restores demand."
                    .into(),
                MUTED,
            ))
        } else {
            None
        };
        let short = forecast.short_days;
        let swaps = forecast.swapping_days;
        let disruption = match (short > 0, swaps > 0) {
            (true, true) => Some((
                format!(
                    "Missed API requests for {short}d (-1 reputation/day). Shared GPUs slow training for {swaps}d."
                ),
                RED,
            )),
            (true, false) => Some((
                format!(
                    "Missed requests for {short} days cost API income and 1 reputation per day."
                ),
                RED,
            )),
            (false, true) => Some((
                format!(
                    "Shared memory slows training for {swaps} days. Stagger projects or add GPU memory."
                ),
                GOLD,
            )),
            _ => None,
        };
        let secondary = disruption.or_else(|| self.option_preview(&forecast));
        let mut line = if tip.is_some() && secondary.is_some() {
            589
        } else {
            598
        };
        for (notice, tone) in [tip, secondary].into_iter().flatten() {
            c.fit(LEFT, line, WIDTH, 2, &notice, tone);
            line += 23;
        }

        let demand = g.license_demand(i, g.day + days);
        let extra = if let Some(d) = delay {
            Some((
                format!(
                    "{} slips from day {} to {} (due {})",
                    BRIEFS[d.kind].title, d.before, d.after, d.due
                ),
                if at_risk { RED } else { NAVY },
            ))
        } else if let Some(s) = service.filter(|_| waiting) {
            Some((
                format!("API day {}    /    Needed by {last}", s.day),
                if late_service { RED } else { NAVY },
            ))
        } else if let Some(day) = demand.recovers {
            Some((
                format!(
                    "Repeat fee {}%    /    {}% on day {day}",
                    demand.percent, demand.usual
                ),
                GOLD,
            ))
        } else {
            g.rival_day(i).map(|day| {
                (
                    if g.first[i] {
                        "You beat Northline to release".into()
                    } else if g.day >= day {
                        "Northline shared its tests".into()
                    } else {
                        format!("Beat Northline before day {day}")
                    },
                    NAVY,
                )
            })
        };
        let footer = if let Some(s) = service.filter(|_| waiting) {
            contract_help::timing(s, delay.is_some())
        } else if g.discount(i) > 0 {
            format!(
                "~{days} days    /    {} RP    /    {}% off reviews",
                g.reward(i),
                g.discount(i)
            )
        } else {
            format!("~{days} days    /    {} research points", g.reward(i))
        };
        let risk = fragile
            || at_risk
            || wrong_design
            || short_score
            || late_service
            || short_cash
            || net < 0
            || short > 0
            || !forecast.can_pass
            || forecast.reserve > i64::from(g.cash);
        let (button, action, color) = if g.cash < g.setup(plan) {
            ("Check finances".into(), Show(Ledger), GOLD)
        } else if risk {
            (
                format!("Start anyway     {}", money(g.setup(plan))),
                Start,
                GOLD,
            )
        } else {
            (
                format!("Start run     {}", money(g.setup(plan))),
                Start,
                MINT,
            )
        };
        if let Some((_, label, link)) = advice {
            self.button(c, Rect(LEFT, 644, 401, 49), label, link, BOX);
        } else if let Some((status, ink)) = extra {
            c.fit(LEFT, 641, 410, 2, &status, ink);
            c.fit(LEFT, 671, 410, 2, &footer, MUTED);
        } else {
            c.fit(LEFT, 657, 410, 3, &footer, NAVY);
        }

        self.button(c, primary, &button, action, color);
    }
}
