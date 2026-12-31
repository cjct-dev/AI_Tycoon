mod endpoints;
use frontier_lab::{
    catalog::BRIEFS,
    serving::{API_LIMIT, OPTIMIZATIONS},
    sim::{Api, Game, Plan},
};

fn api(kind: usize) -> Api {
    endpoints::standard(kind, BRIEFS[kind].target)
}

fn ready() -> Game {
    let mut g = Game {
        next_event: 1000,
        ..Game::default()
    };
    assert!(g.host_projection().is_none());
    g.start(Plan {
        curated: true,
        ..Plan::default()
    })
    .unwrap();
    for _ in 0..100 {
        let run = g.run.as_ref().unwrap();
        if run.phase() == 6 {
            assert!(run.passed());
            return g;
        }
        assert!(g.host_projection().is_none());
        if run.decision {
            g.review(true).unwrap();
        } else {
            g.tick();
        }
    }
    panic!("Inbox filter did not reach release.");
}

#[test]
fn preview_is_non_destructive_and_matches_both_release_paths() {
    let mut g = ready();
    g.rigs = vec![2];
    g.apis.push(api(3));
    let before = serde_json::to_vec(&g).unwrap();
    let preview = g.host_projection().unwrap();
    assert_eq!(before, serde_json::to_vec(&g).unwrap());
    assert!(!preview.replacing);
    assert_eq!(preview.demand, g.load() + preview.load);
    let mut host = g.clone();
    host.release(true).unwrap();
    let mut license = g.clone();
    license.release(false).unwrap();
    assert!(
        license.income() > g.income(),
        "reputation affects the baseline"
    );
    assert_eq!(preview.upfront, host.cash - g.cash);
    assert_eq!(preview.license, license.cash - g.cash);
    assert_eq!(preview.income, host.income());
    assert_eq!(preview.net, host.net());
    assert_eq!(preview.daily, host.income() - license.income());
    assert_eq!(preview.capacity, host.capacity());
    assert_eq!(preview.served, host.served());
    assert!(preview.break_even_days.is_some());
    check_payback(&g);
}

#[test]
fn overbooking_can_cut_total_income_and_eliminate_break_even() {
    let mut g = ready();
    g.apis.push(api(1));
    let preview = g.host_projection().unwrap();
    assert_eq!((preview.served, preview.demand), (1, 2));
    assert_eq!(preview.first_shortfall, Some((g.day, 1)));
    assert!(preview.daily < 0);
    assert_eq!(preview.break_even_days, None);
    g.lease(1).unwrap();
    let rented = g.host_projection().unwrap();
    assert!(rented.daily > 0);
    assert_eq!(rented.served, rented.demand);
    // Four borrowed CU help today. The seven-day rental expires long
    // before a second API earns back its lower upfront payment.
    assert_eq!(
        rented.first_shortfall,
        Some((g.day + g.market.lease_days, 1))
    );
    assert!(rented.break_even_days.is_none());
    assert!(rented.term_delta > preview.term_delta && rented.term_delta < 0);
    check_payback(&g);
}

#[test]
fn a_systems_engineer_returns_before_the_lease_ends() {
    let mut g = ready();
    g.cash = 30_000;
    g.hire(4).unwrap();
    g.team[1].level = 4;
    g.buy(1, 0).unwrap();
    g.apis.push(api(16));
    g.train_skill(1, 1).unwrap();
    g.lease(1).unwrap();
    let before = serde_json::to_vec(&g).unwrap();
    let quote = g.host_projection().unwrap();
    assert_eq!(before, serde_json::to_vec(&g).unwrap());
    assert_eq!(quote.demand, 5);
    assert_eq!(quote.first_shortfall, None);
    // A rental that ends a day before the engineer returns does leave a gap.
    while g.market.lease_days >= g.course_days() {
        g.market.advance();
    }
    let gap = g.host_projection().unwrap();
    assert_eq!(gap.first_shortfall, Some((g.day + g.market.lease_days, 4)));
    assert!(gap.term_delta < quote.term_delta);
    assert_eq!(gap.daily, quote.daily);
}

