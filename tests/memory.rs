//! Verify the placement shown in the UI against real training, hosting and
//! tuning actions. Footprints are decimal MB and cards are sold in GB.
mod endpoints;
use frontier_lab::{
    memory::Fit,
    sim::{Game, Plan},
};

fn plan(kind: usize) -> Plan {
    Plan {
        kind,
        ..Plan::default()
    }
}

fn service(kind: usize) -> Game {
    let mut g = Game {
        office: 2,
        cash: 1_000_000,
        next_event: 10_000,
        apis: vec![endpoints::standard(kind, 99)],
        ..Game::default()
    };
    g.tech.fill(true);
    g
}

#[test]
fn tensor_parallelism_actually_divides_a_layer_and_duplicates_workspace() {
    let mut g = service(5);
    g.rigs = vec![1, 1];
    let base = g.inference_fit(&g.apis[0]);
    assert_eq!(
        (base.fit, base.shards, base.per_device),
        (Fit::Single, 1, 9500)
    );
    let initial = g.inference_stats(0).unwrap();
    g.toggle_optimization(0, 5).unwrap();
    let split = g.inference_fit(&g.apis[0]);
    assert_eq!(
        (split.fit, split.shards, split.per_device),
        (Fit::Split, 2, 6800)
    );
    assert_eq!(split.footprint, base.footprint);
    assert_eq!(g.memory_used(), 2 * 6800);
    assert_eq!(g.memory_used() - base.resident(), base.footprint.workspace);
    assert!(g.inference_stats(0).unwrap().first_ms < initial.first_ms);
    assert!(g.valid_inference());
    g.toggle_optimization(0, 5).unwrap();
    assert_eq!(g.inference_fit(&g.apis[0]), base);
    assert_eq!(g.inference_stats(0), Some(initial));
    g.toggle_compact(0).unwrap();
    let compact = g.inference_fit(&g.apis[0]);
    assert!(g.memory_advice(&plan(5), compact, true).contains("8-bit"));
}

#[test]
fn a_mixed_pair_cannot_pretend_both_gpus_have_the_larger_capacity() {
    let mut g = service(5);
    g.rigs = vec![1, 0];
    assert_eq!(g.inference_fit(&g.apis[0]).fit, Fit::Single);
    g.toggle_optimization(0, 5).unwrap();
    let spill = g.inference_fit(&g.apis[0]);
    assert_eq!(
        (spill.fit, spill.shards, spill.available),
        (Fit::Offload, 2, 6000)
    );
    assert!(spill.speed < 100);
    g.fit_card(1, 0, 1).unwrap();
    let split = g.inference_fit(&g.apis[0]);
    assert_eq!(
        (split.fit, split.shards, split.available),
        (Fit::Split, 2, 12000)
    );
    assert_eq!(split.speed, 100);

    let mut larger = service(7);
    larger.rigs = vec![1, 0];
    assert_eq!(larger.inference_fit(&larger.apis[0]).fit, Fit::Offload);
    assert!(
        larger
            .toggle_optimization(0, 5)
            .unwrap_err()
            .contains("memory")
    );
    assert_eq!(larger.inference[7], 0);
    assert!(larger.valid_inference());
}

#[test]
fn only_the_neural_dispatch_architecture_can_split_a_layer() {
    let mut g = service(8);
    g.rigs = vec![2];
    for arch in [0, 1] {
        g.apis[0].arch = arch;
        assert_eq!(g.apis[0].plan().parameters(), 0);
        let fit = g.inference_fit(&g.apis[0]);
        assert!(
            g.memory_advice(&g.apis[0].plan(), fit, true)
                .contains("feature data")
        );
        assert!(g.toggle_optimization(0, 5).unwrap_err().contains("neural"));
    }
    g.inference[8] = (1 << 5) | (1 << 7);
    assert!(!g.valid_inference());
    g.migrate_inference();
    assert_eq!(g.inference[8], 1 << 7);
    assert!(g.valid_inference());
    g.apis[0].arch = 2;
    assert!(g.apis[0].plan().parameters() > 0);
    g.toggle_optimization(0, 5).unwrap();
    g.migrate_inference();
    assert!(g.optimization_enabled(0, 5) && g.valid_inference());
    assert_eq!(g.inference_fit(&g.apis[0]).shards, 2);
}

