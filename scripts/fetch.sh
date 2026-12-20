#!/bin/bash
# Skip completed datasets on repeat builds.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p data
if [[ ! -s data/ways.jsonl ]]; then
  if [[ ! -s data/wi.pbf ]]; then
    curl -fsSL --connect-timeout 15 --max-time 1800 --retry 2 --retry-max-time 3600 https://download.geofabrik.de/north-america/us/wisconsin-latest.osm.pbf -o data/wi.part
    head -c 64 data/wi.part | LC_ALL=C grep -aFq OSMHeader
    mv data/wi.part data/wi.pbf
  fi
  cargo run --locked --release --bin osm
fi
bash scripts/city.sh
bash scripts/trees.sh
bash scripts/aerial.sh
bash scripts/west.sh
bash scripts/ortho.sh
bash scripts/uw_paths.sh
source scripts/lidar.sh
if ((need_grid)); then cargo run --locked --release --bin lidar; fi
if ((need_surface)); then cargo run --locked --release --bin surfaces; fi
