mod endpoints;
use frontier_lab::{benchmarks::*, catalog::*, community::Version, reputation::Reason, sim::Game};

fn service(kind: usize) -> Game {
    let mut game = Game {
        office: 2,
        rigs: vec![6, 6],
        cash: 350_000,
        next_event: 900,
        tech: [true; TECH.len()],
        ..Game::default()
    };
    game.infra.feed = 2;
    game.apis.push(endpoints::standard(kind, 99));
    game.shipped[kind] = 1;
    game.best[kind] = 99;
    game.cleared[kind] = true;
    game.library.remember(Version {
        day: 1,
        number: 1,
        kind,
        arch: 0,
        score: 99,
        assurance: 99,
        student: false,
    });
    game
}

#[test]
fn every_client_can_be_served_with_a_standard_architecture_and_the_right_tuning() {
    for kind in ORDER {
        let mut game = service(kind);
        assert!(!game.benchmark_ready(0));
        if benchmark(kind).open {
            game.open_archive(kind).unwrap();
        }
        let valid = (1..=u8::MAX)
            .filter(|&flags| {
                game.inference[kind] = flags;
                game.valid_inference() && game.benchmark_ready(0)
            })
            .count();
        assert!(valid > 0, "{}", BRIEFS[kind].title);
        println!(
            "{:<20} {valid:3} qualifying switch combinations",
            BRIEFS[kind].title
        );
    }
}

#[test]
fn five_days_earns_one_award_even_if_the_endpoint_is_replaced() {
    let mut g = service(0);
    g.toggle_optimization(0, 0).unwrap();
    assert!(g.benchmark_ready(0));
    for _ in 0..4 {
        g.tick();
    }
    assert_eq!(g.streaks[0], 4);
    g.toggle_optimization(0, 0).unwrap();
    g.tick();
    assert_eq!(g.streaks[0], 0);
    g.toggle_optimization(0, 0).unwrap();
    for _ in 0..4 {
        g.tick();
    }
    let mut g: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
    let next = g.cash + g.net();
    let rep = g.rep;
    g.tick();
    assert_eq!(g.rep, rep + 3);
    assert_eq!(g.standing.changes[0].reason, Reason::ServiceAward(0));
    assert_eq!(
        (g.cash, g.science, g.benchmark_count()),
        (next + prize(0), 1, 1)
    );
    let api = g.apis[0].clone();
    g.retire(0).unwrap();
    g.tick();
    g.apis.push(api);
    g.toggle_optimization(0, 0).unwrap();
    for _ in 0..6 {
        let ordinary = g.cash + g.net();
        g.tick();
        assert_eq!(g.cash, ordinary);
    }
    assert_eq!(g.benchmark_count(), 1);
    assert_eq!(g.science, 1);
    assert_eq!(g.rep, rep + 3);
}

#[test]
fn each_client_can_earn_the_best_daily_rate_on_its_favored_tier() {
    let mut winners = [0; 3];
    for kind in ORDER {
        let mut g = service(kind);
        let deal = offer(kind);
        let mut best = [0; 3];
        for (price, peak) in best.iter_mut().enumerate() {
            g.apis[0].price = price;
            g.inference[kind] = 0;
            assert_eq!(g.client_bonus(&g.apis[0]), 0, "{}", BRIEFS[kind].title);
            for flags in 0..=u8::MAX {
                g.inference[kind] = flags;
                if !g.valid_inference() {
                    continue;
                }
                let stats = g.inference_stats(0).unwrap();
                let b = benchmark(kind);
                let fast = match price {
                    0 => stats.rate >= b.throughput,
                    1 => b.fast_enough(stats),
                    _ => stats.first_ms <= b.latency,
                };
                let bonus = g.client_bonus(&g.apis[0]);
                assert_eq!(bonus > 0, price == deal.price() && fast);
                *peak = (*peak).max(g.income());
            }
        }
        let winner = deal.price();
        assert!(best[winner] > best[(winner + 1) % 3], "{kind} {best:?}");
        assert!(best[winner] > best[(winner + 2) % 3], "{kind} {best:?}");
        winners[winner] += 1;
    }
    assert!(winners.iter().all(|&count| count > 0));
}

#[test]
fn one_fast_dimension_can_earn_a_bonus_before_the_service_award() {
    // A smaller, private search service can beat the throughput target.
    // The award also requires an open version and a fresh model.
    let mut g = service(16);
    let standard = g.income();
    g.cycle_price(0).unwrap();
    g.cycle_price(0).unwrap();
    assert_eq!(g.apis[0].price, 0);
    assert!(g.income() < standard);
    for switch in [0, 1, 7] {
        g.toggle_optimization(0, switch).unwrap();
    }
    assert_eq!(g.load(), 3);
    assert_eq!(g.client_bonus(&g.apis[0]), 35);
    assert!(g.income() > standard);
    assert!(!g.benchmark_ready(0));
    g.apis[0].score = BRIEFS[16].target - 1;
    assert_eq!(g.client_bonus(&g.apis[0]), 0);

    // A quick first token matters to code completion, even at modest volume.
    let mut g = service(5);
    g.cycle_price(0).unwrap();
    let slow = g.income();
    g.toggle_optimization(0, 5).unwrap();
    assert_eq!(g.client_bonus(&g.apis[0]), 45);
    assert!(g.income() > slow);
    assert!(!g.benchmark_ready(0));
    g.toggle_optimization(0, 1).unwrap();
    assert_eq!(g.client_bonus(&g.apis[0]), 0);
}

