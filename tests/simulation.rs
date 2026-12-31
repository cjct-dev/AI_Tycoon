//! Tests use the same game actions as the client. The campaign walk-through
//! starts with the real founder, opening cash and GPU at the ordinary prices.
mod endpoints;
mod pilots;
use frontier_lab::development::Assistant;
use frontier_lab::{catalog::*, contracts::Requirement, serving::API_LIMIT, sim::*};

fn plan(kind: usize) -> Plan {
    Plan {
        kind,
        curated: true,
        deep: matches!(kind, 6 | 7 | 9..=13),
        arch: 0,
        recipe: 0,
    }
}

fn retain(g: &mut Game) {
    while let Some(i) = g.pay_due() {
        g.settle_pay(i, true).unwrap();
    }
}
fn next_day(g: &mut Game) {
    retain(g);
    g.tick();
    retain(g);
    if let Some(event) = g.event {
        let needs_response = match event {
            0 | 1 | 5 | 8 | 11 => true,
            2 | 6 | 10 => g.won || g.income() > g.event_cost() / 6,
            _ => false,
        };
        // The incident dialog permits a bridge loan when cash is short.
        // A late regression can invalidate a trial during its final audit.
        if event == 8
            && g.debt == 0
            && g.cash <= g.event_cost() + 3 * g.expenses()
            && g.jobs().any(|r| r.audit)
        {
            g.finance().unwrap();
        }
        // Protecting evidence during an audit can decide the entire release.
        let can_cover = if event == 8 {
            g.cash > g.event_cost() + 3 * g.expenses()
        } else {
            g.cash > 2 * g.event_cost()
        };
        g.resolve(needs_response && can_cover).unwrap();
    }
    assert!(
        g.cash >= 0,
        "Cash depleted on day {}. Last activity {:?}",
        g.day,
        g.log[0]
    );
}

/// Compare the available paths. No paid release may bypass a required audit.
fn finish_training(g: &mut Game) {
    finish_variant(g, false)
}
fn finish_variant(g: &mut Game, student: bool) {
    for _ in 0..400 {
        let r = g.run.as_ref().unwrap();
        if r.post_review {
            g.post_train(student).unwrap();
        } else if r.decision {
            let fund = if r.brief().safety == 0 {
                true
            } else {
                let [free, paid] = g.review_outcomes().unwrap();
                paid && !(free && r.plan.kind == 11 && r.round == 1)
            };
            if fund && g.offer_bridge() {
                g.finance().unwrap();
            }
            g.review(fund).unwrap();
        } else if r.phase() == 6 {
            if r.audit_required() || !r.passed() && g.tech[7] && !r.audit {
                if g.offer_bridge() {
                    g.finance().unwrap();
                }
                g.audit().unwrap();
            } else {
                return;
            }
        } else {
            next_day(g)
        }
    }
    panic!(
        "Training stalled on day {}. Kind {} phase {} load {} training {} CU.",
        g.day,
        g.run.as_ref().unwrap().plan.kind,
        g.run.as_ref().unwrap().phase(),
        g.load(),
        g.training()
    )
}
// Read a peer paper when public, otherwise assign available authors and
// pay the real clock, payroll and RP costs before manually publishing.
fn learn(g: &mut Game, id: usize) {
    study(g, id, false);
}
fn study(g: &mut Game, id: usize, public_only: bool) {
    if g.tech[id] {
        return;
    }
    if let Some(p) = TECH[id].parent {
        study(g, p, public_only);
    }
    let rival = frontier_lab::papers::TOPICS[id].rival;
    if public_only || g.day >= rival || g.science < TECH[id].price {
        while g.day < rival {
            next_day(g)
        }
        g.read_paper(id).unwrap();
    } else {
        let authors = g
            .team
            .iter()
            .filter(|p| !g.staff_busy(p.name))
            .take(3)
            .fold(0, |m, p| m | 1 << p.name);
        g.begin_paper(id, authors).unwrap();
        while g.paper_study(id).is_some() {
            next_day(g)
        }
        g.publish_paper(id).unwrap();
    }
    assert!(g.tech[id]);
}

fn qualify(g: &mut Game, kind: usize, design: usize) {
    let helper = if g.passed(10) {
        Assistant::Agent
    } else if g.passed(5) {
        Assistant::Code
    } else {
        Assistant::Off
    };
    while g.needs_program(kind) {
        let staff = g.pilot_team(kind);
        let method = pilots::choose(g, kind, staff, design);
        g.set_helper(helper).unwrap();
        if g.pilot_quote(kind, staff, method).unwrap().saved < 1 {
            g.set_helper(Assistant::Off).unwrap();
        }
        g.development.rent = g.raw() <= frontier_lab::development::pilot_units(kind);
        g.start_pilot(kind, staff, method)
            .unwrap_or_else(|s| panic!("{} day {} {s}", BRIEFS[kind].title, g.day));
        while g.development.active.is_some() {
            next_day(g);
        }
    }
    g.set_helper(Assistant::Off).unwrap();
}

/// Choose a fitting, forecasted route using the same comparisons as the player.
fn select_plan(g: &Game, kind: usize) -> Plan {
    let mut p = plan(kind);
    if frontier_lab::development::program(kind).is_none() {
        return p;
    }
    let mut candidates = Vec::new();
    for arch in 0..p.architectures().len() {
        p.arch = arch;
        for recipe in 0..p.recipes().len() {
            p.recipe = recipe;
            if !g.training_fit(&p).fits() {
                continue;
            }
            for deep in [false, true] {
                p.deep = deep;
                let q = g.forecast(p);
                if q.can_pass {
                    candidates.push(((q.days, q.setup), p));
                }
            }
        }
    }
    candidates.into_iter().min_by_key(|(cost,_)| *cost).unwrap_or_else(|| panic!(
        "No valid plan for {} on day {}, scores {} / {}, cash {}, validated {:?}, team {:?}",
        BRIEFS[kind].title, g.day, g.quality(plan(kind)), g.assurance(plan(kind)), g.cash, g.validated_design(kind),
        (0..5).map(|role| g.skill(role)).collect::<Vec<_>>()
    )).1
}