#[test]
fn full_portfolio_still_allows_refresh_and_resets_price_format_and_age() {
    let mut g = ready();
    g.apis = (1..=API_LIMIT).map(api).collect();
    assert!(g.host_projection().is_none());
    assert!(g.release(true).is_err());
    assert!(g.run.is_some());
    g.retire(0).unwrap();
    assert!(!g.host_projection().unwrap().replacing);
    g.apis.push(Api {
        age: 101,
        compact: true,
        price: 0,
        ..api(0)
    });
    let preview = g.host_projection().unwrap();
    assert!(preview.replacing);
    g.release(true).unwrap();
    assert_eq!(g.apis.len(), API_LIMIT);
    let fresh = g.apis.iter().find(|a| a.kind == 0).unwrap();
    assert_eq!((fresh.age, fresh.compact, fresh.price), (0, false, 1));
    assert_eq!(preview.demand, g.load());
    assert_eq!(preview.income, g.income());
}

#[test]
fn grants_count_once_and_unapproved_frontier_trials_have_no_host_quote() {
    let mut g = ready();
    {
        let run = g.run.as_mut().unwrap();
        run.plan.kind = 3;
        run.stage = BRIEFS[3].phases.len() - 1;
        run.quality = 93;
    }
    let run = g.run.as_ref().unwrap();
    let grant = g.grant(run);
    assert!(grant > 0);
    let projected = g.host_projection().unwrap();
    assert_eq!(projected.upfront, g.payout(run) / 4 + grant);
    assert_eq!(projected.license, g.payout(run) + grant);
    let run = g.run.as_mut().unwrap();
    run.plan.kind = 11;
    run.stage = BRIEFS[11].phases.len() - 1;
    run.quality = 99;
    run.assurance = 99;
    run.audit = false;
    // Even with room for the model on a cluster, a trial needs clearance.
    g.office = 2;
    g.infra.feed = 1;
    g.rigs = vec![6];
    assert!(g.host_projection().is_none());
    g.run.as_mut().unwrap().audit = true;
    assert!(g.host_projection().is_some());
    g.rigs = vec![0];
    assert!(g.host_projection().is_none());
}

#[test]
fn payments_reconcile_at_every_service_fraction_and_age() {
    let mut g = Game {
        apis: (0..API_LIMIT).map(api).collect(),
        ..Game::default()
    };
    for day in [1, 32, 81, 125, 246] {
        g.day = day;
        for (i, a) in g.apis.iter_mut().enumerate() {
            a.age = day / 3 + i as i32 * 5;
            a.price = i % 3;
        }
        for kind in 0..7 {
            g.rigs = vec![kind];
            let bills = g.api_bills();
            assert_eq!(bills.len(), g.apis.len());
            assert_eq!(bills.iter().map(|b| b.earned).sum::<i32>(), g.income());
            let mut aged = g.clone();
            for projected in g.aging_curve() {
                assert_eq!(projected, aged.income());
                for api in &mut aged.apis {
                    api.age += 30;
                }
            }
            for (bill, api) in bills.iter().zip(&g.apis) {
                assert_eq!(bill.potential, api.value(&g));
                assert!(bill.earned <= bill.potential && bill.potential <= bill.fresh);
            }
        }
    }
    let ages: Vec<_> = g.apis.iter().map(|a| a.age).collect();
    let curve = g.aging_curve();
    assert_eq!(curve[0], g.income());
    assert!(curve.windows(2).all(|w| w[0] >= w[1]));
    assert_eq!(ages, g.apis.iter().map(|a| a.age).collect::<Vec<_>>());
    g.tech[8] = true;
    assert!(g.aging_curve()[4] > curve[4]);
}

#[test]
fn repricing_and_quantization_are_reversible_but_clearance_still_matters() {
    let mut g = Game {
        apis: vec![api(3), api(10)],
        ..Game::default()
    };
    assert!(g.cycle_price(2).is_err());
    assert!(g.retire(2).is_err());
    assert!(g.toggle_compact(0).is_err());
    g.tech[6] = true;
    assert!(g.toggle_compact(2).is_err());
    let standard = g.apis[0].load();
    g.cycle_price(0).unwrap();
    assert!(g.apis[0].load() < standard);
    g.cycle_price(0).unwrap();
    assert!(g.apis[0].load() > standard);
    g.cycle_price(0).unwrap();
    assert_eq!(g.apis[0].load(), standard);
    g.toggle_compact(0).unwrap();
    assert_eq!(g.apis[0].load(), standard / 2);
    assert_eq!(g.apis[0].score, BRIEFS[3].target - 4);
    g.toggle_compact(0).unwrap();
    assert_eq!(g.apis[0].score, BRIEFS[3].target);
    assert!(g.toggle_compact(1).is_err());
    assert_eq!(g.apis[1].score, BRIEFS[10].target);
    g.apis[1].score += 4;
    g.toggle_compact(1).unwrap();
    assert!(g.apis[1].compact);
    g.retire(0).unwrap();
    assert_eq!(g.load(), g.apis[0].load());
}

