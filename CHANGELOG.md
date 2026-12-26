# Changelog

## 0.2.0

- `BeaconScanner::scan` no longer discards strong signals. `scan_range` now bounds the estimated distance.
- A signal of 0 is `SignalStrength::None`; values above 100 are `Excellent`.
- `HasMetadata` excludes a message whose value differs.
- An older message arriving late no longer moves an agent's last-seen time or signal back.
- README examples use the real type and method names.
