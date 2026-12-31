//! Earn all four challenge medals in a single campaign, using only player actions.
mod pilots;

use frontier_lab::{
    catalog::BRIEFS,
    challenges::{FIRSTS, FOCUS_LIMIT, OPEN_DAY, SPRINT_DAY, WEEK_MODELS, WEEK_PAPERS},
    development::{Assistant, Task, program},
    papers::TOPICS,
    sim::{Game, Plan},
    work::Staff,
};

type Result = std::result::Result<(), String>;

// Roster order stays fixed because we retain every hire.
fn staff(g: &Game, seats: &[usize]) -> Staff {
    seats.iter().fold(0, |mask, &i| mask | 1 << g.team[i].name)
}

fn until(g: &mut Game, ready: impl Fn(&Game) -> bool) -> Result {
    while !ready(g) {
        let day = g.day;
        // Rent only while fitting the last candidate. Replication and the
        // independent review cannot use the extra compute.
        if g.market.lease_days == 0
            && g.fitting()
            && g.run.as_ref().is_some_and(|r| r.plan.kind == 13)
        {
            g.lease(1)?;
        }
        g.tick();
        assert!(g.day > day, "Stuck on day {day}");
        assert!(g.day <= OPEN_DAY, "Missed Open science on day {day}");
        loop {
            assert!(g.cash >= 0, "Out of cash on day {}", g.day);
            if let Some(event) = g.event {
                let cost = g.event_cost();
                let fund = match event {
                    4 => g.rep < 92 && g.cash > 3 * cost,
                    7 => false,
                    9 => g.cash > 2 * cost,
                    _ => g.cash >= cost,
                };
                g.resolve(fund)?;
            } else if let Some(r) = g.run.as_ref().filter(|r| r.awaiting_input()) {
                let kind = r.plan.kind;
                if r.post_review {
                    g.post_train(false)?;
                } else if r.decision {
                    // Between the opening and ASI, fund only essential reviews.
                    let essential = g.review_outcomes() == Some([false, true]);
                    g.review(g.won || matches!(kind, 3 | 15 | 16) || essential)?;
                } else if r.audit_required() || (!r.passed() && g.tech[7] && !r.audit) {
                    g.audit()?;
                } else {
                    assert!(r.passed(), "{} failed on day {}", r.brief().title, g.day);
                    if g.won {
                        g.share()?;
                    } else {
                        // License the first and last models. Eight APIs fund the research.
                        g.release(!matches!(kind, 15 | 13))?;
                    }
                }
            } else if g.pay_due().is_some() {
                g.match_all_offers()?;
            } else if let Some(id) = g.next_draft() {
                g.publish_paper(id)?;
            } else {
                break;
            }
        }
    }
    Ok(())
}

fn finish(g: &mut Game) -> Result {
    until(g, |g| {
        g.run.is_none()
            && g.development.active.is_none()
            && g.papers.active.is_empty()
            && g.assignments.active.is_none()
            && g.team.iter().all(|p| p.course == 0)
    })
}

fn plan(kind: usize) -> Plan {
    Plan {
        kind,
        curated: matches!(kind, 7 | 10..=13 | 16),
        deep: matches!(kind, 12 | 13),
        arch: usize::from(matches!(kind, 2 | 4 | 5 | 7 | 8 | 14 | 16)),
        recipe: match kind {
            11 => 2,
            5 | 6 | 10 | 14 | 16 | 17 => 1,
            _ => 0,
        },
    }
}

// Run pilots on the existing fleet. Buy new machines only when ready to train.
fn develop(g: &mut Game, kind: usize) -> Result {
    let program = program(kind).unwrap();
    let design = plan(kind).arch;
    let helper = match kind {
        7 | 10 => Assistant::Code,
        11..=13 => Assistant::Agent,
        _ => Assistant::Off,
    };
    while g.needs_program(kind) {
        let progress = g.progress(kind).unwrap();
        let task = progress.study(program).task;
        let manual =
            task == Task::Replication || (task == Task::Evaluation && helper == Assistant::Code);
        g.set_helper(if manual { Assistant::Off } else { helper })?;
        // Leave the data and safety leads free for Label audit and Safety preflight.
        let parallel = g.team.len() >= 7 && progress.step + 1 >= program.studies.len();
        let crew = if parallel {
            staff(g, &[5, 6])
        } else {
            g.pilot_team(kind)
        };
        let method = pilots::choose(g, kind, crew, design);
        g.start_pilot(kind, crew, method)?;
        if parallel {
            // Start late enough for both benefits to last through the pilot.
            until(g, |g| g.development.active.is_none_or(|p| p.left <= 12))?;
            for seat in [1, 2] {
                if g.benefit_days(g.team[seat].role) == 0 {
                    g.assign(seat)?;
                    until(g, |g| g.assignments.active.is_none())?;
                }
            }
        }
        until(g, |g| g.development.active.is_none())?;
    }
    assert_eq!(g.validated_design(kind), Some(design));
    g.set_helper(helper)?;
    Ok(())
}

fn deliver(g: &mut Game, kind: usize) -> Result {
    g.start(plan(kind))?;
    finish(g)
}