#[test]
fn stale_apis_still_use_capacity_until_retired() {
    let mut g = Game {
        won: true,
        cycle: 13,
        rigs: vec![1],
        apis: vec![Api { age: 180, ..api(3) }, api(2)],
        ..Game::default()
    };
    g.tech[8] = true;
    let bills = g.api_bills();
    assert_eq!(bills[0].potential, 0);
    assert!(bills[0].fresh > 0);
    assert!(bills[1].earned < bills[1].potential);
    g.retire(0).unwrap();
    assert_eq!(g.income(), bills[1].potential);
}

fn lab_with_api(kind: usize) -> Game {
    let mut g = Game {
        rigs: vec![2, 2],
        apis: vec![api(kind)],
        ..Game::default()
    };
    g.tech.fill(true);
    g
}

#[test]
fn every_valid_tuning_combination_reconciles_with_the_live_bill() {
    // Exercise all 256 masks against each model family, including the
    // non-generative workloads, at each of the three pricing tiers.
    for kind in 0..BRIEFS.len() {
        let mut g = lab_with_api(kind);
        // Isolate price and speed from memory pressure for all masks.
        g.office = 2;
        g.infra.feed = 1;
        g.rigs = vec![6];
        for price in 0..3 {
            g.apis[0].price = price;
            g.inference[kind] = 0;
            let default_value = g.apis[0].value(&g);
            assert_eq!(g.load(), g.apis[0].load());
            assert_eq!(g.speed_value(&g.apis[0]), 100);
            for mask in 0..=u8::MAX {
                g.inference[kind] = mask;
                if !g.valid_inference() {
                    continue;
                }
                let stats = g.inference_stats(0).unwrap();
                assert!(stats.rate > 0 && stats.first_ms > 0 && stats.load > 0);
                assert!(!stats.unit.is_empty());
                assert!((78..=125).contains(&stats.value_percent));
                assert_eq!(stats.load, g.load());
                assert_eq!(
                    default_value * stats.value_percent / 100 * (100 + g.client_bonus(&g.apis[0]))
                        / 100,
                    g.apis[0].value(&g)
                );
            }
        }
    }
}

#[test]
fn batching_trades_latency_for_throughput_and_can_restore_service() {
    let mut g = lab_with_api(5);
    g.rigs = vec![1];
    g.apis[0].price = 2;
    let before = g.inference_stats(0).unwrap();
    let income = g.income();
    assert!(g.load() > g.capacity());
    g.toggle_optimization(0, 1).unwrap();
    let batched = g.inference_stats(0).unwrap();
    assert!(batched.first_ms > before.first_ms);
    assert!(batched.rate > before.rate && batched.load < before.load);
    assert!(
        batched.value_percent < 100,
        "premium customers dislike the wait"
    );
    assert_eq!(g.served(), g.load());
    assert!(g.income() > income);
    g.cycle_price(0).unwrap();
    assert!(g.inference_stats(0).unwrap().value_percent > 100);
    g.toggle_optimization(0, 1).unwrap();
    assert_eq!(g.inference[5], 0);
}

#[test]
fn drafting_favors_predictable_completions_and_edge_capacity_favors_short_jobs() {
    let draft_gain = |kind| {
        let mut g = lab_with_api(kind);
        let initial = g.inference_stats(0).unwrap();
        g.toggle_optimization(0, 4).unwrap();
        let draft = g.inference_stats(0).unwrap();
        assert!(draft.load > initial.load);
        assert!(draft.first_ms > initial.first_ms);
        assert_eq!(g.apis[0].score, BRIEFS[kind].target);
        100 * draft.rate / initial.rate - 100
    };
    assert!(draft_gain(5) > draft_gain(11));

    let edge_value = |kind| {
        let mut g = lab_with_api(kind);
        g.apis[0].price = 2;
        let initial = g.inference_stats(0).unwrap();
        g.toggle_optimization(0, 6).unwrap();
        let edge = g.inference_stats(0).unwrap();
        assert_eq!(edge.rate, initial.rate);
        assert!(edge.first_ms < initial.first_ms && edge.load > initial.load);
        edge.value_percent
    };
    assert!(edge_value(16) > edge_value(17));
}

