#!/bin/bash
# Run after fetch.sh. Only publish artifacts from the same verified build.
set -euo pipefail
cd "$(dirname "$0")/.."
out="$PWD/dist/release"
mkdir -p "$out"
tmp=$(mktemp -d "$out/.build.XXXXXXXX")
trap 'rm -rf "$tmp"' EXIT
world="Minecraft Madison"

cargo test --release --locked -- --include-ignored --test-threads=1
cargo run --release --locked -- "$tmp/$world"
(
  cd "$tmp"
  zip -Xqr Minecraft-Madison.zip "$world" -x '*/.DS_Store'
  unzip -q Minecraft-Madison.zip -d check
  diff -qr "$world" "check/$world"
)
cargo run --release --locked --bin audit -- "$tmp/check/$world" 30 --walks
(
  cd plugin
  MADISON_ATLAS="$tmp/check/$world/madison" ./gradlew --rerun-tasks build
  cp build/libs/Madison.jar "$tmp/"
)
mv "$tmp/Minecraft-Madison.zip" "$tmp/Madison.jar" "$out/"
echo "Verified world and Paper plugin in $out"
