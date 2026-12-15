//! Vendors: stock by day, prices by standing (rules/src/trade.rs).

use solvane_rules::trade::Market;
use solvane_rules::Rules;
use std::sync::OnceLock;

fn rules() -> &'static Rules {
    static R: OnceLock<Rules> = OnceLock::new();
    R.get_or_init(|| Rules::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../data")).unwrap())
}

#[test]
fn a_vendor_lays_out_the_same_table_on_the_same_day_and_a_new_one_the_next() {
    let r = rules();
    let m = Market {
        levels: [1, 5],
        capital: true,
    };
    let a = r.vendor_stock("smith", "brask", m, 3).unwrap();
    assert_eq!(a, r.vendor_stock("smith", "brask", m, 3).unwrap());
    assert_ne!(a, r.vendor_stock("smith", "brask", m, 4).unwrap());
    let loom = a.iter().filter(|w| w.loom_forged).count();
    assert_eq!(loom as u32, r.economy.vendors.procedural_stock);
    for w in &a {
        let item = w.thing.gear().expect("a smith sells gear");
        assert!(
            (1..=5).contains(&item.ilvl) || w.loom_forged,
            "{}",
            item.ilvl
        );
        let kind = &r.base(&item.base).unwrap().kind;
        assert!(r.trade("smith").unwrap().wares.contains(kind), "{kind}");
    }
    let village = Market {
        levels: [1, 5],
        capital: false,
    };
    assert!(r
        .vendor_stock("smith", "brask", village, 3)
        .unwrap()
        .iter()
        .all(|w| !w.loom_forged));
}

#[test]
fn standing_and_race_move_prices_and_a_dubious_vendor_will_not_trade() {
    let r = rules();
    let kindly = r.trade_mod(Some(600.0), "elf").unwrap();
    let cold = r.trade_mod(Some(-200.0), "elf").unwrap();
    assert!(kindly < 0.0 && cold > 0.0);
    assert!(r.trade_mod(Some(-600.0), "elf").is_none());
    assert!(r.trade_mod(Some(600.0), "human").unwrap() < kindly);
    // Selling never pays more than buying costs.
    for m in [-0.2, 0.0, 0.15] {
        assert!(r.sell_price(1000, 1, m) < r.buy_price(1000, 1, m));
    }
    assert_eq!(r.buy_price(1000, 3, 0.0), 3000);
    assert_eq!(r.sell_price(1000, 1, 0.0), 250);
}

/// Arnd (2026-12-12) sold eight trophies for 2 copper: every piece fetches
/// at least a copper, alone or in a stack, and never more than it costs.
#[test]
fn every_piece_sells_for_at_least_a_copper() {
    let r = rules();
    for m in [-0.2, 0.0, 0.15] {
        for v in [1, 2, 3, 5] {
            assert!(r.sell_price(v, 1, m) >= 1, "value {v} at {m}");
            assert!(r.sell_price(v, 8, m) >= 8, "8 of value {v} at {m}");
            assert!(r.sell_price(v, 1, m) <= r.buy_price(v, 1, m));
        }
    }
    assert_eq!(r.sell_price(1, 8, 0.0), 8);
    assert_eq!(r.sell_price(100, 8, 0.0), 200);
}

#[test]
fn every_trade_sells_something_and_bags_cost_more_as_levels_rise() {
    let r = rules();
    let m = Market {
        levels: [10, 18],
        capital: false,
    };
    for id in r.economy.trades.keys() {
        assert!(!r.vendor_stock(id, id, m, 0).unwrap().is_empty(), "{id}");
    }
    assert!(r.vendor_bag(30).unwrap().value > r.vendor_bag(1).unwrap().value);
}