#[test]
fn a_memory_lock_applies_to_the_switch_without_invalidating_the_save() {
    let mut g = service(5);
    assert_eq!(g.inference_fit(&g.apis[0]).fit, Fit::Offload);
    assert!(g.optimization_lock(0, 2).unwrap().contains("memory"));
    assert!(g.toggle_optimization(0, 2).is_err());
    assert_eq!(g.inference[5], 0);
    // A paged cache fits in the staging limit. Turning off paging alone
    // exceeds it, but disabling the whole cache must always be possible.
    g.inference[5] = (1 << 2) | (1 << 3);
    assert!(g.inference_fit(&g.apis[0]).fits());
    assert!(g.valid_inference());
    let before = serde_json::to_vec(&g).unwrap();
    assert!(g.toggle_optimization(0, 3).is_err());
    assert_eq!(serde_json::to_vec(&g).unwrap(), before);
    assert!(g.valid_inference());
    g.toggle_optimization(0, 2).unwrap();
    assert_eq!(g.inference[5], 0);
    // Pre-check saves may already have an oversized cache.
    g.inference[5] = 1 << 2;
    assert!(!g.inference_fit(&g.apis[0]).fits());
    assert!(g.valid_inference());
    g.toggle_optimization(0, 2).unwrap();
    assert!(g.inference_fit(&g.apis[0]).fits());
}

#[test]
fn legacy_models_can_be_repaired_in_steps_even_if_one_upgrade_is_insufficient() {
    let mut g = service(10);
    assert_eq!(g.inference_fit(&g.apis[0]).fit, Fit::TooLarge);
    assert!(g.toggle_optimization(0, 1).is_err());
    g.buy(1, 0).unwrap();
    assert_eq!(g.inference_fit(&g.apis[0]).fit, Fit::TooLarge);
    g.toggle_compact(0).unwrap();
    assert_eq!(g.inference_fit(&g.apis[0]).fit, Fit::Offload);
    assert!(g.toggle_compact(0).is_err());
    g.buy(3, 0).unwrap();
    g.toggle_compact(0).unwrap();
    assert_eq!(g.inference_fit(&g.apis[0]).fit, Fit::Split);
}

#[test]
fn a_larger_rack_can_help_an_oversized_run_even_at_the_speed_floor() {
    let mut g = Game {
        cash: 1_000_000,
        office: 2,
        rigs: vec![2; 6],
        ..Game::default()
    };
    g.tech[3] = true;
    g.tech[4] = true;
    g.start(Plan::default()).unwrap();
    // Simulate a job from before the local memory requirement.
    let p = plan(13);
    g.run.as_mut().unwrap().plan = p;
    let old = g.training_fit(&p);
    assert_eq!((old.fit, old.shards, old.speed), (Fit::TooLarge, 24, 25));
    g.buy(3, 0).unwrap();
    let improved = g.training_fit(&p);
    assert_eq!(
        (improved.fit, improved.shards, improved.speed),
        (Fit::TooLarge, 28, 25)
    );
    assert!(improved.per_device < old.per_device);
    assert_eq!(improved.available, old.available);
}

