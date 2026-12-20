#!/bin/bash
set -euo pipefail
source "$(dirname "$0")/pages.sh"
query+='&maxAllowableOffset=0.25'
load_page lakes lakes "$base/OPEN_DATA/MapServer/8/query?$query"
build_pages city "$base/OPEN_DATA_ENGR/MapServer/7/query?$query&outFields=source_area_desc" roofs.jsonl '
    .features[] | select(.attributes.source_area_desc|endswith("Roof")) |
    .geometry.rings | map(map([.[0]-305148.088,4771671.624-.[1]])) |
    {points:.[0],holes:.[1:],tags:{building:"yes"}}'
