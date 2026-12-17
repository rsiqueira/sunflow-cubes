#!/bin/sh
set -eu
rustc --edition 2021 --target wasm32-unknown-unknown --crate-type cdylib \
  -C opt-level=3 -C lto=fat -C panic=abort -C strip=symbols -C link-arg=--max-memory=134217728 \
  src/lib.rs -o docs/3d/render.wasm
chmod 644 docs/3d/render.wasm