#[test]
fn tuning_respects_model_type_hardware_research_and_cache_dependencies() {
    for kind in [2, 3, 14, 15, 16, 17] {
        let mut g = lab_with_api(kind);
        for text_only in 2..=4 {
            assert!(g.toggle_optimization(0, text_only).is_err());
        }
        let before = g.inference_stats(0).unwrap();
        g.toggle_optimization(0, 7).unwrap();
        assert!(g.inference_stats(0).unwrap().first_ms < before.first_ms);
    }
    let mut g = lab_with_api(4);
    assert!(g.toggle_optimization(1, 0).is_err());
    assert!(g.toggle_optimization(0, OPTIMIZATIONS.len()).is_err());
    assert!(g.toggle_optimization(0, 7).is_err());
    assert!(g.toggle_optimization(0, 3).is_err());
    let initial = g.inference_stats(0).unwrap();
    g.toggle_optimization(0, 2).unwrap();
    let cache = g.inference_stats(0).unwrap();
    assert!(cache.rate > initial.rate && cache.load > initial.load);
    g.toggle_optimization(0, 3).unwrap();
    assert!(g.inference_stats(0).unwrap().load < cache.load);
    g.toggle_optimization(0, 2).unwrap();
    assert!(!g.optimization_enabled(0, 3));
    assert_eq!(initial, g.inference_stats(0).unwrap());
    g.rigs = vec![1];
    assert!(g.toggle_optimization(0, 5).is_err());
    // A single rack has several GPUs. A second rack is unnecessary.
    g.rigs = vec![2];
    g.toggle_optimization(0, 5).unwrap();
    let split = g.inference_stats(0).unwrap();
    assert!(split.load > initial.load && split.first_ms < initial.first_ms);
    g.tech[OPTIMIZATIONS[0].tech] = false;
    assert!(g.toggle_optimization(0, 0).is_err());
}

#[test]
fn changing_architecture_drops_incompatible_switches_without_losing_the_others() {
    for (kind, old_arch, new_arch, removed) in [(9, 0, 1, vec![2, 3]), (8, 2, 0, vec![5])] {
        let mut g = ready();
        g.tech.fill(true);
        g.rigs = vec![3, 3];
        g.apis.push(Api {
            arch: old_arch,
            ..api(kind)
        });
        g.toggle_optimization(0, 0).unwrap();
        for &index in &removed {
            g.toggle_optimization(0, index).unwrap();
        }
        let plan = Plan {
            kind,
            arch: new_arch,
            ..Plan::default()
        };
        let run = g.run.as_mut().unwrap();
        run.plan = plan;
        run.stage = BRIEFS[kind].phases.len() - 1;
        run.quality = 90;
        let preview = g.host_projection().unwrap();
        assert_eq!(g.deployment_load(plan, false), preview.load);
        g.release(true).unwrap();
        assert_eq!(preview.load, g.inference_stats(0).unwrap().load);
        assert_eq!(preview.income, g.income());
        assert!(g.optimization_enabled(0, 0));
        for index in removed {
            assert!(!g.optimization_enabled(0, index));
            assert!(g.toggle_optimization(0, index).is_err());
        }
        assert!(g.valid_inference());
    }
}

#[test]
fn lean_architectures_and_distillation_reduce_wait_and_increase_throughput() {
    let mut g = lab_with_api(5);
    g.toggle_optimization(0, 2).unwrap();
    g.toggle_optimization(0, 3).unwrap();
    let mut previous = None;
    for (arch, student) in [(2, false), (0, false), (1, false), (1, true)] {
        g.apis[0].arch = arch;
        g.apis[0].student = student;
        let plan = Plan {
            kind: 5,
            arch,
            ..Plan::default()
        };
        let now = g.inference_stats(0).unwrap();
        assert_eq!(now.load, g.deployment_load(plan, student));
        if let Some((first, rate)) = previous {
            assert!(now.first_ms < first && now.rate > rate);
        }
        previous = Some((now.first_ms, now.rate));
    }
}