fn train_to_pass(g: &mut Game, kind: usize) {
    while let Some(technology) = g.requires(kind) {
        learn(g, technology);
    }
    qualify(g, kind, usize::from((10..=13).contains(&kind)));
    if (10..=13).contains(&kind) && g.benefit_days(1) == 0 {
        let index = g.team.iter().position(|p| p.role == 1).unwrap();
        g.assign(index).unwrap();
        while g.assignments.active.is_some() {
            next_day(g);
        }
    }
    // At high utilization choose the visible training reservation so old
    // endpoints cannot monopolize the machines for hundreds of days.
    g.priority = g.load() > g.capacity() / 2;
    let proposal = select_plan(g, kind);
    // Read the live quote after pilot work. Earlier API revenue can pay
    // for the job and borrowing before experiments costs 1% per day.
    let q = g.forecast(proposal);
    let reserve = q.reserve + i64::from(g.cash_buffer());
    // If setup and payroll fit, we can still borrow at a later review.
    let needs_early_credit = g.cash < q.setup + q.bills + g.cash_buffer();
    if (g.debt == 0 && i64::from(g.cash) < reserve && needs_early_credit)
        || (g.debt > 0 && i64::from(g.cash - g.debt) >= reserve)
    {
        g.finance().unwrap();
    }
    g.start(proposal)
        .unwrap_or_else(|s| panic!("{} on day {} {s}", BRIEFS[kind].title, g.day));
    finish_training(g);
    let r = g.run.as_ref().unwrap();
    assert!(
        r.passed(),
        "{:?} failed at score {} assurance {} on day {}, cash {}, recent activity {:?}",
        r.brief().title,
        r.score(),
        r.assurance,
        g.day,
        g.cash,
        &g.log[..g.log.len().min(14)]
    );
}
fn deliver(g: &mut Game, kind: usize, host: bool) {
    train_to_pass(g, kind);
    g.release(host).unwrap();
    retain(g);
    assert!(g.passed(kind));
}
fn train_staff(g: &mut Game) {
    for i in 0..g.team.len() {
        if g.team[i].level < 4 {
            g.teach(i).unwrap();
        }
    }
    for _ in 0..g.course_days() {
        next_day(g)
    }
}

// Buy time for research by licensing a model and then hosting its next version.
fn commercial(g: &mut Game, kind: usize) {
    deliver(g, kind, matches!(kind, 7 | 9..=12));
    if matches!(kind, 3 | 5) {
        deliver(g, kind, true);
    }
}

// Refresh the portfolio as demand shifts across the seventeen publications.
fn publish_studies(g: &mut Game, kind: usize) {
    if kind == 0 {
        deliver(g, kind, false);
        return;
    }
    if matches!(kind, 3 | 5 | 7 | 9..=12) {
        deliver(g, kind, true);
    }
    train_to_pass(g, kind);
    g.publish().unwrap();
    retain(g);
}

// Start with three licenses to pay for the first tower. Open those versions
// from the library and run the strongest services to finance subsequent releases.
fn open_source(g: &mut Game, kind: usize) {
    if matches!(kind, 0 | 1 | 8) {
        deliver(g, kind, false);
        g.open_archive(kind).unwrap();
        return;
    }
    if matches!(kind, 3 | 5 | 7 | 9..=12) {
        deliver(g, kind, true);
    }
    train_to_pass(g, kind);
    g.share().unwrap();
    retain(g);
}

fn lab_before_rsi(seed: u32, roles: [usize; 3], route: fn(&mut Game, usize)) -> Game {
    let mut g = Game {
        seed,
        ..Game::default()
    };
    route(&mut g, 0);
    route(&mut g, 1);
    g.hire(roles[0]).unwrap();
    g.buy(1, 0).unwrap();
    route(&mut g, 8);
    route(&mut g, 2);
    route(&mut g, 15);
    g.buy(1, 1).unwrap();
    route(&mut g, 3);
    route(&mut g, 14);
    route(&mut g, 16);

    learn(&mut g, 3);
    g.expand().unwrap();
    g.hire(roles[1]).unwrap();
    g.buy(2, 0).unwrap();
    route(&mut g, 4);
    g.hire(roles[2]).unwrap();
    g.buy(2, 1).unwrap();
    route(&mut g, 5);
    route(&mut g, 17);
    for tech in [4, 6, 7, 8] {
        learn(&mut g, tech);
    }

    g.expand().unwrap();
    g.hire(4).unwrap();
    g.buy(3, 0).unwrap();
    g.construct(3).unwrap();
    route(&mut g, 6);
    g.hire(1).unwrap();
    g.buy(3, 1).unwrap();
    train_staff(&mut g);
    route(&mut g, 7);
    assert!(!g.won);
    learn(&mut g, 5);
    g.buy(4, 0).unwrap();
    route(&mut g, 9);
    g.hire(3).unwrap();
    g.buy(5, 0).unwrap();
    train_staff(&mut g);
    route(&mut g, 10);
    g.upgrade_feed().unwrap();
    g.buy(5, 1).unwrap();
    g
}
fn climb(seed: u32, roles: [usize; 3], route: fn(&mut Game, usize)) -> Game {
    let mut g = lab_before_rsi(seed, roles, route);
    route(&mut g, 11);
    g.hire(2).unwrap();
    g.buy(4, 2).unwrap();
    train_staff(&mut g);
    route(&mut g, 12);
    assert!(!g.won);
    g.upgrade_feed().unwrap();
    g.buy(6, 2).unwrap();
    g.buy(4, 3).unwrap();
    route(&mut g, 13);
    if g.debt > 0 {
        g.finance().unwrap();
    }
    assert!(g.won);
    assert_eq!(g.completed(), BRIEFS.len());
    assert_eq!(g.debt, 0);
    g
}
#[test]
fn three_hiring_paths_can_reach_asi_and_finish_debt_free() {
    for roles in [[1, 2, 3], [2, 1, 3], [3, 2, 1]] {
        for seed in [0, 71, 1234, 7777] {
            let g = climb(seed, roles, commercial);
            assert_eq!(g.count(), BRIEFS.len() as i32 + 2);
        }
    }
}
#[test]
fn a_research_lab_can_publish_every_eligible_brief_and_stay_solvent() {
    let g = climb(1234, [1, 2, 3], publish_studies);
    assert_eq!(g.count(), BRIEFS.len() as i32 + 7);
    assert_eq!(g.apis.len(), 7);
    assert!(!g.published[0]);
    assert!(g.published[1..].iter().all(|&done| done));
    assert_eq!(g.discount(1), 24);
    assert!(g.records.len() == g.publications.len() && !g.reports.contains(&true));
}

