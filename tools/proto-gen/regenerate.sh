#!/usr/bin/env bash
set -euo pipefail

case "${1-}" in
  ""|--check) ;;
  *) printf 'Usage: %s [--check]\n' "$0" >&2; exit 2 ;;
esac
if (( $# > 1 )); then
  printf 'Usage: %s [--check]\n' "$0" >&2
  exit 2
fi

root=$(cd -- "$(dirname -- "$0")/../.." && pwd)
: "${PROTOC:?Set PROTOC to the verified protoc 34.1 executable}"
if [[ $("$PROTOC" --version) != "libprotoc 34.1" ]]; then
  printf 'Expected libprotoc 34.1\n' >&2
  exit 1
fi

output=$(mktemp -d)
trap 'rm -rf -- "$output"' EXIT
cargo +1.85.1 run --quiet --locked --manifest-path "$root/tools/proto-gen/Cargo.toml" -- "$output"

generated="$output/ibkr.readonly.v1.rs"
checked_in="$root/crates/ibkr-proto/src/read_only.rs"
if [[ ${1-} == --check ]]; then
  diff -u "$checked_in" "$generated"
else
  cp -- "$generated" "$checked_in"
fi
