#!/bin/sh
# Rebuilds bold-web/bld.wasm, the compiler the Playground runs in the browser.
# Needs Rust with the WebAssembly target: rustup target add wasm32-unknown-unknown
set -e
cd "$(dirname "$0")/../bld"
CARGO_PROFILE_RELEASE_OPT_LEVEL=s CARGO_PROFILE_RELEASE_PANIC=abort \
  cargo build --release --lib --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/bld.wasm ../bold-web/bld.wasm
ls -l ../bold-web/bld.wasm