#[test]
fn open_models_and_commercial_apis_can_coexist_across_the_whole_campaign() {
    let g = climb(1234, [1, 2, 3], open_source);
    assert_eq!(g.apis.len(), 7);
    assert_eq!(g.library.repositories.len(), BRIEFS.len());
    assert_eq!(g.library.models.len(), BRIEFS.len());
    assert!(g.library.valid(&g));
    assert!(g.library.downloads() > 0);
    assert!(g.published.iter().all(|&published| !published));
}

// Search brings in cash before the move, then image generation covers rent.
fn applications(g: &mut Game, kind: usize) {
    deliver(g, kind, matches!(kind, 16 | 17 | 7 | 9..=12));
}

#[test]
fn rotating_service_income_can_fund_the_campaign_without_replaying_any_brief() {
    let g = climb(1234, [1, 2, 3], applications);
    assert!(g.shipped.iter().all(|&n| n == 1));
    assert_eq!(g.apis.len(), 7);
}

#[test]
fn all_three_chapters_lead_to_agi_and_only_the_last_three_trials_require_audits() {
    assert_eq!(ORDER.len(), 3 * 6);
    let mut seen = [false; BRIEFS.len()];
    let mut previous_date = 0;
    for kind in ORDER {
        let brief = &BRIEFS[kind];
        assert!(!seen[kind]);
        assert!(
            brief
                .needs
                .iter()
                .all(|group| !group.is_empty() && group.iter().all(|&id| seen[id]))
        );
        if let Some(day) = Game::default().rival_day(kind) {
            assert!(day > previous_date);
            previous_date = day;
        }
        if kind == 12 {
            assert_eq!(brief.needs.len(), 4);
            assert!(brief.needs.iter().any(|group| group.len() > 1));
        }
        seen[kind] = true;
    }

    // None of the four extra application briefs inherits a late-game staff
    // or approval requirement merely because it has a higher save ID.
    let mut g = Game {
        office: 1,
        rigs: vec![3],
        cash: 1_000_000,
        next_event: 9_999,
        tech: [true; TECH.len()],
        best: [99; BRIEFS.len()],
        cleared: [true; BRIEFS.len()],
        ..Game::default()
    };
    for role in [1, 2, 4] {
        g.hire(role).unwrap();
    }
    assert_eq!(g.skill(3), 0);
    for p in &mut g.team {
        p.level = 3;
    }
    for kind in [14, 15, 16, 17] {
        let mut sample = g.clone();
        sample.best[kind] = 0;
        sample.cleared[kind] = false;
        assert_eq!(
            sample.prerequisite(12),
            None,
            "a missing optional brief has an alternative"
        );
        let mut p = plan(kind);
        assert_eq!(p.architectures().len(), 3);
        let load = p.load(false);
        p.arch = 1;
        assert!(p.load(false) < load);
        p.arch = 2;
        assert!(p.load(false) > load);
        qualify(&mut sample, kind, 2);
        sample.start(p).unwrap();
        let draft = sample.run.as_ref().unwrap();
        assert_ne!(draft.phase_note(), NOTES[0]);
        assert!(!draft.audit_required());
        wait_for_choice(&mut sample);
        if kind == 17 {
            sample.post_train(false).unwrap();
            wait_for_choice(&mut sample);
        }
        let r = sample.run.as_ref().unwrap();
        assert!(r.decision);
        assert!(r.review_effect(true).0 > r.review_effect(false).0);
        sample.review(true).unwrap();
        wait_for_choice(&mut sample);
        assert!(sample.run.as_ref().unwrap().passed());
        sample.release(false).unwrap();
        assert_eq!(sample.prerequisite(12), None);
    }
}

fn host_for_contract(g: &mut Game, p: Plan, student: bool) {
    if g.apis.len() == API_LIMIT && g.apis.iter().all(|a| a.kind != p.kind) {
        g.retire(0).unwrap();
    }
    g.start(p).unwrap();
    finish_variant(g, student);
    assert!(g.run.as_ref().unwrap().passed());
    g.release(true).unwrap();
    // A paired service may owe a raise before its second project starts.
    retain(g);
}

