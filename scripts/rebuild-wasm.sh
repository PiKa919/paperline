#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
export CARGO_BUILD_JOBS=2 BINARYEN_CORES=2
export RUSTFLAGS="-C target-feature=+simd128 --remap-path-prefix=$HOME=/build/root --remap-path-prefix=$PWD=/build/paperline"
wasm-pack build crates/ocr-wasm --profile wasm-release --target web --out-dir ../../target/rebuilt --no-opt
wasm-opt -Oz --enable-simd target/rebuilt/ocr_wasm_bg.wasm -o target/rebuilt/compact.wasm
mv target/rebuilt/compact.wasm target/rebuilt/ocr_wasm_bg.wasm
