//! Stress the three-client tour without special cash, loans or foreknowledge
//! of incidents. The player stops if a planned run needs more cash than they
//! have. Recoverable stops are recorded separately from actual cash crises.
use frontier_lab::sim::{Game, Plan};

#[derive(Debug, Copy, Clone)]
struct Opening {
    wait: i32,
    release: usize,
    paper: usize,
    hire: usize,
    hardware: usize,
    deep: bool,
    experiment: bool,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Stop {
    Reserve,
    Cash,
    Score,
}
type Attempt = Result<(), Stop>;

fn day(g: &mut Game) -> Attempt {
    let was = g.day;
    g.tick();
    assert!(g.day > was);
    if g.cash < 0 {
        return Err(Stop::Cash);
    }
    if let Some(i) = g.event {
        g.resolve(matches!(i, 0 | 1 | 5 | 8 | 11) && g.cash >= 3 * g.event_cost())
            .unwrap();
    }
    while let Some(i) = g.pay_due() {
        g.settle_pay(i, true).unwrap();
    }
    Ok(())
}

fn release(g: &mut Game, p: Plan, mode: usize, free_review: bool) -> Attempt {
    if !free_review && g.forecast(p).reserve > i64::from(g.cash) {
        return Err(Stop::Reserve);
    }
    g.start(p).unwrap();
    for _ in 0..120 {
        let run = g.run.as_ref().unwrap();
        if run.decision {
            g.review(!free_review && g.cash >= run.review_cost())
                .unwrap();
        } else if run.phase() == 6 {
            if !run.passed() {
                g.release(false).unwrap();
                if free_review {
                    return release(g, Plan { curated: true, ..p }, mode, false);
                }
                return Err(Stop::Score);
            }
            match mode {
                1 => g.release(true),
                2 => g.share(),
                _ => g.release(false),
            }
            .unwrap();
            return Ok(());
        } else {
            day(g)?;
        }
    }
    panic!("Third client stalled on day {}", g.day);
}

fn play(mut g: Game, path: Opening, guidance: bool) -> Attempt {
    let gap = |g: &mut Game| (0..path.wait).try_for_each(|_| day(g));
    g.tutorial = 1;
    let mut p = Plan {
        curated: !path.experiment,
        deep: path.deep,
        ..Default::default()
    };
    // Sell both licenses, host the filter, open the filter, or host the forecast.
    release(&mut g, p, path.release, path.experiment)?;
    gap(&mut g)?;
    p.curated = true;
    p.kind = 1;
    release(&mut g, p, usize::from(path.release == 3), false)?;
    gap(&mut g)?;
    g.begin_paper(path.paper, 1).unwrap();
    while g.paper_study(path.paper).is_some() {
        day(&mut g)?;
    }
    g.publish_paper(path.paper).unwrap();
    gap(&mut g)?;
    g.recruit(1, path.hire).unwrap();
    gap(&mut g)?;
    match path.hardware {
        0 => g.fit_card(0, 1, 1),
        1 => g.buy(1, 0),
        _ => g.buy(1, 1),
    }
    .unwrap();
    gap(&mut g)?;
    p.kind = g.goal();
    assert!(matches!(p.kind, 2 | 8));
    if guidance {
        for _ in 0..3 {
            let Some((next, _)) = g.budget_alternative(p) else {
                break;
            };
            if next.kind == p.kind {
                p = next;
                break;
            }
            release(&mut g, next, 0, false)?;
            p.curated = next.curated;
            p.deep = next.deep;
        }
    }
    release(&mut g, p, 0, false)?;
    assert_eq!((g.completed(), g.debt), (3, 0));
    Ok(())
}

fn openings(seed: u32) -> impl Iterator<Item = (Game, Opening)> {
    (0..864).map(move |i| {
        let path = Opening {
            hardware: i % 3,
            hire: (i / 3) % 3,
            experiment: (i / 9) % 2 == 1,
            deep: (i / 18) % 2 == 1,
            wait: [0, 4, 10][(i / 36) % 3],
            paper: [0, 9][(i / 108) % 2],
            release: i / 216,
        };
        (
            Game {
                seed,
                ..Default::default()
            },
            path,
        )
    })
}

#[test]
fn recommended_start_recovers_even_with_a_free_first_review_and_delays() {
    for seed in [0, 1, 35, 89, 123, 127] {
        for (g, p) in openings(seed) {
            if p.release == 0 && p.hardware == 0 && p.hire == 0 && !p.deep {
                play(g, p, true).unwrap();
            }
        }
    }
}

#[test]
fn a_safe_repeat_can_need_better_labels_for_the_next_customer() {
    // These tours leave a narrow budget after an experienced hire. The
    // label error lands on either a repeat or the inspector's first run.
    for (seed, release, hardware, experiment) in
        [(0, 0, 1, true), (4, 2, 2, true), (25, 2, 1, false)]
    {
        let path = Opening {
            wait: 10,
            release,
            paper: 0,
            hire: 1,
            hardware,
            deep: true,
            experiment,
        };
        play(
            Game {
                seed,
                ..Game::default()
            },
            path,
            true,
        )
        .unwrap();
    }
}

#[test]
#[ignore = "Set FRONTIER_OPENINGS to the number of incident seeds to sweep"]
fn compare_opening_advice() {
    let seeds: u32 = std::env::var("FRONTIER_OPENINGS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    let mut counts = [[0usize; 4]; 2];
    for seed in 0..seeds {
        for (g, p) in openings(seed) {
            for (i, results) in counts.iter_mut().enumerate() {
                let result = play(g.clone(), p, i == 1);
                if p.release == 0 && !p.deep && p.hire == 0 && p.hardware == 0 {
                    assert_eq!(result, Ok(()), "Seed {seed} with {p:?}");
                }
                let index = match result {
                    Ok(()) => 0,
                    Err(Stop::Reserve) => 1,
                    Err(Stop::Cash) => 2,
                    Err(Stop::Score) => 3,
                };
                results[index] += 1;
            }
        }
    }
    println!(
        "Completed, short on reserve, needed credit, missed target. Without or with advice {counts:?}"
    );
    assert!(counts[1][0] > counts[0][0]);
    assert!(counts[1][2] <= counts[0][2]);
}