#[test]
fn the_client_pays_for_actual_speed_after_sharing_memory() {
    let mut g = service(16);
    g.rigs = vec![0];
    g.apis[0].price = 0;
    for switch in [0, 1, 7] {
        g.toggle_optimization(0, switch).unwrap();
    }
    let target = benchmark(16).throughput;
    assert!(g.inference_stats(0).unwrap().rate >= target);
    assert_eq!(g.client_bonus(&g.apis[0]), 35);
    // Both services fit the 6 GB card individually, but together they swap.
    g.apis.push(service(3).apis.remove(0));
    assert!(g.inference_stats(0).unwrap().rate < target);
    assert_eq!(g.client_bonus(&g.apis[0]), 0);
    g.rigs = vec![1];
    assert!(g.inference_stats(0).unwrap().rate >= target);
    assert_eq!(g.client_bonus(&g.apis[0]), 35);
}

#[test]
fn campaign_revenue_runs_out_even_with_monitoring_and_a_client_bonus() {
    for (kind, ordinary, monitored) in [
        (5, 230, 460),
        (9, 230, 460),
        (10, 115, 230),
        (11, 39, 77),
        (12, 39, 77),
        (13, 39, 77),
    ] {
        let mut g = service(kind);
        g.tech[8] = false;
        assert_eq!(g.apis[0].paying_days(&g), ordinary);
        g.tech[8] = true;
        assert_eq!(g.apis[0].paying_days(&g), monitored);
        g.apis[0].age = monitored - 1;
        assert!(g.income() > 0);
        g.tick();
        assert_eq!(g.apis[0].paying_days(&g), 0);
        assert_eq!(g.income(), 0);
        assert!(g.net() < 0);
        assert!(g.api_bills()[0].fresh > 0);
        g.won = true;
        assert_eq!(g.income(), 0, "Victory must not revive expired models");
    }
    let mut g = service(0);
    g.toggle_optimization(0, 0).unwrap();
    assert_eq!(g.client_bonus(&g.apis[0]), 25);
    g.apis[0].age = 10_000;
    assert_eq!(g.client_bonus(&g.apis[0]), 0);
    assert_eq!(g.income(), 0);
}

#[test]
fn an_expired_rsi_trial_cannot_earn_a_service_award() {
    let mut g = service(11);
    g.tech[8] = false;
    for switch in [0, 1, 2, 3, 5, 6] {
        g.toggle_optimization(0, switch).unwrap();
    }
    g.apis[0].age = 38;
    assert!(g.benchmark_ready(0));
    assert_eq!(g.client_bonus(&g.apis[0]), 25);
    g.tick();
    assert_eq!(g.streaks[11], 1);
    assert!(!g.benchmark_ready(0));
    assert_eq!(g.client_bonus(&g.apis[0]), 0);
    g.tick();
    assert_eq!(g.streaks[11], 0);
}

#[test]
fn city_archive_needs_an_open_reader_an_accurate_api_and_reliable_capacity() {
    let mut g = service(15);
    for tech in [0, 1, 7] {
        g.toggle_optimization(0, tech).unwrap();
    }
    let b = benchmark(15);
    assert!(b.fast_enough(g.inference_stats(0).unwrap()));
    assert!(!g.benchmark_ready(0));
    g.open_archive(15).unwrap();
    assert!(g.benchmark_ready(0));
    g.tick();
    assert_eq!(g.streaks[15], 1);
    g.apis[0].score = BRIEFS[15].target - 1;
    assert!(!g.benchmark_ready(0));
    g.tick();
    assert_eq!(g.streaks[15], 0);
    g.apis[0].score = BRIEFS[15].target;
    g.apis[0].age = MAX_AGE - 1;
    assert!(g.benchmark_ready(0));
    g.tick();
    assert!(!g.benchmark_ready(0));
    g.apis[0].age = 0;
    g.apis.push(service(13).apis.remove(0));
    g.rigs = vec![0, 1];
    assert!(!g.benchmark_ready(0));
    g.tick();
    assert_eq!(g.streaks[15], 0);
}

#[test]
fn field_guide_code_assistant_example_matches_the_live_service() {
    let mut g = service(5);
    let initial = g.inference_stats(0).unwrap();
    assert_eq!((initial.first_ms, initial.rate), (330, 38));
    for (tech, latency, throughput) in [(1, 412, 57), (0, 363, 66), (2, 363, 105), (5, 262, 143)] {
        g.toggle_optimization(0, tech).unwrap();
        let result = g.inference_stats(0).unwrap();
        assert_eq!((result.first_ms, result.rate), (latency, throughput));
    }
    assert!(g.benchmark_ready(0));
}

#[test]
fn speed_guidance_distinguishes_tuning_from_retraining() {
    use frontier_lab::sim::Plan;
    for kind in ORDER {
        for arch in 0..3 {
            let p = Plan {
                kind,
                arch,
                ..Default::default()
            };
            let expected = match (kind, arch) {
                (7 | 9 | 17, 2) => SpeedPath::Quantize,
                (10..=13, 1) => SpeedPath::Distill,
                _ => SpeedPath::Tune,
            };
            assert_eq!(speed_path(p, false, false, false), expected, "{p:?}");
            match expected {
                SpeedPath::Quantize => {
                    assert_eq!(speed_path(p, false, true, false), SpeedPath::Tune)
                }
                SpeedPath::Distill => {
                    assert_eq!(speed_path(p, true, false, false), SpeedPath::Tune)
                }
                _ => (),
            }
        }
    }
    let agent = Plan {
        kind: 10,
        arch: 1,
        ..Default::default()
    };
    // Its interactive price tier can work with quantization alone.
    assert_eq!(speed_path(agent, false, false, true), SpeedPath::Quantize);
}
