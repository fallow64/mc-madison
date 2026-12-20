#!/bin/bash
set -euo pipefail

valid_jpeg() {
  # ArcGIS appends georeferencing metadata after the JPEG end marker.
  [[ -s $1 ]] && file -b "$1" | grep -Eq "JPEG image.*[^0-9]${2}([^0-9]|$)" &&
    tail -c 4096 "$1" | LC_ALL=C grep -aF $'\xff\xd9' >/dev/null
}
fetch_naip() (
  local file=data/$1.jpg bbox=$2 dims=$3
  valid_jpeg "$file" "$dims" && return 0
  mkdir -p data
  local part=$file.$$.part
  trap 'rm -f "$part"' EXIT
  curl --connect-timeout 10 --max-time 120 --retry 2 --retry-max-time 250 -fsSL \
    "https://imagery.nationalmap.gov/arcgis/rest/services/USGSNAIPImagery/ImageServer/exportImage?bbox=$bbox&bboxSR=32616&imageSR=32616&size=${dims/x/,}&format=jpg&f=image" -o "$part"
  valid_jpeg "$part" "$dims"
  mv "$part" "$file"
)
if [[ ${BASH_SOURCE[0]} == "$0" ]]; then
  fetch_naip aerial 303508,4770032,306788,4773312 3280x3280
fi
