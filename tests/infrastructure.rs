//! Exchange actions must leave every job and endpoint in a usable state.
mod endpoints;
use frontier_lab::{
    catalog::{BRIEFS, COST},
    infrastructure::{CARDS, SERVICE, UPGRADE},
    market::{LEASE_TERM, quote},
    sim::{Api, Game, Plan},
};

fn lab() -> Game {
    Game {
        cash: 2_000_000,
        office: 2,
        next_event: 10_000,
        ..Game::default()
    }
}
fn api(kind: usize) -> Api {
    endpoints::standard(kind, 99)
}
fn snapshot(g: &Game) -> Vec<u8> {
    serde_json::to_vec(g).unwrap()
}
fn parallel(g: &mut Game, kind: usize) {
    g.tech[0] = true;
    g.hire(1).unwrap();
    g.hire(2).unwrap();
    g.selection = Some(0b11);
    g.start(Plan {
        kind,
        ..Plan::default()
    })
    .unwrap();
    g.selection = Some(0b100);
    g.start(Plan::default()).unwrap();
    assert_eq!(g.run.as_ref().unwrap().plan.kind, 0);
    assert_eq!(g.parallel[0].plan.kind, kind);
    assert!(g.valid_rosters());
}

#[test]
fn card_upgrades_use_live_prices_socket_credit_and_exact_power_budgets() {
    let mut g = lab();
    assert_eq!((g.raw(), g.power(), g.pc_watts(0)), (1, 4, 110));
    assert_eq!(g.sockets(0), [Some(0), None, None]);
    g.day = 17;
    let retail = (CARDS[1].list * quote(g.day).index + 50) / 100;
    let cash = g.cash;
    assert_eq!(g.card_cost(0, 1, 1), retail);
    g.fit_card(0, 1, 1).unwrap();
    assert_eq!(g.cash, cash - retail);
    assert_eq!((g.raw(), g.total_memory(), g.device_memory()), (3, 18, 12));
    let before = snapshot(&g);
    for (bay, id) in [(2, 0), (3, 1), (1, 0), (1, 1), (0, 2), (0, 99)] {
        assert!(g.fit_card(0, bay, id).is_err());
        assert_eq!(snapshot(&g), before);
    }
    let credit = CARDS[0].list / 2;
    assert_eq!(g.card_cost(0, 0, 1), retail - credit);
    g.fit_card(0, 0, 1).unwrap();
    assert_eq!(g.cash, cash - 2 * retail + credit);
    assert_eq!((g.pc_watts(0), g.power()), (350, 13));
    assert_eq!(
        g.trade_in(0),
        (COST[0] - CARDS[0].list + 2 * CARDS[1].list) / 2
    );
    let old = g.sockets(0);
    let cost = g.rehouse_cost();
    let balance = g.cash;
    g.rehouse(0).unwrap();
    assert_eq!(g.sockets(0), old);
    assert_eq!(g.cash, balance - cost);
    assert_eq!((g.power(), g.pc_watts(0)), (15, 350));
    g.fit_card(0, 2, 2).unwrap();
    g.fit_card(0, 0, 2).unwrap();
    assert_eq!(g.pc_watts(0), 735);
    assert!(g.fit_card(0, 1, 2).is_err());
    assert_eq!(g.device_count(0), 3);
    assert!(g.valid_infrastructure());
    let before = g.cash;
    g.sell_card(0, 0).unwrap();
    assert_eq!(g.cash, before + CARDS[2].list / 2);
    assert!(g.sell_card(0, 0).is_err());
    g.sell_card(0, 2).unwrap();
    assert!(g.sell_card(0, 1).is_err());
    assert!(g.valid_infrastructure());
}

#[test]
fn purchase_and_sale_previews_match_every_change_except_the_journal_entry() {
    fn check(mut preview: Game, lab: &Game) {
        assert_eq!(lab.log.len(), preview.log.len() + 1);
        preview.log.clone_from(&lab.log);
        assert_eq!(snapshot(&preview), snapshot(lab));
    }
    let mut g = lab();
    g.day = 17;
    g.apis.push(api(0));
    let before = snapshot(&g);
    let fitted = g.proposed_card(0, 1, 1).unwrap().after;
    assert_eq!(snapshot(&g), before);
    g.fit_card(0, 1, 1).unwrap();
    check(fitted, &g);
    let sold = g.proposed_sale(0, 1).unwrap().0.after;
    g.sell_card(0, 1).unwrap();
    check(sold, &g);
    let tower = g.proposed_purchase(1, 0).unwrap().after;
    g.buy(1, 0).unwrap();
    check(tower, &g);
}

