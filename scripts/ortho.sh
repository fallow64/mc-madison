#!/bin/bash
# WisDOT / WROC 2024 Dane County 6-inch leaf-off imagery, downsampled
# to three pixels per block. Keep the local cache separate from the save.
# https://www.arcgis.com/home/item.html?id=e2617575ad114987bba7c80130386ae4
set -euo pipefail
mkdir -p data/ortho
service='https://di-wisdot.img.arcgis.com/arcgis/rest/services/County/Dane/ImageServer/exportImage'
rule='%7B%22mosaicMethod%22%3A%22esriMosaicNorthwest%22%2C%22where%22%3A%22Year%20%3D%20%272024%27%22%7D'

source scripts/aerial.sh
fetch_tile() {
    local i=$1 j=$2
    local x=$((305148 - 1844 + i * 1152)) z=$((4771672 + 1728 - j * 1152))
    local file="data/ortho/dane2024-${i}-${j}.jpg"
    valid_jpeg "$file" 3456x3456 && return 0
    local part="$file.$$.part"
    local url="$service?bbox=$x,$((z-1152)),$((x+1152)),$z&bboxSR=32616&imageSR=32616&size=3456,3456&format=jpg&f=image&bandIds=0,1,2&compressionQuality=90&mosaicRule=$rule"
    if curl --connect-timeout 8 --max-time 50 --retry 1 --retry-max-time 60 --max-filesize 11000000 -fsSL "$url" -o "$part" && valid_jpeg "$part" 3456x3456; then
        mv "$part" "$file"
    else
        rm -f "$part"
        echo "Optional WisDOT tile $i,$j unavailable. Using NAIP in this area." >&2
    fi
}
# Two active exports at most. Prioritize downtown.
export -f valid_jpeg fetch_tile
export service rule
for j in 1 0 2; do
    for i in 1 0 2; do printf '%d %d\n' "$i" "$j"; done
done | xargs -n2 -P2 bash -c 'fetch_tile "$@"' _
