#!/bin/sh
# Builds samples/<name> (all of them without a name) and puts plugin.wasm beside its manifest.
set -eu
cd "$(dirname "$0")/.."
for name in ${1:-$(ls samples)}; do
  crate=$(sed -n 's/^name = "\(.*\)"/\1/p' "samples/$name/Cargo.toml" | head -1)
  cargo build --release --target wasm32-unknown-unknown -p "$crate"
  file=$(printf %s "$crate" | tr - _)
  cp "target/wasm32-unknown-unknown/release/$file.wasm" "samples/$name/plugin.wasm"
  echo "samples/$name/plugin.wasm"
done