#[test]
fn a_parallel_run_keeps_its_local_cu_even_with_a_large_cloud_lease() {
    let mut g = lab();
    g.fit_card(0, 1, 1).unwrap();
    parallel(&mut g, 2);
    g.lease(1).unwrap();
    assert_eq!(g.raw(), BRIEFS[2].units);
    assert!(g.capacity() > g.raw());
    let before = snapshot(&g);
    let why = g.sale_lock(0, 0).unwrap();
    assert!(why.contains(BRIEFS[2].title) && why.contains("CU"));
    assert_eq!(g.sell_card(0, 0).unwrap_err(), why);
    assert_eq!(snapshot(&g), before);
    g.fit_card(0, 0, 1).unwrap();
    g.buy(0, 1).unwrap();
    g.sell_card(0, 0).unwrap();
    assert_eq!(g.raw(), BRIEFS[2].units);
    assert!(g.valid_infrastructure());
}

#[test]
fn an_old_parallel_run_below_its_baseline_can_recover_over_multiple_purchases() {
    let mut g = lab();
    g.rigs = vec![1, 1];
    parallel(&mut g, 14);
    // Older lab versions allowed selling the hardware used by this run.
    g.rigs = vec![0];
    let p = g.parallel[0].plan;
    assert!(g.raw() < BRIEFS[p.kind].units);
    assert!(!g.training_fit(&p).fits());
    g.buy(1, 0).unwrap();
    assert!(g.raw() < BRIEFS[p.kind].units);
    assert!(g.training_fit(&p).fits());
    g.buy(1, 1).unwrap();
    assert_eq!(g.raw(), BRIEFS[p.kind].units);
    assert!(g.valid_infrastructure() && g.valid_rosters());
}

#[test]
fn losing_the_only_large_gpu_can_strand_a_parallel_job_with_enough_compute() {
    let mut g = lab();
    g.rigs = vec![1, 0, 0, 0];
    for slot in 0..4 {
        g.fit_card(slot, 1, 0).unwrap();
    }
    g.fit_card(0, 2, 0).unwrap();
    parallel(&mut g, 14);
    assert_eq!(g.raw() - CARDS[2].cu, BRIEFS[14].units);
    let before = snapshot(&g);
    let why = g.sell_card(0, 0).unwrap_err();
    assert!(why.contains("memory") && why.contains(BRIEFS[14].title));
    assert_eq!(snapshot(&g), before);
    g.tech[3] = true;
    g.tech[4] = true;
    g.sell_card(0, 0).unwrap();
    assert_eq!(g.device_memory(), 6);
    assert!(g.training_fit(&g.parallel[0].plan).fits());
}

#[test]
fn even_a_faster_machine_cannot_remove_the_second_tensor_device() {
    let mut g = lab();
    g.fit_card(0, 1, 0).unwrap();
    g.tech.fill(true);
    g.apis = vec![api(0), api(3)];
    g.toggle_optimization(1, 5).unwrap();
    let before = snapshot(&g);
    let why = g.purchase_lock(1, 0).unwrap();
    assert!(why.contains("tensor") && why.contains(BRIEFS[3].title));
    assert_eq!(g.buy(1, 0).unwrap_err(), why);
    assert!(g.sell_card(0, 1).is_err());
    assert_eq!(snapshot(&g), before);
    assert!(g.valid_inference());
    g.toggle_optimization(1, 5).unwrap();
    let cost = g.kit_cost(1, 0);
    let cash = g.cash;
    g.buy(1, 0).unwrap();
    assert_eq!(g.cash, cash - cost);
    assert_eq!(g.sockets(0), [Some(2), None, None]);
    assert!(g.valid_infrastructure() && g.valid_inference());
}

