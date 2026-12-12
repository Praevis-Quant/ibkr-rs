# Read-only protobuf schemas

The [schema](../../crates/ibkr-proto/schema/read_only.proto) defines project-owned message types for the [read-only catalogue](messages.md) plus session startup. Public IB documentation establishes field meanings. Tags, scalar types, presence and collection encoding were cross-checked as wire facts against the TWS API 10.50.01 SDK metadata at the mirror revision recorded in the catalogue. Names, grouping, descriptions and generation inputs are authored here. Gateway interoperability remains **check**. [IB protobuf reference][ib]

Contract and bond detail responses share the same protobuf body type. Fund and event-contract detail fields remain outside the first contract slice. Prost skips unknown fields; decoding and re-encoding a response is therefore unsuitable for preserving an original broker payload. Optional scalars retain presence, including explicit zero or empty text. Decimal quantities carried as strings stay strings.

## Regenerate

Install Rust 1.85.1 and download the host's `protoc` 34.1 archive. Verify its SHA-256 using the [dependency proposal](proto-dependency-proposal.md#proposed-exact-versions), then run these commands from the workspace. On Windows use Git Bash and set `PROTOC` to an absolute path to `protoc.exe`.

```bash
export PROTOC=/absolute/path/to/protoc
bash tools/proto-gen/regenerate.sh
bash tools/proto-gen/regenerate.sh --check
```

The generator has its own locked dependency graph and runs only on demand. The check regenerates into a temporary directory and compares bytes. GitHub Actions verifies the checked-in output on Linux and Windows. Ordinary workspace builds compile the generated Rust using Prost and have no generator build script or compiler step.

[ib]: https://www.interactivebrokers.com/docs/tws-api/protobuf/introduction
