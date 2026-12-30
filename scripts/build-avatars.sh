#!/bin/sh
# Builds the avatar maker into dist/avatars: the page, its script, and the
# WebAssembly module embedded as base64, so index.html also works opened
# straight from disk (browsers won't fetch a .wasm file over file://).
set -e
cd "$(dirname "$0")/../avatars"
cargo build --release --locked --target wasm32-unknown-unknown
out=../dist/avatars
rm -rf "$out"
mkdir -p "$out"
cp web/index.html web/style.css web/app.js web/og.png "$out/"
cp ../web/icons/favicon-32.png ../web/icons/icon-180.png "$out/"
{
  printf 'const AVATARS_WASM = "'
  base64 -w0 target/wasm32-unknown-unknown/release/xlinus_avatars.wasm
  printf '";\n'
} > "$out/avatars-wasm.js"
echo "Built dist/avatars. Open dist/avatars/index.html, or: python3 -m http.server -d dist/avatars 8767"
