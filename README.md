# Ternary Beacon

**Ternary Beacon** is the in-memory part of a discovery and presence protocol for fleet agents — providing beacon broadcasting, scanning, registry management, ternary filtering of discovery signals, and signal strength estimation.

## Why It Matters

Distributed systems need service discovery: new agents must find existing ones, and the fleet must detect when agents join or leave. Ternary Beacon provides this with ternary filtering — agents can positively include (+1), neutrally observe (0), or negatively exclude (-1) discovered peers based on capabilities, signal strength, or custom metadata. This is mDNS/service discovery enhanced with the ternary decision framework.

## How It Works

### Beacon Broadcasting

Each agent builds a `BeaconMessage`. The crate does not send it anywhere; your transport does.

```text
BeaconMessage {
    source: AgentId(u64),
    signal_strength: u32,        // 0-100
    capabilities: Vec<String>,   // ["gpio", "spi", "i2c"]
    metadata: HashMap<String, String>,
    timestamp: u64,
}
```

### Signal Strength Classification

```text
None:      0
Weak:      1-25
Medium:    26-50
Strong:    51-75
Excellent: 76 and above
```

`BeaconScanner` estimates distance as `100 / signal_strength` and keeps messages whose distance is within its scan range.

### Ternary Filtering

```text
+1 (Positive): at least one criterion matched and none failed
 0 (Neutral):  there are no criteria
-1 (Negative): a criterion failed
```

`filter` keeps everything that is not Negative.

### Registry Management

`BeaconRegistry` keeps each agent's newest time and signal, and every capability it has announced. An entry older than the expiry time is inactive, and `prune` removes it.

## Quick Start

```rust
use ternary_beacon::{AgentId, BeaconFilter, BeaconMessage, BeaconRegistry, FilterCriterion};

let beacon = BeaconMessage::new(AgentId(1), 85, 1000)
    .with_capability("gpio")
    .with_capability("i2c")
    .with_metadata("location", "engine_room");

let mut registry = BeaconRegistry::new(60);
registry.register(&beacon);

let mut filter = BeaconFilter::new();
filter.add_criterion(FilterCriterion::HasCapability("gpio".into()));
let found = filter.filter(std::slice::from_ref(&beacon));
println!("GPIO-capable agents: {}", found.len());
assert!(registry.is_active(AgentId(1), 1030));
```

## API

| Type | Description |
|------|-------------|
| `Beacon` | An agent's own presence: range, capabilities, metadata |
| `BeaconMessage` | Discovery broadcast with source, signal, capabilities, metadata |
| `AgentId(u64)` | Unique agent identifier |
| `SignalStrength` | None/Weak/Medium/Strong/Excellent (0-4) |
| `BeaconScanner` | Picks the messages within range |
| `BeaconFilter` / `FilterCriterion` / `Ternary` | Include or exclude by capability, metadata or signal |
| `BeaconRegistry` | Known agents: `register`, `is_active`, `active_entries`, `prune` |
| `ProtocolMessage` / `BeaconOp` | Announce, depart, query and response envelopes |

## Architecture Notes

Ternary Beacon provides the discovery layer for fleet formation in SuperInstance. In γ + η = C, Positive (+1) filtering enables γ (growth — incorporating compatible agents) while Negative (-1) filtering implements η (avoidance — excluding incompatible or hostile agents). The Neutral (0) state allows passive observation before commitment. It can sit beside `ternary-anchor` for agent positioning and `node-agent` for heartbeats; this crate has no code for either.

See [ARCHITECTURE.md](https://github.com/SuperInstance/SuperInstance/blob/main/ARCHITECTURE.md) for fleet discovery architecture.

## References

1. Cheshire, S. & Krochmal, M. (2013). RFC 6762 — "Multicast DNS." IETF.
2. Cheshire, S. & Krochmal, M. (2013). RFC 6763 — "DNS-Based Service Discovery." IETF.
3. Deering, S. (1989). RFC 1112 — "Host Extensions for IP Multicasting." IETF.

## License

MIT
