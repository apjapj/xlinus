#!/bin/sh
# Build the browser version into dist/web. Serve that folder with any static web server.
set -e
cd "$(dirname "$0")/.."
cargo build --release --locked --target wasm32-unknown-unknown
mq=$(cargo metadata --format-version 1 | sed -n 's/.*"manifest_path":"\([^"]*macroquad-0\.4[^"]*\)\/Cargo.toml".*/\1/p' | head -1)
# Start empty, so nothing left over from an earlier build gets deployed.
rm -rf dist/web
mkdir -p dist/web
cp web/index.html web/style.css web/start.js web/xlinus-store.js web/xlinus-net.js web/xlinus-ui.js web/privacy.html web/privacy.css \
    web/manifest.webmanifest web/og.png THIRD-PARTY-LICENSES.txt dist/web/
cp -r web/icons dist/web/
# macroquad 0.4.16's bundle assigns quad_net's register_plugin without declaring
# it, which throws under its "use strict" on every page load. Declare it in our
# copy; if a later macroquad fixes this, the pattern is gone and nothing changes.
sed 's/function i(){}register_plugin=function/function i(){}var register_plugin;register_plugin=function/' \
    "$mq/js/mq_js_bundle.js" > dist/web/mq_js_bundle.js
cp target/wasm32-unknown-unknown/release/xlinus.wasm dist/web/
echo "Built dist/web. Try: python3 -m http.server -d dist/web 8000"
