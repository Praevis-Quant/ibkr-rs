# ADR 0003 — Paper-first connections and order safety

**Status** · Accepted project boundary. Client safeguards are planned.

## Decision

Default to a loopback paper endpoint. Conventional paper ports are Gateway `4002` and TWS `7497`. Refuse conventional live ports `4001` and `7496` before connecting unless the caller explicitly unlocks live access for that invocation. Custom ports require an explicit environment declaration. Port numbers are configurable, so the operator must confirm paper login and enable read-only API mode before any paper probe. When a typed session exposes managed accounts, confirm the expected account before sending data requests. [IB API configuration][settings]

PR #2's CLI implements the conventional live-port guard with `--allow-live`. The client policy also applies on reconnect. Live unlock controls endpoint access only. Order placement, modification, cancellation and exercise require Joey's separate approval and a safety ADR before implementation. TWS what-if uses the order submission path and stays out of the read-only slice pending a separate approval for preview-only behavior. [IB what-if documentation][whatif]

Every connection to IB Gateway, TWS, Web API or Flex requires Joey's go-ahead and runs on his PC through the Coordinator. CI and cloud development use offline fixtures and local synthetic emulators. PR #2's `--dump-frames` output can expose account and payload data. Keep any approved capture private on the PC, keep secrets out of diagnostics, and use `DU1234567` as the account placeholder in public fixtures.

**Trace** · [L1](../requirements/L1.md) IBKR-L1-003 · [L2](../requirements/L2.md) IBKR-L2-005 and IBKR-L2-007.

[settings]: https://www.interactivebrokers.com/docs/tws-api/doc/api-settings
[whatif]: https://www.interactivebrokers.com/docs/tws-api/doc/orders/whatif