#[test]
fn all_deployed_models_must_still_fit_after_a_sale() {
    let mut g = lab();
    g.rigs = vec![1];
    g.fit_card(0, 1, 0).unwrap();
    g.apis = vec![api(0), api(6)];
    let before = snapshot(&g);
    assert!(g.sell_card(0, 0).unwrap_err().contains(BRIEFS[6].title));
    assert_eq!(snapshot(&g), before);
    g.tech[6] = true;
    g.toggle_compact(1).unwrap();
    g.sell_card(0, 0).unwrap();
    assert!(g.inference_fit(&g.apis[1]).fits());
    assert!(g.load() > g.capacity());
    let before = snapshot(&g);
    assert!(g.toggle_compact(1).unwrap_err().contains("memory"));
    assert_eq!(snapshot(&g), before);
    g.fit_card(0, 0, 2).unwrap();
    g.toggle_compact(1).unwrap();
    assert_eq!(g.apis[1].score, 99);
}

#[test]
fn a_capacity_upgrade_respects_feed_service_and_fixed_cloud_bills() {
    let mut g = lab();
    g.day = 10;
    g.tech[3] = true;
    g.tech[4] = true;
    g.rigs = vec![3; 5];
    assert_eq!((g.rack_demand(), g.supply()), (30, 32));
    assert!(g.valid_infrastructure());
    let before = snapshot(&g);
    assert!(g.buy(3, 5).unwrap_err().contains("kW"));
    assert_eq!(snapshot(&g), before);
    let (units, rate) = g.cloud_offer();
    g.lease(1).unwrap();
    let cash = g.cash;
    let bill = g.power();
    g.upgrade_feed().unwrap();
    assert_eq!(g.cash, cash - UPGRADE[1]);
    assert_eq!(g.power(), bill + SERVICE[1]);
    let price = g.kit_cost(3, 5);
    g.buy(3, 5).unwrap();
    assert_eq!(g.cash, cash - UPGRADE[1] - price);
    assert_eq!((g.rack_demand(), g.supply()), (36, 64));
    assert!(g.valid_infrastructure());
    let base = g.expenses() - rate;
    let before = g.cash;
    for day in 0..LEASE_TERM {
        assert_eq!((g.cloud(), g.cloud_cost()), (units, rate));
        assert_eq!(g.market.lease_days, LEASE_TERM - day);
        assert_eq!(g.capacity(), g.raw() + units);
        g.tick();
    }
    assert_eq!(g.cash, before - (base + rate) * LEASE_TERM);
    assert_eq!(g.expenses(), base);
    assert_eq!((g.cloud(), g.cloud_cost()), (0, 0));
    assert_ne!(g.cloud_offer().1, rate);
    assert_eq!(g.capacity(), g.raw());
}

#[test]
fn insufficient_funds_leave_both_the_machine_and_quote_untouched() {
    let mut g = lab();
    g.cash = 0;
    let before = snapshot(&g);
    assert_eq!(
        g.proposed_purchase(1, 0).unwrap().after.cash,
        -g.kit_cost(1, 0)
    );
    assert_eq!(
        g.proposed_card(0, 0, 2).unwrap().after.cash,
        -g.card_cost(0, 0, 2)
    );
    assert!(g.buy(1, 0).is_err());
    assert!(g.fit_card(0, 0, 2).is_err());
    assert!(g.rehouse(0).is_err());
    assert!(g.upgrade_feed().is_err());
    assert_eq!(snapshot(&g), before);
}

#[test]
fn saved_socket_layouts_are_checked_and_legacy_fleets_get_a_suitable_room() {
    let mut g = lab();
    let mut doc = serde_json::to_value(&g).unwrap();
    for invalid in [
        serde_json::json!([null, null, null]),
        serde_json::json!([3, null, null]),
        serde_json::json!([0, null, 0]),
        serde_json::json!([2, 2, null]),
    ] {
        doc["infra"]["cards"][0] = invalid;
        assert!(
            !serde_json::from_value::<Game>(doc.clone())
                .unwrap()
                .valid_infrastructure()
        );
    }
    g.office = 0;
    g.rigs = vec![2];
    g.migrate_machines();
    assert_eq!(g.office, 1);
    assert!(g.valid_infrastructure());
    g.office = 2;
    g.rigs = vec![6; 6];
    g.migrate_machines();
    assert_eq!(g.infra.feed, 3);
    assert!(g.valid_infrastructure());
}
