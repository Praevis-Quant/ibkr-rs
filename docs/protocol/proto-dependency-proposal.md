# ibkr-proto dependency proposal

**Decision pending Joey's approval.** Recommend Prost with an explicitly invoked maintainer generator. Check generated Rust from independently authored schemas into `ibkr-proto`. Normal builds would compile that Rust with the Prost runtime and derives. Maintainers would install the pinned compiler only to regenerate or verify the output.

## Proposed exact versions

| Component | Pin | License | Build impact |
| --- | --- | --- | --- |
| `prost` | `=0.13.5` | Apache-2.0 | Runtime only in `ibkr-proto`. Enable `std` and `derive`. The latter brings in the `prost-derive` procedural macro; the runtime brings in `bytes`. [Prost manifest][prost] |
| `prost-build` | `=0.13.5` | Apache-2.0 | Host-only tooling in a separate regeneration package. It invokes `protoc` and pulls in descriptor handling, parsing and graph utilities. No `build.rs` in the library. [Prost build manifest][build] · [Prost build docs][build-docs] |
| `protoc` | Protobuf release `v34.1` | BSD-3-Clause | Host executable used only to regenerate from our schemas. Pin the platform archive by SHA-256 and supply its binary with `PROTOC`. [Release assets][protoc] · [License][protoc-license] |

Prost 0.13.5 declares Rust 1.71.1. The workspace declares Rust 1.75. Prost 0.14.6 declares Rust 1.85, so adopting it would require an explicit compatibility decision. The 0.13.5 dependency graph with this workspace's lockfile and the compiler/generator pairing remain **check**. [0.13.5 workspace manifest][msrv-old] · [0.14.6 workspace manifest][msrv-new]

Candidate compiler archives for the two initial verification hosts, from the official release asset metadata:

| Host | Archive | SHA-256 |
| --- | --- | --- |
| Linux x86-64 | `protoc-34.1-linux-x86_64.zip` | `af27ea66cd26938fe48587804ca7d4817457a08350021a1c6e23a27ccc8c6904` |
| Windows x86-64 | `protoc-34.1-win64.zip` | `6d7ebdc75e9c1f0026d4fb28f17ef1d0aae77d36744d83a9e052d79ba493724f` |

## Implementation after approval

1. Author the smallest schema set that can be justified by documented wire facts. Record message IDs, field tags, wire types, presence semantics and evidence by direction. Keep vendor code, schemas, descriptors and generated vendor artifacts outside the implementation. [Clean-room ADR](../adr/0001-clean-room.md)
2. Resolve and review both dependency graphs. Record exact approved lockfile entries, including the resolved versions of `prost-derive`, `prost-types` and `bytes`, and review their licences, advisories and Rust 1.75 compatibility. Add the repeatable generation command with a no-diff check. Keep compilation and regeneration separate so a normal Linux or Windows build only needs the Rust toolchain.
3. After the implementation exists, compare offline cold builds and dependency graphs with and without the proto crate. Verify deterministic generation on Linux and Windows and exact bytes from independently authored fixtures. Keep protobuf transport claims tied to the per-message evidence and the existing frame-size bound. [Version-gated codec ADR](../adr/0002-versioned-codecs.md)

## Alternatives

| Option | Build and maintenance trade-off |
| --- | --- |
| Run pinned `prost-build` and `protoc` from `build.rs` | Generated files stay out of Git. Every normal source build runs the host tooling and requires the compiler, including cross-compilation and offline builds. |
| Use a checked-in, project-authored emitter with `prost = "=0.13.5"` | No `prost-build` or `protoc`. A small audited emitter could handle a deliberately narrow manifest. We would own schema validation and code emission, so each new feature would need separate verification. |
| Hand-write a std-only codec for a fixed subset | No external dependencies. We would own varints, wire types, skipping unknown fields, bounds and presence handling. Suitable for limited fixture experiments. |
| Defer protobuf | No build change. Legacy coverage ends where the SDK switches encoders until Gateway evidence establishes whether it will accept legacy frames. |

Approval would cover the three proposed version pins and generation approach. The resolved graph and verification belong in the implementation PR. This proposal changes documentation only.

[prost]: https://github.com/tokio-rs/prost/blob/v0.13.5/prost/Cargo.toml
[build]: https://github.com/tokio-rs/prost/blob/v0.13.5/prost-build/Cargo.toml
[build-docs]: https://docs.rs/prost-build/0.13.5
[msrv-old]: https://github.com/tokio-rs/prost/blob/v0.13.5/Cargo.toml
[msrv-new]: https://github.com/tokio-rs/prost/blob/v0.14.6/Cargo.toml
[protoc]: https://github.com/protocolbuffers/protobuf/releases/tag/v34.1
[protoc-license]: https://github.com/protocolbuffers/protobuf/blob/v34.1/LICENSE