#[test]
fn tuning_follows_the_model_across_refreshes_and_is_removed_on_retirement() {
    let mut g = ready();
    g.tech.fill(true);
    g.apis = vec![api(0), api(4)];
    g.toggle_optimization(0, 6).unwrap();
    g.toggle_optimization(1, 4).unwrap();
    let quoted = g.host_projection().unwrap();
    assert!(quoted.replacing);
    assert!(quoted.load > api(0).load());
    g.release(true).unwrap();
    assert_eq!(quoted.income, g.income());
    assert_eq!(quoted.demand, g.load());
    assert!(g.optimization_enabled(0, 4));
    assert!(g.optimization_enabled(1, 6));
    assert!(g.valid_inference());
    g.retire(0).unwrap();
    assert_eq!(g.inference[4], 0);
    assert!(g.optimization_enabled(0, 6));
    let mut loaded: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
    assert!(loaded.valid_inference());
    loaded.inference[4] = 1;
    assert!(!loaded.valid_inference(), "settings without a live API");
    loaded.inference[4] = 0;
    loaded.inference[0] = 1 << 2;
    assert!(!loaded.valid_inference(), "KV cache on a spam classifier");
}

fn check_payback(g: &Game) {
    let quote = g.host_projection().unwrap();
    let mut host = g.clone();
    let mut license = g.clone();
    let kind = host.run.as_ref().unwrap().plan.kind;
    host.release(true).unwrap();
    license.release(false).unwrap();
    let mut gap = i64::from(host.cash - license.cash);
    let mut first = (gap >= 0).then_some(0);
    assert_eq!(quote.term_days, host.paying_term(kind));
    for day in 1..=quote.term_days {
        gap += i64::from(host.income()) - i64::from(license.income());
        if gap >= 0 && first.is_none() {
            first = Some(day);
        }
        for lab in [&mut host, &mut license] {
            lab.market.advance();
            for api in &mut lab.apis {
                api.age += 1;
            }
        }
    }
    assert_eq!((quote.break_even_days, quote.term_delta), (first, gap));
}

#[test]
fn payback_ages_both_portfolios_and_can_expire_before_recovering_the_fee() {
    let mut g = ready();
    // Mature market and fresh ASI model. A constant-rate estimate would
    // break even before the 77-day expiry. Ageing consumes that margin.
    g.office = 2;
    g.tech.fill(true);
    g.won = true;
    g.cycle = 12;
    g.rep = 100;
    g.rigs = vec![6; 6];
    g.migrate_machines();
    let r = g.run.as_mut().unwrap();
    r.plan = Plan {
        kind: 13,
        ..Plan::default()
    };
    r.stage = BRIEFS[13].phases.len() - 1;
    r.due = g.day + 20;
    r.quality = 99;
    r.assurance = 99;
    r.audit = true;
    g.shipped[13] = 1;
    g.day = 16;
    let q = g.host_projection().unwrap();
    assert_eq!(q.term_days, 77);
    assert!(q.daily > 0);
    assert!(q.upfront + q.daily * q.term_days > q.license, "{q:?}");
    assert!(q.term_delta < 0 && q.break_even_days.is_none(), "{q:?}");
    check_payback(&g);
    // Replacing a younger rival service, reduced prices, an older model
    // about to stop earning and rationed compute all change this comparison.
    for age in [0, 7, 42, 76, 100] {
        for price in 0..3 {
            g.apis = vec![
                Api {
                    age,
                    price,
                    student: true,
                    ..api(13)
                },
                Api {
                    age: 150,
                    compact: true,
                    ..api(9)
                },
                api(11),
            ];
            check_payback(&g);
        }
    }
}

