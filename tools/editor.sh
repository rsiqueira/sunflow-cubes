#!/bin/sh
set -eu
rustc --edition 2021 --target wasm32-unknown-unknown --crate-type cdylib \
  -C opt-level=s -C panic=abort -C strip=symbols -C link-arg=--max-memory=134217728 \
  src/editor.rs -o docs/3d/editor.wasm
chmod 644 docs/3d/editor.wasm
cp exemplos/novos/intervalo-sem-piso.es docs/3d/data/intervalo-sem-piso.es
