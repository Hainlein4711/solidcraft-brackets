#!/usr/bin/env bash
# Builds the component, checks and tests the package and packs brackets.zip (without tests).
set -euo pipefail
cd "$(dirname "$0")"
CLI="${SOLIDCRAFT_CLI:-solidcraft-cli}"
(cd crate && cargo test --quiet && cargo build --release --target wasm32-unknown-unknown)
wasm-tools component new crate/target/wasm32-unknown-unknown/release/brackets.wasm -o brackets/brackets.wasm
"$CLI" plugin check brackets
"$CLI" plugin test brackets --require-cases
SOLIDCRAFT_CLI="$CLI" node scripts/check-reuse.mjs brackets
rm -f brackets.zip
(cd brackets && zip -rq ../brackets.zip plugin.json brackets.wasm icons choices)
echo "done: brackets.zip"
