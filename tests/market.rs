//! Integration tests exercise the same clock and money flows used by the UI.
mod endpoints;
use frontier_lab::{
    catalog::*,
    market::{HardwareGate, LEASE_TERM, Market, quote},
    sim::{Game, Plan},
};

#[test]
fn market_changes_have_reasons_and_cannot_be_arbitraged() {
    let mut g = Game::default();
    let mut low = 100;
    let mut high = 100;
    for day in -28..=1600 {
        g.day = day;
        let q = quote(day);
        assert!(!q.news.is_empty());
        assert!((1..=12).contains(&(q.next_news - day)));
        assert_ne!(q.news, quote(q.next_news).news);
        assert!((78..=132).contains(&q.index));
        low = low.min(q.index);
        high = high.max(q.index);
        for (kind, &list) in COST.iter().enumerate() {
            g.rigs[0] = kind;
            let paid = g.kit_cost(kind, 1);
            assert_eq!(paid, (list * q.index + 50) / 100);
            assert!(paid > g.trade_in(0));
            if kind + 1 < KIT.len() {
                assert_eq!(g.kit_cost(kind + 1, 0), g.kit_cost(kind + 1, 1) - list / 2);
                // The trade-in can't buy the new machine outright.
                assert!(g.kit_cost(kind + 1, 0) > 0);
            }
        }
    }
    assert!(low <= 85 && high >= 120);
    assert_eq!(quote(1).index, 100);
}

#[test]
fn store_honors_price_credit_and_slot_limits() {
    let mut g = Game {
        day: 20,
        ..Default::default()
    };
    assert!(quote(g.day).index < 100);
    let with_credit = g.kit_cost(1, 0);
    let starting = g.cash;
    g.buy(1, 0).unwrap();
    assert_eq!(g.cash, starting - with_credit);
    assert_eq!(g.rigs, vec![1]);
    let before = g.cash;
    for (kind, slot) in [(0, 0), (1, 0), (1, 2), (1, 3), (2, 0), (KIT.len(), 0)] {
        assert!(g.buy(kind, slot).is_err());
        assert_eq!(g.cash, before);
        assert_eq!(g.rigs, vec![1]);
    }
    let full_price = g.kit_cost(1, 1);
    g.buy(1, 1).unwrap();
    assert_eq!(g.cash, before - full_price);
    assert_eq!(g.raw(), 8);
    g.tech[3] = true;
    assert!(g.buy(2, 0).is_err());
    assert_eq!(g.cash, before - full_price);
    assert_eq!(g.rigs, vec![1, 1]);
}

#[test]
fn hardware_roadmap_couples_research_and_successful_evaluation() {
    let mut g = Game {
        cash: 1_000_000,
        ..Default::default()
    };
    for k in [0, 1] {
        assert_eq!(g.hardware_gate(k), None)
    }
    assert_eq!(g.hardware_gate(2), Some(HardwareGate::Office(1)));
    assert!(g.buy(2, 0).is_err());
    g.expand().unwrap();
    for k in [2, 3] {
        assert_eq!(g.hardware_gate(k), Some(HardwareGate::Research(k + 1)));
        g.tech[k + 1] = true;
        g.buy(k, 0).unwrap();
        assert_eq!(g.raw(), POWER[k]);
    }
    assert_eq!(g.hardware_gate(4), Some(HardwareGate::Office(2)));
    g.expand().unwrap();
    for (kind, project) in [(4, 7), (5, 9), (6, 12)] {
        assert_eq!(g.hardware_gate(kind), Some(HardwareGate::Project(project)));
        g.best[project] = BRIEFS[project].target;
        if project == 12 {
            // An impressive test score without safety clearance cannot unlock
            // access to the final hardware generation.
            assert!(g.buy(kind, 0).is_err());
            g.cleared[project] = true;
        }
        if kind == 4 {
            assert_eq!(g.hardware_gate(kind), Some(HardwareGate::Research(5)));
            g.tech[5] = true;
        }
        assert!(g.hardware_lock(kind).is_none());
        if kind == 6 {
            assert!(g.buy(kind, 0).is_err());
            g.upgrade_feed().unwrap();
        }
        g.buy(kind, 0).unwrap();
        assert_eq!(g.raw(), POWER[kind]);
        assert_eq!(g.power(), WATTS[kind] + g.feed_service());
    }
    assert!(g.buy(6, 1).is_err());
    g.upgrade_feed().unwrap();
    g.buy(6, 1).unwrap();
    assert!(g.raw() >= BRIEFS[13].units);
}

