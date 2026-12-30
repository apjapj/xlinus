#!/bin/sh
# Builds the world top ten server (server/) as one static Linux binary in
# dist/server/, for the container image (see server/README.md).
#
# The starter word list is kept out of the repository. Give its path in
# XS_SEED to copy it in as dist/server/blocklist-seed.txt; the server
# copies it to its data volume on first start.
#
# Needs: rustup target add x86_64-unknown-linux-musl
set -eu
cd "$(dirname "$0")/.."

unset RUSTFLAGS
cargo build --manifest-path server/Cargo.toml --release --locked --target x86_64-unknown-linux-musl

rm -rf dist/server
mkdir -p dist/server
cp server/target/x86_64-unknown-linux-musl/release/xlinus-scores dist/server/
if [ -n "${XS_SEED:-}" ]; then
    cp "$XS_SEED" dist/server/blocklist-seed.txt
    echo "Starter word list: $(grep -cv '^\s*\(#\|$\)' dist/server/blocklist-seed.txt) words"
else
    echo "No XS_SEED given: the server starts with an empty word list (edit it on the admin page)."
fi
echo "Built dist/server/xlinus-scores"
