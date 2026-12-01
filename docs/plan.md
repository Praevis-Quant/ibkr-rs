# ibkr-rs implementation plan

The first PR after the wire codec and handshake probe establishes documentation. The [architecture](architecture/overview.md) and [requirements](requirements/L1.md) describe intended acceptance for later PRs.

## Phases

| Phase | Deliverable | Exit evidence |
| --- | --- | --- |
| 1. Proto | Adopt a provenance-reviewed scope of messages for the first read-only slice. Create original wire-format descriptions and a repeatable generator for `ibkr-proto`. Document direction-specific version gates and legacy layouts. | Joey approves any exact-pinned generator/runtime dependencies. Offline generation and fixture round trips pass, including mixed encoding and gate boundaries. |
| 2. Read-only client | Establish paper handshake and readiness, then typed account summary, positions, contract details and option-chain parameters. Add recent execution and commission correlation. Add bounded subscriptions, pacing and reconnect as each relevant family lands. Market data validation and WSH are optional follow-ups after entitlement review. | Synthetic scenarios cover normal, cancelled and interrupted flows and gateway restart. Any approved PC evidence names the tested build and request families. What-if and order operations remain gated by [ADR 0003](adr/0003-paper-first.md). |
| 3. Flex | Support a bounded Flex request/retrieval cycle plus offline parsing of a selected Activity XML template. Add Trade Confirmation when the field contract is reviewed. Preserve statement provenance, precision and missing values. | Synthetic HTTP and parser scenarios cover report ready, pending, timeout, invalid token, pacing and malformed input. A real report check requires separate approval. |
| 4. Python | Add thin PyO3 bindings over the Rust client and parser, exposing versioned Arrow-compatible batches and matching lifecycle and error semantics. | Emulator-driven Rust/Python parity for outputs and cancellation. Build and smoke-test local wheels after approval of tooling dependencies. |

## Emulator and fixtures

Use byte-level frame replay for codec tests and a dev-only loopback emulator for end-to-end scenarios. Keep it out of the publishable dependency graph. Use deterministic synthetic inputs for version negotiation, mixed encodings, fragmented frames, end markers, account mismatch, permissions, timeout, pacing, abrupt socket close and restart. Use a controllable clock for retry and pacing assertions. Reuse scenarios against the emulator and the approved paper runner where they make sense. Fault injection stays local. Run offline coverage on Linux and Windows as the harness lands. [ThetaData emulator ADR][theta-emulator]

1. Joey approves a specific paper run. The Coordinator runs it on Joey's PC against the local paper Gateway with read-only API mode, using a reviewed source record and a pinned plan. Record the exact Git revision, Gateway build, negotiated version, endpoint environment, intended request sequence, request budget, stop and retry rules, and private storage location.
2. Keep the captured inbound and outbound frames and their checksums in an ignored private directory on the PC. Review them there. Record safe evidence such as message IDs, direction, codes, counts, size ranges, negotiated version and hashes. The Coordinator shares that evidence through the project workflow. Keep real account values, data and raw payloads off Git and out of cloud threads.
3. Reconstruct public fixtures with invented values from the protocol observations. Use `DU1234567` for the synthetic account. Regenerate frame lengths and encoded fields, including protobuf lengths, from the synthetic inputs. Label the fixtures synthetic and cite their scenario and source version. Run a field-level and byte-level review before committing.
4. Compare the PC receipt with the emulator's assertions and file differences for review. Review drift and fixture updates in PRs. Record offline success and observed paper behavior with the tested version and scope.

## Release preparation

The Coordinator merges PRs after checks pass on the proposed head. A future release-preparation PR can follow ThetaData's version and lockfile updates, dated changelog entry, versioned release notes and per-capability evidence record. Joey owns any release approval, tags and publishing. Follow the [organization's trusted publishing standard][publishing] when release setup is separately authorized. [ThetaData release procedure][theta-release]

## Decisions for Joey

| Decision | Options | Recommendation |
| --- | --- | --- |
| SDK and protobuf sources | Original descriptions from documented and observed wire facts, or review the applicable GPL or earlier SDK terms and seek approval for any vendor artifact reuse. | Keep the public crate independent. Review the selected SDK terms before any reuse proposal. |
| Supported versions and dependencies | Target one paper Gateway build first, or scope several Gateway/TWS builds early. Decide generator, protobuf runtime and exact versions before adding them. | Start with one available build, synthetic cases around each evidenced gate, and a dependency approval PR with exact pins. |
| Paper access and what-if | Defer all PC probes, or approve one bounded read-only paper capture when ready. Decide preview-only what-if separately. | Keep the current deferral. When ready, approve handshake and first read-only slice together. Keep what-if out of that capture. |
| Flex, market data and WSH | Start with existing access, approve a scoped Flex report check later, or approve new subscriptions after confirming costs and usage rights. | Start with existing paper entitlements. Review Flex costs and scope after the typed client. Defer paid quote and WSH packages. |
| Production session owner | Keep a caller-owned library session, or later choose a service such as `praevis-broker`. | Defer the service decision until the read-only library proves session recovery and its output contracts. |

[theta-emulator]: https://github.com/Praevis-Quant/praevis-thetadata/blob/main/docs/adr/0022-emulator-and-dual-target-scenarios.md
[theta-release]: https://github.com/Praevis-Quant/praevis-thetadata/blob/main/docs/releasing.md
[publishing]: https://github.com/Praevis-Quant/.github/blob/main/docs/TRUSTED-PUBLISHING.md