fn serve_contract(g: &mut Game) {
    use Requirement::*;
    let deadline = g.deadline;
    let (kind, target, required) = g.challenge();
    let rule = g.contract_requirement();
    let name = g.contract_name();
    let cycle = g.cycle;
    let mut p = plan(kind);
    // Additional preference comparisons meet later peak-season targets.
    if kind == 10 && target > 95 {
        p.recipe = 1;
    }
    assert_eq!(g.goal(), kind);
    match rule {
        Partner(other) => host_for_contract(g, plan(other), false),
        Design(arch) => p.arch = arch,
        _ => (),
    }
    host_for_contract(
        g,
        p,
        matches!(
            rule,
            Student | CompactStudent | LoadLimit(_) | Performance(Some(_))
        ),
    );
    let slot = g.apis.len() - 1;
    match rule {
        CompactStudent | LoadLimit(_) => {
            g.toggle_compact(slot).unwrap();
        }
        Budget => {
            g.cycle_price(slot).unwrap();
            g.cycle_price(slot).unwrap();
        }
        Performance(cap) => {
            if cap.is_some() {
                g.toggle_compact(slot).unwrap();
            }
            // Reuse client-specific speed targets. An inherited switch
            // can be actively harmful under a tighter compute budget.
            let switches: &[usize] = match (kind, cap) {
                (5, Some(_)) => &[1, 2], // Batching and KV cache
                (6, Some(_)) => &[0, 2], // Fusion and KV cache
                (9, Some(_)) => &[1, 5], // Batching and tensor parallelism
                (7 | 9, None) => &[0, 2, 4, 5],
                (10, None) => &[0, 1, 2, 5, 6],
                _ => panic!("Unexpected speed client {kind}"),
            };
            for (i, opt) in frontier_lab::serving::OPTIMIZATIONS.iter().enumerate() {
                if g.optimization_enabled(slot, i) != switches.contains(&i) {
                    learn(g, opt.tech);
                    g.toggle_optimization(slot, i).unwrap();
                }
            }
        }
        SpareCapacity => {
            while g.capacity() < 2 * g.load() {
                g.retire(0).unwrap();
            }
        }
        _ => (),
    }
    let api = g.apis.last().unwrap();
    assert!(
        api.score >= target,
        "{name} at cycle {cycle} needs {target} for model {kind}. Got {}",
        api.score
    );
    assert!(
        g.contract_ready(),
        "{cycle} {name}. {}",
        g.contract_status()
    );
    assert!(
        g.day + required - g.reliable_days <= deadline,
        "{cycle} {name} only has {} days left for {required} days of service",
        deadline - g.day,
    );
    while g.day < deadline {
        next_day(g)
    }
    assert_eq!(g.wins, cycle + 1, "Missed {name} in cycle {cycle}");
}

#[test]
fn a_mature_lab_can_meet_all_client_variants_over_2160_more_days() {
    let mut g = climb(1234, [1, 2, 3], commercial);
    let start = g.day;
    for _ in 0..36 {
        serve_contract(&mut g)
    }
    assert_eq!(g.day, start + 2160);
    assert_eq!(g.wins, 36);
}

#[test]
fn later_service_goals_also_work_after_gold() {
    let mut g = climb(1234, [1, 2, 3], commercial);
    for _ in 0..144 {
        serve_contract(&mut g);
    }
    assert_eq!(g.wins, 144);
}

/// A compact path through the graph. Speech and Code fund the jump
/// from a two-rack research floor to campus. No cheated cash, tech or staff.
fn focused_lab(seed: u32, public_only: bool) -> Game {
    let mut g = Game {
        seed,
        ..Game::default()
    };
    let ship = |g: &mut Game, kind| {
        while let Some(id) = g.requires(kind) {
            study(g, id, public_only);
        }
        if (9..=12).contains(&kind) {
            deliver(g, kind, false);
            deliver(g, kind, false);
        }
        commercial(g, kind);
    };
    ship(&mut g, 0);
    if public_only {
        // A repeat sale covers payroll while waiting for the first paper.
        ship(&mut g, 0);
        study(&mut g, 0, true);
    }
    g.hire(1).unwrap();
    g.buy(1, 0).unwrap();
    ship(&mut g, 15);
    g.buy(1, 1).unwrap();
    ship(&mut g, 3);
    study(&mut g, 3, public_only);
    g.expand().unwrap();
    g.hire(2).unwrap();
    g.buy(2, 0).unwrap();
    ship(&mut g, 4);
    g.hire(3).unwrap();
    g.buy(2, 1).unwrap();
    ship(&mut g, 5);
    study(&mut g, 4, public_only);
    // A slow public route can outlive both early service contracts.
    // Refresh the assistant when its income falls near the daily bill.
    while g.cash < 202_000 {
        if g.net() < 280 {
            deliver(&mut g, 5, true);
        } else if g.apis.last().is_some_and(|a| a.age > 45) {
            deliver(&mut g, 5, false);
        }
        assert!(
            g.net() > 0 && g.day < 800,
            "Public only {public_only}, day {} cash {} net {}, ages {:?}",
            g.day,
            g.cash,
            g.net(),
            g.apis.iter().map(|a| a.age).collect::<Vec<_>>()
        );
        next_day(&mut g);
    }
    g.expand().unwrap();
    g.hire(4).unwrap();
    g.buy(3, 0).unwrap();
    g.hire(1).unwrap();
    g.buy(3, 1).unwrap();
    train_staff(&mut g);
    g.buy(3, 2).unwrap();
    ship(&mut g, 9);
    study(&mut g, 5, public_only);
    g.buy(4, 0).unwrap();
    g.buy(1, 3).unwrap();
    g.hire(3).unwrap();
    train_staff(&mut g);
    ship(&mut g, 10);
    g.upgrade_feed().unwrap();
    g.buy(5, 0).unwrap();
    ship(&mut g, 11);
    g.hire(2).unwrap();
    g.buy(5, 1).unwrap();
    g.buy(4, 2).unwrap();
    train_staff(&mut g);
    ship(&mut g, 12);
    g.upgrade_feed().unwrap();
    g.buy(6, 2).unwrap();
    g.buy(4, 3).unwrap();
    ship(&mut g, 13);
    if g.debt > 0 {
        g.finance().unwrap();
    }
    assert!(g.won && g.debt == 0);
    assert_eq!(g.completed(), 10);
    assert_eq!(g.company.medals[1], g.day);
    assert_eq!(g.papers.published.iter().all(|&d| d == 0), public_only);
    g
}

