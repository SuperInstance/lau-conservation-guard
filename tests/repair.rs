use lau_conservation_guard::*;
use OperationType::*;

#[test]
fn nan_and_infinite_costs_are_refused() {
    let mut g = ConservationGuard::new(10.0);
    for c in [f64::NAN, f64::INFINITY, -1.0] {
        assert!(g.spend(TileQuery, "r", "m", c).is_err(), "{c}");
        assert!(!g.can_afford(c, "r", 1), "{c}");
    }
    assert!(g.spend(TileQuery, "r", "m", 1e12).is_err());
    assert_eq!(g.remaining(), 10.0);
    let n = ConservationGuard::new(f64::NAN);
    assert_eq!(n.remaining(), 0.0);
}

#[test]
fn a_receipt_refunds_once_and_only_if_issued() {
    let mut g = ConservationGuard::new(10.0);
    let r = g.spend(TileQuery, "r", "m", 4.0).unwrap();
    g.spend(TileQuery, "r", "m", 4.0).unwrap();
    g.refund(r.clone());
    g.refund(r.clone());
    assert_eq!(g.remaining(), 6.0);
    let mut fake = r;
    fake.cost = 100.0;
    g.refund(fake);
    assert_eq!(g.remaining(), 6.0);
}

#[test]
fn receipts_still_refund_after_save_and_load() {
    let mut g = ConservationGuard::new(10.0);
    g.set_autonomy_limit(1, f64::INFINITY);
    let r = g.spend(TextResponse(3), "r", "m", 3.0).unwrap();
    let mut h: ConservationGuard =
        serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
    h.refund(r.clone());
    h.refund(r);
    assert_eq!(h.remaining(), 10.0);
}

#[test]
fn report_adds_operations_of_one_kind() {
    let mut g = ConservationGuard::new(100.0);
    g.spend(TextResponse(1), "r", "m", 1.0).unwrap();
    g.spend(TextResponse(2), "r", "m", 2.0).unwrap();
    g.spend(TextResponse(4), "r", "m", 4.0).unwrap();
    assert_eq!(g.report().by_operation["TextResponse"], 7.0);
}

#[test]
fn degradation_never_allows_what_does_not_fit() {
    use DegradationStrategy::*;
    let cheap = GracefulDegradation::new(CheapOnly { threshold: 5.0 });
    assert!(!cheap.should_allow(3.0, 0.0));
    assert!(!cheap.should_allow(-3.0, 10.0));
    assert!(cheap.should_allow(3.0, 10.0));
    assert!(!GracefulDegradation::new(CriticalOnly).should_allow(3.0, 10.0));
}

#[test]
fn verify_conservation_checks_the_books() {
    let mut g = ConservationGuard::new(1e9);
    for i in 0..1000 {
        g.spend(TileQuery, "r", "m", 0.1 + i as f64 * 1e-3).unwrap();
    }
    assert!(g.verify_conservation());
    g.spent -= 5.0;
    assert!(!g.verify_conservation());
}

#[test]
fn a_nan_limit_denies() {
    let mut g = ConservationGuard::new(10.0);
    g.set_autonomy_limit(1, f64::NAN);
    assert!(!g.can_afford(1.0, "r", 1));
}