#[test]
fn training_can_partition_within_a_tower_before_linking_machines() {
    let mut g = Game {
        office: 2,
        cash: 100_000,
        rigs: vec![1, 1],
        ..Game::default()
    };
    let p = plan(5);
    g.fit_card(0, 1, 2).unwrap();
    g.fit_card(1, 1, 2).unwrap();
    assert_eq!(g.total_memory(), 96);
    assert_eq!(g.training_fit(&p).fit, Fit::TooLarge);
    g.tech[3] = true;
    let local = g.training_fit(&p);
    assert_eq!(
        (local.fit, local.shards, local.per_device),
        (Fit::Offload, 2, 31_700)
    );
    assert!(
        g.memory_advice(&p, local, false)
            .contains("Fast interconnects")
    );
    g.tech[4] = true;
    let linked = g.training_fit(&p);
    assert_eq!(
        (linked.fit, linked.shards, linked.per_device),
        (Fit::Split, 4, 20_900)
    );
    assert_eq!(linked.footprint, local.footprint);
    assert_eq!(g.memory_for(&p), 21);
}

#[test]
fn advice_checks_existing_interconnects_before_recommending_more_hardware() {
    let mut g = Game {
        office: 2,
        rigs: vec![2; 6],
        ..Game::default()
    };
    g.tech[3] = true;
    let p = plan(7);
    let old = g.training_fit(&p);
    assert_eq!((old.shards, old.per_device), (4, 69_900));
    let advice = g.memory_advice(&p, old, false);
    assert!(
        advice.contains("Fast interconnects") && advice.contains("24 GPUs"),
        "{advice}"
    );
    g.tech[4] = true;
    let linked = g.training_fit(&p);
    assert_eq!(
        (linked.fit, linked.shards, linked.per_device),
        (Fit::Split, 24, 23_900)
    );
    let larger = plan(13);
    let advice = g.memory_advice(&larger, g.training_fit(&larger), false);
    assert!(advice.contains("slots are occupied"), "{advice}");
}

#[test]
fn lora_reduces_tuning_memory_without_shrinking_the_base_model() {
    let mut g = Game {
        rigs: vec![1],
        ..Game::default()
    };
    for kind in [5, 14, 16] {
        let full = plan(kind);
        let lora = Plan { recipe: 1, ..full };
        let (a, b) = (g.fit_phase(&full, true), g.fit_phase(&lora, true));
        assert_eq!(a.footprint.weights, b.footprint.weights);
        assert!(b.footprint.state < a.footprint.state);
        assert!(b.footprint.workspace < a.footprint.workspace);
        assert_eq!(
            full.serving_memory(false, false, 0),
            lora.serving_memory(false, false, 0)
        );
        if kind == 5 {
            assert_eq!(g.training_fit(&lora), g.training_fit(&full));
        } else {
            assert!(g.training_fit(&lora).per_device < g.training_fit(&full).per_device);
        }
    }
    let p = plan(5);
    let base = g.training_fit(&p);
    g.tech[5] = true;
    let mixed = g.training_fit(&p);
    assert_eq!(mixed.footprint.weights * 2, base.footprint.weights);
    assert!(mixed.footprint.workspace < base.footprint.workspace);
    assert!(mixed.footprint.state > base.footprint.state);
    let full = p.serving_memory(false, false, 0);
    let student = p.serving_memory(true, false, 0);
    assert!(student.weights < full.weights && student.workspace < full.workspace);
    assert_eq!(p.serving_memory(false, true, 0).weights * 2, full.weights);
}

#[test]
fn cloud_rentals_add_compute_but_cannot_resolve_local_memory_conflicts() {
    let mut g = service(16);
    let initial = g.inference_stats(0).unwrap();
    g.apis.push(service(3).apis.remove(0));
    let slowed = g.inference_stats(0).unwrap();
    assert!(slowed.rate < initial.rate && slowed.first_ms > initial.first_ms);
    let used = g.memory_used();
    assert!(used > g.total_memory() * 1000);
    g.lease(1).unwrap();
    assert!(g.capacity() > g.raw());
    assert_eq!(g.inference_stats(0), Some(slowed));
    assert_eq!(g.memory_used(), used);
    g.retire(1).unwrap();
    assert_eq!(g.inference_stats(0), Some(initial));
}

