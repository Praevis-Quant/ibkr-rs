# ADR 0002 — Protobuf-first with version-gated legacy fields

**Status** · Accepted direction. Per-message support and minimum supported versions require evidence.

## Decision

Use the negotiated server version to select the envelope. The merged wire crate uses legacy field envelopes below v201 and a binary message ID with a protobuf offset at and above v201. The v201 boundary enables the envelope. Establish separate version gates for each direction and message family, including its legacy field layout, protobuf threshold, and end/cancel messages. [Wire constants](../../crates/ibkr-wire/src/consts.rs)

For a supported operation, prefer protobuf when its outbound gate is met and its encoder is implemented. Use an evidenced legacy layout when the version requires it, or for a documented legacy path still supported by the server. Decode mixed sessions by envelope and message family. Return a specific unsupported error for a missing capability and a decode error for malformed known messages. An error after sending a request never triggers a retry in the other encoding.

Maintain a compatibility table keyed by message, direction and negotiated version, with provenance, fixture coverage and gaps. Verify below, at and above each implemented gate, including distinct request and response gates and the same session carrying both encodings. IB's [protobuf reference][proto] provides message descriptions. Wire thresholds and interoperability require independent evidence under [ADR 0001](0001-clean-room.md).

**Trace** · [L2](../requirements/L2.md) IBKR-L2-001 · [L3](../requirements/L3.md) IBKR-L3-001.

[proto]: https://www.interactivebrokers.com/docs/tws-api/protobuf/introduction
