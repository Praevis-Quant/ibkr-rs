# ibkr-rs architecture

`ibkr-rs` is a Rust library for the TCP protocol spoken by IB Gateway and TWS, with a separate Flex reporting adapter. The caller supplies the endpoint, client ID and policy. Gateway or TWS owns the login, IB connectivity and reauthentication. The platform's [IBKR proposal and diagram][platform] describe a possible service that would own the session. Service ownership, deployment and dataset publishing are Joey's decisions.

## Crates

| Crate | Status | Responsibility |
| --- | --- | --- |
| `ibkr-wire` | Merged in PR #2 | Sans-IO handshake, length-prefixed frames, legacy field encoding and decoding, and message envelopes. |
| `ibkr-cli` | Merged in PR #2 | Operator handshake probe using `ibkr-wire`. Its current live-port and dump behavior is described in [ADR 0003](../adr/0003-paper-first.md). |
| `ibkr-proto` | Planned | Generated Rust protobuf types from approved, independently authored protocol descriptions. No networking or session policy. |
| `ibkr-client` | Planned | Typed requests, event routing, subscription handles, session recovery and pacing. The socket adapter drives the session using bytes, a monotonic clock and explicit connection events. It composes `ibkr-wire` and `ibkr-proto`. |
| `ibkr-flex` | Planned | Separate HTTPS adapter for generating and retrieving Flex reports, with a parser usable offline. Receives credentials explicitly from the caller. |
| Python bindings | Later | Thin PyO3 wrapper over the Rust APIs and Arrow-compatible batches. Rust owns decoding, session semantics and validation. |

The wire layer consumes byte buffers and negotiated version information. It returns frames, decoded fields and protocol errors. It has no sockets, timers or runtime. The session state machine consumes decoded events, caller commands and elapsed-time input, and emits state changes and outbound actions. The transport owns reads, partial writes, timeouts and socket lifecycle. Keep Arrow and Python out of the wire and protobuf crates. Preserve currency, units, quantity and price precision, timestamps and missing values in typed results so callers can build versioned Arrow datasets without guessing semantics.

## Session and request lifecycle

- Start from an explicitly configured paper endpoint. Connect, negotiate a server version, send START_API and wait for the startup readiness response (typically `nextValidId`). Validate the expected account before typed requests are admitted. Each socket gets a new connection generation and negotiates capabilities again. Keep the configured client ID stable and surface conflicts to the caller. [IB connection verification][verify]
- Allocate request IDs monotonically within each socket generation with checked exhaustion and no reuse in that generation. Route by generation, message family and wire ID. Broker order IDs, execution IDs and client IDs have separate meanings. Use endpoint-specific routing for callbacks without request IDs and serialize ambiguous outstanding requests. Complete finite responses at their documented end marker. Cancellation retires the route and discards late callbacks.
- Give subscriptions stable caller-facing handles. Keep bounded queues and explicit readiness, gap, stale, overflow and terminal events. Release admission and routing state on cancellation or failure. Execution/fee correlation uses the broker execution ID even when callbacks arrive separately. Preserve correction evidence and missing commission values.
- Pace outbound work per connection, with additional endpoint windows, active market-data line caps and bounded queues. Cancellations and recovery traffic must fit the applicable budgets. Handle local deadlines and broker pace/entitlement errors explicitly. Streaming updates are inbound traffic, distinct from the rate of requests that initiate them. [IB pacing][pacing]

## Reconnect and recovery

Distinguish a broken API socket from an intact socket whose gateway lost IB connectivity. On socket failure, mark streams stale and finish outstanding one-shots with a disconnect error and explicit partial-result status. On caller-enabled recovery, retry the same validated endpoint with bounded exponential backoff and jitter, stopping on cancellation or exhausted budget. After readiness, revalidate server capabilities and account scope, then restore eligible active read-only subscriptions under pacing with fresh wire IDs. Discard old-generation events. A fresh snapshot or explicit gap marker tells consumers what they can trust. Operator reauthentication stays with Gateway/TWS.

On an intact socket, code `1100` marks the IB link degraded. On `1101`, restore market-data subscriptions IB says were lost. On `1102`, keep the subscriptions IB says were maintained. For other stream types, decide whether to refresh based on documented behavior and evidence for that family. A `1300` port-change notification ends the socket. Require explicit endpoint configuration before using the reported port. Coalesce recovery notifications and let cancellation supersede queued restores. [IB system message codes][errors]

The [plan](../plan.md) defines the first read-only slice and evidence gates. See [L2](../requirements/L2.md) and [L3](../requirements/L3.md) for acceptance criteria.

[platform]: https://github.com/Praevis-Quant/praevis/blob/2b4f3ec0a772a44cd4c8a6b421645eb0992ba513/docs/architecture/ibkr-proposal.md
[verify]: https://www.interactivebrokers.com/docs/tws-api/doc/connectivity/verify-api-connection
[pacing]: https://www.interactivebrokers.com/docs/tws-api/doc/pacing-limitations
[errors]: https://www.interactivebrokers.com/docs/tws-api/doc/error/codes