#[test]
fn simultaneous_fits_share_resident_memory_and_the_forecast_matches_actual_days() {
    let mut g = service(5);
    g.tech.fill(false);
    g.tech[0] = true;
    g.buy(1, 0).unwrap();
    for role in [1, 2, 3] {
        g.hire(role).unwrap();
    }
    let masks = [(0, 1), (2, 3)].map(|(i, j)| (1 << g.team[i].name) | (1 << g.team[j].name));
    let p = Plan {
        kind: 15,
        curated: true,
        ..Default::default()
    };
    assert_eq!(g.forecast(p).swapping_days, 0);
    g.selection = Some(masks[0]);
    let inspector = Plan {
        kind: 2,
        curated: true,
        ..Default::default()
    };
    g.start(inspector).unwrap();
    g.selection = Some(masks[1]);
    let quote = g.forecast(p);
    assert!(quote.swapping_days > 0);
    let (peak_day, peak) = quote.peak_pool.unwrap();
    assert!(peak_day > g.day);
    assert!(peak.fitting_percent() < 100);
    assert_eq!(
        g.projected_pool(&p).fitting_percent(),
        100,
        "still preparing examples"
    );
    let mut larger = g.clone();
    larger.fit_card(0, 1, 1).unwrap();
    assert_eq!(larger.forecast(p).swapping_days, 0);
    let mut retired = g.clone();
    retired.retire(0).unwrap();
    assert_eq!(retired.forecast(p).swapping_days, 0);
    let start = g.day;
    let mut swaps = 0;
    g.start(p).unwrap();
    let expected = g.training_fit(&p).resident() + g.training_fit(&inspector).resident();
    let mut seen = false;
    for _ in 0..200 {
        if let Some(r) = &g.run
            && r.decision
        {
            g.review(true).unwrap();
        } else if let Some(r) = &g.run
            && r.phase() == 6
        {
            let target = r.plan.kind == p.kind;
            g.release(false).unwrap();
            if target {
                break;
            }
        } else {
            assert!(!g.paused());
            if g.jobs().filter(|r| r.fitting()).count() == 2 {
                let pool = g.gpu_pool();
                if !seen {
                    assert_eq!(peak_day, g.day);
                    assert_eq!(peak, pool);
                    seen = true;
                }
                assert_eq!(pool.training, expected);
                assert_eq!(pool.serving, g.memory_used());
                assert_eq!(pool, g.projected_pool(&p));
                assert_eq!(pool, g.projected_pool(&inspector));
                assert!(pool.fitting_percent() < 100);
                swaps += 1;
            }
            g.tick()
        }
    }
    assert!(seen && g.shipped[p.kind] > 0);
    assert_eq!(g.day - start, quote.days);
    assert_eq!(swaps, quote.swapping_days);
    assert_eq!(g.gpu_pool().fitting_percent(), 100);
}

#[test]
fn grouped_queries_share_kv_and_sparse_routing_changes_active_work() {
    let g = service(4);
    for kind in 4..=6 {
        let base = plan(kind);
        let grouped = Plan { arch: 1, ..base };
        let long = Plan { arch: 2, ..base };
        let train = |p| g.training_fit(&p).footprint.workspace;
        let cache = |p: Plan| p.serving_memory(false, false, 0).workspace;
        assert!(grouped.parameters() < base.parameters());
        assert_eq!(long.parameters(), base.parameters());
        assert!(cache(grouped) < cache(base) && cache(base) < cache(long));
        assert!(cache(grouped) * train(base) < train(grouped) * cache(base));
    }
    let default = plan(7);
    let top1 = Plan { arch: 1, ..default };
    let shared = Plan { arch: 2, ..default };
    assert_eq!(top1.parameters(), default.parameters());
    assert!(top1.active_parameters() < default.active_parameters());
    assert!(shared.active_parameters() > default.active_parameters());
    assert_eq!(
        shared.parameters() - default.parameters(),
        shared.active_parameters() - default.active_parameters()
    );
    for p in [default, top1, shared] {
        assert!(p.active_parameters() < p.parameters());
        assert_eq!(
            p.serving_memory(false, false, 0).weights,
            p.parameters() * 2
        );
    }
}