#[test]
fn rental_bills_seven_days_at_a_fixed_price_and_survives_saving() {
    let mut g = Game {
        day: 12,
        next_event: 1000,
        ..Default::default()
    };
    let (units, rate) = g.cloud_offer();
    let (cash, base) = (g.cash, g.expenses());
    g.lease(1).unwrap();
    assert_eq!(g.cash, cash);
    assert_eq!(g.raw(), 1);
    assert_eq!(g.capacity(), 1 + units);
    assert!(g.lease(1).is_err());
    g.event = Some(0);
    g.tick();
    assert_eq!(g.market.lease_days, LEASE_TERM);
    g.event = None;
    for elapsed in 0..LEASE_TERM {
        assert!(g.market.valid());
        assert_eq!(g.market.lease_days, LEASE_TERM - elapsed);
        assert_eq!(g.cloud_cost(), rate);
        assert_eq!(g.expenses(), base + rate);
        g.tick();
        g = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
    }
    assert_ne!(g.cloud_offer().1, rate);
    assert_eq!(g.cash, cash - LEASE_TERM * (base + rate));
    assert_eq!(g.cloud_cost(), 0);
    assert_eq!(g.capacity(), g.raw());
    assert_eq!(g.expenses(), base);
    assert!(g.market.valid());
}

#[test]
fn rental_does_not_upgrade_for_free_or_count_as_owned_capacity() {
    let mut g = Game {
        cash: 60_000,
        ..Game::default()
    };
    g.hire(1).unwrap();
    g.tech[0] = true;
    g.best[1] = BRIEFS[1].target;
    g.lease(1).unwrap();
    let (units, rate) = (g.cloud(), g.cloud_cost());
    assert!(g.capacity() >= BRIEFS[2].units);
    assert!(g.lock(2).is_some());
    g.expand().unwrap();
    assert_eq!((g.cloud(), g.cloud_cost()), (units, rate));
    g.lease(0).unwrap();
    assert_eq!((g.cloud(), g.cloud_cost()), (0, 0));
    assert!(g.lease(0).is_err());
    g.lease(1).unwrap();
    assert!(g.cloud() > units);
    g.buy(1, 0).unwrap();
    assert!(g.lock(2).is_none());
}

#[test]
fn rental_keeps_apis_running_and_accelerates_fitting_during_an_outage() {
    let mut g = Game {
        rigs: vec![1],
        apis: vec![endpoints::standard(3, 86)],
        ..Game::default()
    };
    assert_eq!(g.load(), g.raw());
    g.start(Plan::default()).unwrap();
    for _ in 0..10 {
        if g.fitting() {
            break;
        }
        g.tick();
    }
    assert!(g.fitting());
    g.throttle = 6;
    let local = g.capacity();
    let pace = g.pace(g.run.as_ref().unwrap());
    let income = g.income();
    assert_eq!(local, g.raw() / 2);
    assert!(g.served() < g.load());
    g.lease(1).unwrap();
    assert_eq!(g.capacity(), local + g.cloud());
    assert_eq!(g.served(), g.load());
    assert!(g.pace(g.run.as_ref().unwrap()) > pace);
    assert!(g.income() > income + g.cloud_cost());
    // Cooling applies to our building. The cloud contract is unchanged.
    let expenses = g.expenses();
    let bill = g.cloud_cost();
    g.fitout[1] = true;
    assert_eq!(g.cloud_cost(), bill);
    assert_eq!(g.expenses(), expenses - WATTS[1] + g.power_rate(WATTS[1]));
    g.lease(0).unwrap();
    assert!(g.served() < g.load());
}

#[test]
fn rental_rejects_unfunded_and_inconsistent_contracts() {
    let mut g = Game::default();
    g.cash = g.cloud_offer().1 - 1;
    assert!(g.lease(1).is_err());
    assert!(g.lease(2).is_err());
    assert_eq!(g.cloud(), 0);
    g.cash += 1;
    g.lease(1).unwrap();
    assert!(g.market.valid());
    for (days, units, rate) in [(0, 4, 30), (8, 4, 30), (7, 4, 0), (7, 8, 30), (7, 160, 30)] {
        let invalid: Market = serde_json::from_value(serde_json::json!({
            "lease_days": days, "units": units, "rate": rate
        }))
        .unwrap();
        assert!(!invalid.valid());
    }
}

#[test]
fn both_routes_to_the_research_agent_get_the_same_business_terms() {
    for kind in [7, 9] {
        let mut g = Game {
            office: 2,
            ..Default::default()
        };
        g.tech[5] = true;
        assert_eq!(g.credit_limit(), 40_000);
        assert_eq!(g.event_cost(), 2_400);
        g.best[kind] = BRIEFS[kind].target;
        assert!(g.hardware_lock(4).is_none());
        assert_eq!(g.cloud_offer().0, 160);
        assert_eq!(g.credit_limit(), 100_000);
        assert_eq!(g.event_cost(), 6_500);
        // A pre-existing loan is grandfathered and never grows implicitly.
        g.debt = 40_000;
        assert_eq!(g.credit_limit(), 40_000);
    }
}
