#!/usr/bin/env sh
# Rebuild display_case.wasm from the Rust sources in src/.
# Needs Rust with the wasm32-unknown-unknown target:
#   rustup target add wasm32-unknown-unknown
set -e
cd "$(dirname "$0")"
cargo test --release --quiet
cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/display_case.wasm display_case.wasm
ls -l display_case.wasm
