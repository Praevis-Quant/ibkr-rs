# ibkr-rs

A high-performance, protobuf-first Rust implementation of the Interactive Brokers **TWS API** wire protocol — the framed binary socket protocol spoken by TWS and IB Gateway.

> **Status: early development.** Handshake and frame/field codecs work against a live gateway; protobuf codec and the client layer are in progress. Do not point this at a live-trading port (the CLI refuses to unless you insist).

## Architecture

```mermaid
flowchart LR
    subgraph app["Your application"]
        STRAT["Trading system / scripts"]
    end

    subgraph ws["ibkr-rs workspace"]
        CLI["ibkr-cli\nprobe harness & ops tool"]
        CLIENT["ibkr-client (planned)\nergonomic API, session recovery"]
        PROTO["ibkr-proto (planned)\ngenerated protobuf types"]
        WIRE["ibkr-wire\nsans-IO codec: framing, fields,\nhandshake, envelopes"]
    end

    subgraph local["Same machine / LAN"]
        GW["IB Gateway  (4001 live / 4002 paper)\nor TWS  (7496 live / 7497 paper)"]
    end

    IB[("Interactive Brokers\nservers")]

    STRAT --> CLIENT
    CLI --> WIRE
    CLIENT --> WIRE
    CLIENT --> PROTO
    PROTO --> WIRE
    WIRE -- "TCP, length-prefixed frames\nlegacy fields + protobuf" --> GW
    GW -- "TLS (IB proprietary)" --> IB
```

```text
                        ┌─────────────────────────────────────────┐
  your code             │              ibkr-rs                    │        Java, from IB          IB datacenters
┌───────────────┐       │  ┌───────────┐      ┌───────────────┐  │       ┌──────────────┐       ┌─────────────┐
│ trading system│──────▶│  │ibkr-client│─────▶│   ibkr-wire   │  │  TCP  │  IB Gateway  │  TLS  │ IB servers  │
└───────────────┘       │  │ (planned) │      │ sans-IO codec │──┼──────▶│   or TWS     │──────▶│ (exchange   │
                        │  └───────────┘      └───────────────┘  │ :4002 │              │       │  routing)   │
                        │  ┌───────────┐             ▲           │ :7497 └──────────────┘       └─────────────┘
                        │  │ ibkr-cli  │─────────────┘           │  paper ports shown; live = 4001/7496
                        │  └───────────┘                         │
                        └─────────────────────────────────────────┘
```

Key point: this client never talks to IB's servers directly. It speaks the TWS API protocol over TCP to a **locally running gateway process** (IB Gateway headless, or the TWS desktop app), which owns authentication and the TLS link to IB. TWS and IB Gateway speak an identical protocol — supporting one is supporting both; only ports and operational behavior differ.

## Crates

| Crate | Role |
|---|---|
| `ibkr-wire` | Sans-IO protocol core: `API\0` handshake, length-prefixed framing, NUL-delimited legacy field codec, msg-id envelopes with protobuf detection, server-version gates. No sockets, no async runtime — pure functions over buffers, testable against captured fixtures. |
| `ibkr-cli` | Probe harness and ops tool. First consumer of `ibkr-wire`. `handshake` connects, negotiates, sends START_API, and reports `nextValidId` / managed accounts / info bulletins, with `--dump-frames` hex dumps. Refuses live ports without `--allow-live`. |
| `ibkr-proto` (planned) | Quarantine crate for generated protobuf message types (prost). |
| `ibkr-client` (planned) | Ergonomic layer: typed requests, subscriptions, and the hard part — session recovery through gateway restarts. |

## Wire protocol in one paragraph

After TCP connect the client sends `API\0` plus a frame containing its supported version range (`v100..226`); the server replies with its version and connection time. Every frame is `[u32 BE length][payload]`. For servers ≥ v201, every subsequent frame in both directions is prefixed with a 4-byte big-endian message id — ids above 200 carry protobuf payloads (id − 200 = legacy id), ids at/below 200 carry legacy NUL-delimited ASCII fields. Which messages use protobuf is gated per message by server-version milestones, so a correct client speaks **both codecs simultaneously** and will for years.

## Quick start (paper trading)

1. Install IB Gateway, log into your **paper** account, enable API connections (Configure → API → Settings), trust `127.0.0.1`, note port `4002`.
2. ```bash
   cargo run -p ibkr-cli -- handshake --dump-frames
   ```
   Expected output: server version, connection time, codec mode, your paper account id, and the next valid order id.

## Upstream tracking

IB distributes the official SDK as versioned archives. The SDK terms vary by release. This repository implements the protocol independently and keeps IB source and schemas out of public artifacts under the [clean-room ADR](docs/adr/0001-clean-room.md). Upstream releases are mirrored in a private repo (one tagged commit per release); diffs between tags drive parity work here. Protocol constants in `ibkr-wire/src/consts.rs` carry provenance comments naming the upstream version they were verified against (currently **API 10.50.01**).

## License

MIT OR Apache-2.0.

This is an independent implementation of a publicly observable network protocol. It contains no Interactive Brokers source code. This project is **not affiliated with Interactive Brokers Group, Inc.**; "Interactive Brokers", "IBKR", "TWS" and related marks belong to their owners and are used descriptively. Use of the TWS API and IB data is governed by the applicable agreements and entitlements. See the [clean-room ADR](docs/adr/0001-clean-room.md) for SDK licensing by release.