fn grand_tour(seed: u32) -> Result {
    let g = &mut Game {
        seed,
        ..Game::default()
    };
    assert_eq!(g.minimum_portfolio(), FOCUS_LIMIT);

    // Reserve both starter briefs for Launch week. Study while we wait for
    // Northline's free Transfer learning paper, then race them on OCR and speech.
    g.teach(0)?;
    finish(g)?;
    g.train_skill(0, 3)?;
    until(g, |g| g.day >= TOPICS[0].rival)?;
    g.read_paper(0)?;
    g.finance()?;
    g.recruit(1, 1)?;
    g.buy(1, 1)?;
    g.lease(1)?;
    deliver(g, 15)?;
    g.fit_card(1, 1, 2)?;
    deliver(g, 3)?;

    // Ari and Finn build Search. Len and Nia alternate research and training.
    g.expand()?;
    g.recruit(3, 1)?;
    g.recruit(2, 1)?;
    g.begin_paper(1, staff(g, &[0, 3]))?;
    g.begin_paper(3, staff(g, &[2]))?;
    g.teach(1)?;
    finish(g)?;
    g.lease(1)?;
    g.start(plan(16))?;
    g.reassign(16, staff(g, &[0, 1]))?;
    g.teach(2)?;
    finish(g)?;
    for kind in [15, 3, 16] {
        g.open_archive(kind)?;
    }
    g.begin_paper(4, staff(g, &[3]))?;
    develop(g, 4)?;
    g.buy(2, 2)?;
    deliver(g, 4)?;
    g.finance()?;
    g.construct(0)?;
    for i in 0..4 {
        g.teach(i)?;
    }
    finish(g)?;
    g.begin_paper(2, staff(g, &[3]))?;
    for i in 0..3 {
        g.teach(i)?;
    }
    finish(g)?;
    develop(g, 5)?;
    deliver(g, 5)?;

    // Publish papers while other staff run pilots or attend courses.
    g.expand()?;
    g.recruit(4, 2)?;
    g.recruit(3, 0)?;
    g.recruit(2, 2)?;
    g.begin_paper(5, staff(g, &[0, 3, 6]))?;
    g.begin_paper(11, staff(g, &[2, 5]))?;
    g.train_skill(1, 2)?;
    g.teach(4)?;
    finish(g)?;
    g.begin_paper(7, staff(g, &[5]))?;
    develop(g, 7)?;
    g.buy(3, 3)?;
    g.buy(3, 4)?;
    deliver(g, 7)?;
    g.recruit(4, 1)?;
    // Open Code for the extra RP to start Monitoring before Agent ships.
    g.open_archive(5)?;
    g.begin_paper(12, staff(g, &[7]))?;
    g.begin_paper(8, staff(g, &[5]))?;
    develop(g, 10)?;
    g.buy(4, 5)?;
    deliver(g, 10)?;
    g.begin_paper(13, staff(g, &[6]))?;
    develop(g, 11)?;
    g.upgrade_feed()?;
    g.buy(5, 0)?;
    deliver(g, 11)?;

    // Train Safety across the lab, then put all eight people on the final trials.
    g.construct(3)?;
    g.begin_paper(14, staff(g, &[0, 1]))?;
    for i in 3..8 {
        g.train_skill(i, 3)?;
    }
    finish(g)?;
    develop(g, 12)?;
    g.upgrade_feed()?;
    g.buy(5, 1)?;
    deliver(g, 12)?;
    for i in 0..g.team.len() {
        if g.team[i].course_price(3).is_some() {
            g.train_skill(i, 3)?;
        }
    }
    finish(g)?;
    develop(g, 13)?;
    // Free the capacity of endpoints that no longer pay for it.
    for slot in (0..g.apis.len()).rev() {
        if g.apis[slot].paying_days(g) == 0 {
            g.retire(slot)?;
        }
    }
    g.upgrade_feed()?;
    g.buy(6, 2)?;
    // A second Helix would leave too little cash for an incident.
    g.buy(5, 3)?;
    g.finance()?;
    deliver(g, 13)?;
    g.finance()?;
    let sprint = g.day;
    assert!(
        g.won && sprint <= SPRINT_DAY,
        "Seed {seed}, completion day {sprint}, won {}",
        g.won
    );
    assert_eq!(g.completed(), FOCUS_LIMIT);
    assert_eq!(g.challenges().firsts, FOCUS_LIMIT);
    assert!(g.valid_development());
    assert_eq!(g.company.medals, [sprint, sprint, 0, 0]);

    // Follow Image studio with both starter models and two original papers.
    g.set_helper(Assistant::Off)?;
    deliver(g, 2)?;
    deliver(g, 17)?;
    g.begin_paper(10, staff(g, &[3]))?;
    g.begin_paper(20, staff(g, &[4]))?;
    g.start(plan(0))?;
    g.reassign(0, staff(g, &[1]))?;
    g.start(plan(1))?;
    g.reassign(1, staff(g, &[0]))?;
    finish(g)?;
    let launch = g.day;
    assert!(g.challenges().week_models >= WEEK_MODELS);
    assert!(g.challenges().week_papers >= WEEK_PAPERS);
    assert_eq!(g.company.medals[3], launch);

    g.read_paper(9)?;
    for kind in [14, 8, 6, 9] {
        deliver(g, kind)?;
    }
    for kind in 0..BRIEFS.len() {
        if g.library.public(kind).is_none() {
            g.open_archive(kind)?;
        }
    }
    assert!(g.day <= OPEN_DAY && g.challenges().firsts >= FIRSTS);
    assert_eq!(g.debt, 0);
    assert_eq!(g.library.repositories.len(), BRIEFS.len());
    assert_eq!(g.company.medals, [sprint, sprint, g.day, launch]);
    println!(
        "Seed {seed} earned all four medals by day {}. Sprint {sprint}, launch {launch}.",
        g.day
    );
    Ok(())
}

#[test]
fn all_four_medals_in_one_campaign() {
    // The other two runs need an extra audit on Frontier model or Research agent.
    for seed in [8841, 6, 16] {
        grand_tour(seed).unwrap_or_else(|err| panic!("Seed {seed}: {err}"));
    }
}