#[test]
fn two_paper_strategies_reach_asi_with_only_ten_distinct_models() {
    let pioneer = focused_lab(1234, false);
    let follower = focused_lab(1234, true);
    assert!(pioneer.day < follower.day);
    assert!(
        pioneer.first.iter().filter(|&&f| f).count()
            > follower.first.iter().filter(|&&f| f).count()
    );
}

#[test]
fn bridge_credit_is_a_short_term_tool_after_pilots() {
    // These incident sequences previously caused a cash crisis in review.
    for (seed, public) in [(1505, true), (2012, false), (2647, false), (5984, true)] {
        let lab = focused_lab(seed, public);
        assert!(lab.won && lab.debt == 0);
    }
    let open_lab = climb(7419, [1, 2, 3], open_source);
    assert!(open_lab.won && open_lab.debt == 0);
}

/// Sweep each strategy independently. With no variable set run only seed
/// zero to keep ordinary --include-ignored checks quick.
#[test]
#[ignore = "Set FRONTIER_BALANCE to the number of seeds per strategy for a full sweep"]
fn campaign_balance() {
    let seeds = std::env::var("FRONTIER_BALANCE")
        .map_or(1, |s| s.parse::<u32>().expect("Expected a seed count"));
    assert!(seeds > 0);
    std::thread::scope(|scope| {
        for public in [false, true] {
            scope.spawn(move || {
                let strategy = if public {
                    "Ten models, public papers"
                } else {
                    "Ten models, authors"
                };
                sweep(strategy, seeds, 0, |seed| focused_lab(seed, public));
            });
        }
        for (route, roles, play) in [
            ("Commercial", [1, 2, 3], commercial as fn(&mut Game, usize)),
            ("Commercial", [2, 1, 3], commercial),
            ("Commercial", [3, 2, 1], commercial),
            ("Publications", [1, 2, 3], publish_studies),
            ("Open source", [1, 2, 3], open_source),
            ("Applications", [1, 2, 3], applications),
        ] {
            scope.spawn(move || {
                sweep(
                    &format!("{route} {roles:?}"),
                    seeds,
                    seeds.min(25),
                    |seed| climb(seed, roles, play),
                );
            });
        }
    });
}

fn sweep(
    route: &str,
    seeds: u32,
    postgames: u32,
    strategy: impl Fn(u32) -> Game + std::panic::RefUnwindSafe,
) {
    let mut days = Vec::with_capacity(seeds as usize);
    let (mut low, mut high) = (i32::MAX, 0);
    for seed in 0..seeds {
        let (day, cash) = std::panic::catch_unwind(|| {
            let mut g = strategy(seed);
            let at_asi = (g.day, g.cash);
            if seed < postgames {
                for _ in 0..36 {
                    serve_contract(&mut g);
                }
                assert_eq!((g.wins, g.day - at_asi.0), (36, 2160));
            }
            at_asi
        })
        .unwrap_or_else(|_| panic!("{route} failed on seed {seed}"));
        days.push(day);
        low = low.min(cash);
        high = high.max(cash);
    }
    days.sort_unstable();
    let median = (days[days.len() / 2] + days[(days.len() - 1) / 2]) as f32 / 2.;
    println!(
        "{route} | {seeds} ASI releases on days {}..{}, median {median} | cash ${low}..${high} | {postgames} postgames with 36 wins",
        days[0],
        days.last().unwrap()
    );
}

#[test]
fn constraints_and_cash_are_enforced() {
    let mut g = Game::default();
    assert!(g.buy(2, 0).is_err());
    assert!(g.begin_paper(1, 1).is_err());
    assert!(g.lock(1).is_none());
    assert!(
        g.start(Plan {
            kind: 8,
            ..Default::default()
        })
        .is_err()
    );
    assert!(g.expand().is_err());
    assert!(g.dismiss(0).is_err());
    assert_eq!(g.cash, 4200);
    g.hire(1).unwrap();
    assert!(g.hire(2).is_err());
    assert_eq!(g.cash, 3500);
    g.teach(1).unwrap();
    assert_eq!(g.skill(1), 0);
    for _ in 0..5 {
        g.tick()
    }
    assert_eq!(g.skill(1), 2);
    // A request waits until a second skill rank is earned and negotiated.
    assert_eq!(g.payroll(), 28)
}
#[test]
fn api_shares_capacity_and_retraining_refreshes() {
    let mut g = Game::default();
    deliver(&mut g, 0, true);
    assert_eq!(g.served(), 1);
    assert!(g.income() > 0);
    g.start(Plan::default()).unwrap();
    g.next_event = 999;
    while !g.fitting() {
        g.tick()
    }
    assert_eq!(g.served(), 0);
    assert_eq!(g.income(), 0);
    g.buy(1, 0).unwrap();
    assert_eq!(g.served(), 1);
    assert_eq!(g.training(), 3);
    while !g.paused() {
        g.tick()
    }
    g.review(false).unwrap();
    while !g.paused() {
        g.tick()
    }
    g.release(true).unwrap();
    assert_eq!(g.apis.len(), 1);
    assert_eq!(g.apis[0].age, 0)
}
#[test]
fn interruptions_stop_time_and_loans_cost_interest() {
    let mut g = Game {
        event: Some(0),
        ..Game::default()
    };
    g.tick();
    assert_eq!(g.day, 1);
    g.resolve(false).unwrap();
    assert_eq!(g.throttle, 6);
    let net = g.net();
    g.finance().unwrap();
    assert_eq!(g.net(), net - 40);
    g.finance().unwrap();
    assert_eq!(g.cash, 4200);
    g.cash = 0;
    g.tick();
    assert!(g.paused());
    g.finance().unwrap();
    assert!(!g.paused())
}

