use ternary_beacon::*;

fn msg(id: u64, signal: u32, at: u64) -> BeaconMessage {
    BeaconMessage::new(AgentId(id), signal, at)
}

#[test]
fn a_strong_signal_is_detected() {
    let mut scanner = BeaconScanner::new(AgentId(0), 50);
    assert_eq!(scanner.scan(&[msg(1, 90, 0)]).len(), 1);
}

#[test]
fn no_signal_is_not_a_detection() {
    let mut scanner = BeaconScanner::new(AgentId(0), 100);
    assert_eq!(scanner.scan(&[msg(1, 0, 0)]).len(), 0);
    assert_eq!(SignalStrength::from_raw(0), SignalStrength::None);
    assert_eq!(SignalStrength::from_raw(500), SignalStrength::Excellent);
}

#[test]
fn a_different_metadata_value_is_excluded() {
    let mut filter = BeaconFilter::new();
    filter.add_criterion(FilterCriterion::HasMetadata("role".into(), "admin".into()));
    let guest = [msg(1, 50, 0).with_metadata("role", "guest")];
    assert!(filter.filter(&guest).is_empty());
}

#[test]
fn a_late_old_message_does_not_turn_the_clock_back() {
    let mut registry = BeaconRegistry::new(10);
    registry.register(&msg(1, 80, 100));
    registry.register(&msg(1, 10, 50));
    let entry = registry.get(AgentId(1)).unwrap();
    assert_eq!((entry.last_seen, entry.signal_strength), (100, 80));
}
