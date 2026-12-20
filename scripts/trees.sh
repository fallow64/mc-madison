#!/bin/bash
set -euo pipefail
source "$(dirname "$0")/pages.sh"
build_pages tree "$base/OPEN_DATA/MapServer/0/query?$query&outFields=SPP_COM,DIAMETER,STATUS" trees.jsonl '
    .features[] | [.geometry.x-305148.088,4771671.624-.geometry.y,
        .attributes.SPP_COM,.attributes.DIAMETER,.attributes.STATUS]'