#[test]
fn service_contract_requires_fresh_models_and_full_capacity() {
    let mut g = Game {
        won: true,
        deadline: 61,
        next_event: 999,
        rigs: vec![3],
        cash: 100_000,
        ..Default::default()
    };
    let (kind, q, days) = g.challenge();
    g.apis.push(endpoints::standard(kind, q));
    for _ in 0..days {
        g.tick()
    }
    assert_eq!(g.reliable_days, days);
    g.rigs[0] = 0;
    g.tick();
    assert_eq!(g.reliable_days, days);
    g.rigs[0] = 3;
    g.apis[0].age = 61;
    g.tick();
    assert_eq!(g.reliable_days, days);
    while g.day < 61 {
        g.tick()
    }
    assert_eq!(g.wins, 1);
    assert_eq!(g.cycle, 1);
    let rep = g.rep;
    while g.day < 121 {
        g.tick()
    }
    assert_eq!(g.wins, 1);
    assert_eq!(g.cycle, 2);
    assert_eq!(g.rep, rep - 15);
}
#[test]
fn distillation_changes_quality_time_and_serving_load() {
    let mut g = Game {
        office: 1,
        rigs: vec![3],
        next_event: 999,
        tech: [true; TECH.len()],
        shipped: [1; BRIEFS.len()],
        best: [99; BRIEFS.len()],
        cash: 100000,
        ..Default::default()
    };
    g.hire(2).unwrap();
    g.hire(1).unwrap();
    g.hire(3).unwrap();
    g.start(Plan {
        kind: 5,
        arch: 0,
        curated: true,
        deep: true,
        recipe: 0,
    })
    .unwrap();
    while !g.paused() {
        g.tick()
    }
    assert!(g.run.as_ref().unwrap().post_review);
    let mut student = g.clone();
    for (game, small) in [(&mut student, true), (&mut g, false)] {
        game.post_train(small).unwrap();
        while !game.paused() {
            game.tick()
        }
        game.review(false).unwrap();
        while !game.paused() {
            game.tick()
        }
        game.release(true).unwrap();
    }
    assert_eq!(g.load(), 9);
    assert_eq!(student.load(), 5);
    assert_eq!(student.apis[0].score, g.apis[0].score - 3);
    assert!(student.day > g.day)
}

fn wait_for_choice(g: &mut Game) {
    for _ in 0..200 {
        if g.paused() {
            return;
        }
        next_day(g);
    }
    panic!("No review, post-training or release decision");
}

#[test]
fn field_guide_budget_matches_the_first_run() {
    let mut g = Game::default();
    let p = plan(0);
    assert_eq!(p.cost(), 261);
    assert_eq!(g.estimate(p), 11);
    assert_eq!(g.expenses(), 22);
    assert!(g.runway_warning(p).is_none());
    g.start(p).unwrap();
    assert_eq!(g.run.as_ref().unwrap().review_cost(), 90);
    finish_training(&mut g);
    assert_eq!(g.day, 12);
    assert_eq!(g.cash, 3607);
}

#[test]
fn field_guide_batching_example_matches_live_throughput() {
    let mut g = Game {
        office: 1,
        rigs: vec![2, 2],
        ..Default::default()
    };
    g.tech[16] = true;
    g.apis.push(endpoints::standard(5, 90));
    let before = g.inference_stats(0).unwrap();
    g.toggle_optimization(0, 1).unwrap();
    let after = g.inference_stats(0).unwrap();
    assert_eq!((before.load, before.rate, before.first_ms), (9, 38, 330));
    assert_eq!((after.load, after.rate, after.first_ms), (6, 57, 412));
}

#[test]
fn a_missed_first_target_and_a_short_runway_are_recoverable() {
    let mut g = Game::default();
    // Save on curation and skip retuning. A lower payment keeps the lab alive,
    // but a partial result does not count as passing the introductory brief.
    g.start(Plan::default()).unwrap();
    wait_for_choice(&mut g);
    g.review(false).unwrap();
    wait_for_choice(&mut g);
    assert!(!g.run.as_ref().unwrap().passed());
    g.release(false).unwrap();
    assert_eq!(g.completed(), 0);
    assert_eq!(g.goal(), 0);
    assert!(g.lock(1).is_none());
    assert!(g.lock(8).is_some());
    deliver(&mut g, 0, false);
    assert_eq!(g.goal(), 1);
    assert_eq!(g.completed(), 1);

    let p = plan(0);
    let mut g = Game {
        cash: p.cost() + 1,
        ..Default::default()
    };
    let warning = g.runway_warning(p).unwrap();
    assert!(warning.contains("short") && warning.len() <= 80);
    g.start(p).unwrap();
    g.tick();
    assert!(g.cash < 0 && g.paused());
    g.finance().unwrap();
    assert!(!g.paused());
    finish_training(&mut g);
    g.release(false).unwrap();
    g.finance().unwrap();
    assert!(g.passed(0) && g.cash > 0);
    assert_eq!(g.debt, 0);
}

