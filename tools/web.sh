#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo build --locked --target-dir target/web --target wasm32-unknown-unknown
mkdir -p target/site
wasm-bindgen --remove-name-section --target web --out-dir target/site target/web/wasm32-unknown-unknown/debug/halidom.wasm
cp index.html target/site/
cp -R assets target/site/