#[test]
fn frequent_editions_use_their_delivery_day_for_postgame_fees() {
    let mut g = ready();
    g.shipped[0] = 2;
    g.release(false).unwrap();
    let last = g.day;
    let usual = g.license_demand(0, last);
    assert_eq!((usual.percent, usual.recovers), (76, None));
    g.won = true;
    g.deadline = last + 60;
    let p = Plan {
        curated: true,
        ..Default::default()
    };
    let q = g.forecast(p);
    for age in 0..=60 {
        let d = g.license_demand(0, last + age);
        assert_eq!(d.percent, 76 * age.max(6) / 60);
        assert_eq!(d.recovers, (age < 60).then_some(last + 60));
        assert_eq!(g.license_demand(1, last + age).percent, 100);
    }
    let mut rested = g.clone();
    rested.day += 60;
    let settled = rested.forecast(p);
    assert!(q.offer < settled.offer);
    g.start(p).unwrap();
    while g.run.as_ref().unwrap().phase() != 6 {
        if g.run.as_ref().unwrap().decision {
            g.review(true).unwrap();
        } else {
            g.tick();
        }
    }
    let quote = g.host_projection().unwrap();
    assert_eq!(quote.license, q.offer);
    assert_eq!(quote.upfront, q.offer / 4);
    let cash = g.cash;
    g.release(false).unwrap();
    assert_eq!(g.cash - cash, q.offer);
    assert_eq!(g.license_demand(0, g.day).recovers, Some(g.day + 60));
}

#[test]
fn frontier_clients_also_space_out_fourth_editions_before_asi() {
    use frontier_lab::community::Version;
    let mut g = Game::default();
    for kind in 0..BRIEFS.len() {
        for number in [2, 3] {
            g.shipped[kind] = number;
            g.library.remember(Version {
                day: g.day,
                number,
                kind,
                arch: 0,
                score: 99,
                assurance: 99,
                student: false,
            });
            let quote = g.license_demand(kind, g.day + 15);
            if number == 3 && matches!(kind, 7 | 9..=13) {
                assert_eq!((quote.percent, quote.recovers), (19, Some(g.day + 60)));
                assert_eq!(g.license_demand(kind, g.day + 60).percent, 76);
            } else {
                assert_eq!((quote.percent, quote.recovers), (quote.usual, None));
            }
        }
    }
}

#[test]
fn monitoring_only_slows_future_losses_on_both_unlock_paths() {
    for publish in [false, true] {
        let mut g = Game::default();
        g.day = g.paper_rival_day(8).max(g.paper_rival_day(7));
        g.read_paper(7).unwrap();
        g.apis = vec![
            Api { age: 81, ..api(0) },
            Api { age: 230, ..api(4) },
            Api {
                age: 115,
                ..api(10)
            },
            Api { age: 39, ..api(11) },
        ];
        let before = g.api_bills();
        assert!(before[0].potential > 0);
        assert_eq!(g.apis[0].paying_days(&g), 149);
        if publish {
            g.papers.ready[8] = g.day;
            g.publish_paper(8).unwrap();
        } else {
            g.read_paper(8).unwrap();
        }
        assert_eq!(g.api_bills(), before, "no immediate sales boost");
        assert_eq!(g.apis[0].paying_days(&g), 298);
        for a in &g.apis[1..] {
            assert_eq!((a.paying_days(&g), a.value(&g)), (0, 0));
        }
        for projected in g.aging_curve() {
            assert_eq!(projected, g.income());
            for a in &mut g.apis {
                a.age += 30;
            }
        }
    }
}

#[test]
fn monitoring_counts_incidents_at_the_rate_then_in_force_and_resets_on_rehosting() {
    let mut g = ready();
    g.day = g.paper_rival_day(8).max(g.paper_rival_day(7));
    g.read_paper(7).unwrap();
    g.apis.push(Api { age: 41, ..api(0) });
    g.event = Some(2);
    g.resolve(false).unwrap(); // +40 before Monitoring
    g.read_paper(8).unwrap();
    g.event = Some(10);
    g.resolve(false).unwrap(); // +30 after Monitoring
    assert_eq!(g.apis[0].age, 111);
    assert_eq!(g.apis[0].paying_days(&g), 460 - 2 * 81 - 30);
    assert_eq!(g.expiring_at_asi(), 1);
    let mut retired = g.clone();
    retired.retire(0).unwrap();
    assert!(retired.valid_inference());
    check_payback(&g);
    g.release(true).unwrap();
    assert!(g.valid_inference());
    assert_eq!(g.apis[0].paying_days(&g), 460);
    assert_eq!(g.expiring_at_asi(), 0);
}