#[test]
fn publications_offer_reusable_evidence_in_exchange_for_income() {
    let mut g = Game {
        next_event: 999,
        ..Default::default()
    };
    g.start(plan(0)).unwrap();
    finish_training(&mut g);
    assert!(g.publish().is_err());
    g.release(false).unwrap();
    g.start(plan(1)).unwrap();
    finish_training(&mut g);
    let mut licensed = g.clone();
    licensed.release(false).unwrap();
    let r = g.run.as_ref().unwrap();
    assert_eq!(g.publish_value(r), g.payout(r) * 3 / 5);
    let pay = g.publish_value(r);
    let cash = g.cash;
    g.publish().unwrap();
    assert_eq!(g.cash, cash + pay);
    assert!(g.cash < licensed.cash);
    assert!(g.published[1] && g.apis.is_empty());
    assert_eq!(g.publications, &[true, false]);
    assert_eq!(g.science, licensed.science + 2);
    assert_eq!(g.rep, licensed.rep + 4);
    assert_eq!(g.discount(2), 3);
    g.start(plan(1)).unwrap();
    finish_training(&mut g);
    assert!(g.publish().is_err());
    g.release(true).unwrap();
    assert_eq!(g.publications, &[false, true, false]);
    assert_eq!(g.reports.len(), g.records.len());
    assert_eq!(g.discount(2), 3);
}

#[test]
fn rival_rewards_an_early_result_or_subsidizes_a_later_review() {
    let mut g = Game {
        next_event: 999,
        ..Default::default()
    };
    deliver(&mut g, 0, false);
    deliver(&mut g, 1, false);
    g.hire(1).unwrap();
    g.buy(1, 0).unwrap();
    learn(&mut g, 9);
    let mut late = g.clone();
    deliver(&mut g, 8, false);
    assert!(g.first[8]);
    let target = g.rival_day(8).unwrap();
    while late.day < target - 1 {
        next_day(&mut late)
    }
    late.start(plan(8)).unwrap();
    let cost = late.run.as_ref().unwrap().review_cost();
    assert_eq!(late.discount(8), 0);
    next_day(&mut late);
    let r = late.run.as_ref().unwrap();
    assert_eq!(r.discount, 15);
    assert_eq!(r.review_cost(), cost * 85 / 100);
    finish_training(&mut late);
    late.release(false).unwrap();
    assert!(!late.first[8] && late.passed(8));
    while g.day < target {
        next_day(&mut g)
    }
    assert_eq!(g.discount(8), 0);
}

#[test]
fn the_accessibility_prize_supports_all_channels_once() {
    let mut g = Game {
        next_event: 999,
        ..Default::default()
    };
    deliver(&mut g, 0, false);
    deliver(&mut g, 1, false);
    g.hire(1).unwrap();
    g.buy(1, 0).unwrap();
    deliver(&mut g, 2, false);
    g.buy(1, 1).unwrap();
    g.start(plan(3)).unwrap();
    finish_training(&mut g);
    let r = g.run.as_ref().unwrap();
    let license = g.payout(r);
    let publish = g.publish_value(r);
    assert_eq!(g.grant(r), 7_000);
    for (id, expected) in [license, license / 4, publish].into_iter().enumerate() {
        let mut route = g.clone();
        if id == 2 {
            route.publish().unwrap();
        } else {
            route.release(id == 1).unwrap();
        }
        assert_eq!(route.cash, g.cash + expected + 7_000);
        route.start(plan(3)).unwrap();
        finish_training(&mut route);
        assert_eq!(route.grant(route.run.as_ref().unwrap()), 0);
    }
}

#[test]
fn rsi_preserves_each_review_on_save_and_needs_an_independent_audit() {
    let mut g = lab_before_rsi(71, [1, 2, 3], commercial);
    while let Some(id) = g.requires(11) {
        learn(&mut g, id);
    }
    qualify(&mut g, 11, 0);
    g.next_event = g.day + 999;
    g.pending_event = None;
    let feedback = Plan {
        recipe: 1,
        ..plan(11)
    };
    let days = g.estimate(feedback);
    let start = g.day;
    g.start(feedback).unwrap();
    wait_for_choice(&mut g);
    g.post_train(false).unwrap();
    for (round, fund) in [true, false, true].into_iter().enumerate() {
        wait_for_choice(&mut g);
        let r = g.run.as_ref().unwrap();
        assert!(r.decision);
        assert_eq!(r.round, round);
        assert_eq!(r.rounds(), 3);
        assert!(g.release(false).is_err());
        g.review(fund).unwrap();
        let history = g.run.as_ref().unwrap().revisions.clone();
        assert_eq!(history.len(), round + 1);
        g = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
        assert_eq!(g.run.as_ref().unwrap().revisions, history);
    }
    wait_for_choice(&mut g);
    let r = g.run.as_ref().unwrap();
    assert!(
        r.score() >= r.brief().target,
        "Before audit {} / {}",
        r.score(),
        r.assurance
    );
    assert!(r.audit_required() && !r.passed());
    assert!(g.release(true).is_err());
    assert!(g.publish().is_err());
    assert!(g.audit().is_ok());
    assert!(g.audit().is_err());
    wait_for_choice(&mut g);
    assert_eq!(g.day - start, days);
    assert!(g.run.as_ref().unwrap().passed());
    g.release(false).unwrap();
    assert!(g.passed(11));
}

#[test]
fn a_high_score_with_weak_oversight_only_allows_a_private_report() {
    let mut g = lab_before_rsi(71, [1, 2, 3], commercial);
    while let Some(id) = g.requires(11) {
        learn(&mut g, id);
    }
    qualify(&mut g, 11, 0);
    g.next_event = g.day + 999;
    g.pending_event = None;
    g.start(Plan {
        arch: 2,
        ..plan(11)
    })
    .unwrap();
    wait_for_choice(&mut g);
    g.post_train(false).unwrap();
    // Even after an audit, approving every change can fail this trial.
    for _ in 0..3 {
        wait_for_choice(&mut g);
        g.review(true).unwrap();
    }
    wait_for_choice(&mut g);
    g.audit().unwrap();
    wait_for_choice(&mut g);
    let r = g.run.as_ref().unwrap();
    assert!(r.score() >= r.brief().target);
    assert!(r.assurance < r.brief().safety);
    assert_eq!(g.payout(r), r.spent * 9 / 10);
    let expected = g.cash + g.payout(r);
    assert!(g.publish().is_err() && g.release(true).is_err());
    let active = g.apis.len();
    g.release(false).unwrap();
    assert_eq!(g.cash, expected);
    assert!(g.reports[0] && !g.passed(11) && !g.first[11]);
    assert_eq!(g.apis.len(), active);
    assert_eq!(g.prerequisite(12), Some(11));
    assert_eq!(g.goal(), 11);
}

#[test]
fn novel_designs_trade_serving_load_against_quality_and_assurance() {
    let g = Game::default();
    let baseline = plan(9);
    let lean = Plan {
        arch: 1,
        ..baseline
    };
    let memory = Plan {
        arch: 2,
        ..baseline
    };
    assert!(lean.load(false) < baseline.load(false));
    assert!(g.estimate(lean) < g.estimate(baseline));
    assert!(g.quality(lean) < g.quality(baseline));
    assert!(memory.load(false) > baseline.load(false));
    assert!(memory.cost() > baseline.cost());
    assert!(g.quality(memory) > g.quality(baseline));
    let controlled = Plan {
        arch: 1,
        ..plan(10)
    };
    let joint = Plan {
        arch: 2,
        ..plan(10)
    };
    assert!(g.assurance(controlled) > g.assurance(joint));
    assert!(g.quality(controlled) < g.quality(joint));
    assert!(controlled.load(false) > joint.load(false));
}

#[test]
fn office_improvements_apply_to_the_next_action_or_daily_bill() {
    let mut g = Game::default();
    g.fitout[0] = true;
    g.teach(0).unwrap();
    for _ in 0..3 {
        next_day(&mut g)
    }
    assert_eq!(g.skill(0), 2);
    g.fitout = [false, true, false, false];
    assert_eq!(g.power(), WATTS[0] * 4 / 5);
    g.fitout = [false, false, true, false];
    deliver(&mut g, 0, false);
    assert_eq!(g.science, 4);
    deliver(&mut g, 0, false);
    assert_eq!(g.science, 5);
    let before = g.assurance(plan(11));
    g.fitout = [false, false, false, true];
    assert_eq!(g.assurance(plan(11)), before + 3);
}

#[test]
fn forecasts_persist_and_preparation_can_prevent_an_outage() {
    let mut g = Game::default();
    while g.day < g.next_event - 4 {
        next_day(&mut g)
    }
    let warning = g.event_forecast().unwrap();
    assert_eq!(warning.0, 4);
    let restored: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
    assert_eq!(restored.event_forecast(), Some(warning));
    g.pending_event = Some(0);
    let mut prepared = g.clone();
    prepared.hire(4).unwrap();
    prepared.team[1].level = 4;
    for _ in 0..4 {
        g.tick();
        prepared.tick();
    }
    assert_eq!(g.event, Some(0));
    assert!(g.paused());
    assert!(prepared.event.is_none() && prepared.next_event > prepared.day);
    assert!(prepared.log[0].contains("averted"));
}

/// Continue the same commercial company past gold. Use only actions available
/// in the desktop client, including opening the three community editions.
#[test]
fn one_lab_can_collect_every_trophy_and_earn_every_service_benchmark() {
    use frontier_lab::{
        benchmarks::{STREAK, benchmark},
        company::TROPHIES,
        serving::OPTIMIZATIONS,
    };
    let mut g = climb(1234, [1, 2, 3], commercial);
    g.recognize();
    for _ in 0..36 {
        serve_contract(&mut g);
        g.recognize();
    }
    for id in 0..TECH.len() {
        if !g.tech[id] {
            learn(&mut g, id);
        }
    }
    let gold_day = g.day;
    for id in ORDER {
        // Isolate the deployment, so the test can use the installed machines
        // even when one of the scheduled interruptions cuts local capacity.
        while !g.apis.is_empty() {
            g.retire(0).unwrap();
        }
        host_for_contract(&mut g, plan(id), false);
        if benchmark(id).open {
            g.open_archive(id).unwrap();
        }
        for tech in 0..OPTIMIZATIONS.len() {
            let need_batch = matches!(id,1|15..=17|10..=13);
            let need_edge = matches!(id, 10..=13);
            if (tech == 1 && !need_batch) || (tech == 6 && !need_edge) {
                continue;
            }
            if g.optimization_lock(0, tech).is_none() {
                g.toggle_optimization(0, tech).unwrap();
            }
        }
        assert!(
            g.benchmark_ready(0),
            "{} {:?}",
            BRIEFS[id].title,
            g.inference_stats(0)
        );
        for _ in 0..STREAK {
            next_day(&mut g);
            g.recognize();
        }
        assert_eq!(g.streaks[id], STREAK, "{}", BRIEFS[id].title);
    }
    assert_eq!(g.benchmark_count(), BRIEFS.len());
    assert_eq!(g.company.count(), TROPHIES.len(), "{:?}", g.company.awards);
    assert!(g.library.valid(&g) && g.valid_inference() && g.company.valid(g.day));
    println!(
        "Gold on day {gold_day}. All awards and benchmarks on day {}. Final cash ${}",
        g.day, g.cash
    );
}
