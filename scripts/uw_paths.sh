#!/bin/bash
# UW–Madison Campus Planning & Landscape Architecture, Accessible Pedestrian
# Routes Map. Request only public exterior features within the campus window.
# Set REFRESH=1 for a new survey. Publish each layer after its last page.
set -euo pipefail
base=https://services.arcgis.com/HRPe58bUyBqyyiCt/arcgis/rest/services/Access_Map_V3_VIEW/FeatureServer
bounds='geometry=303300,4770860,305350,4772780&geometryType=esriGeometryEnvelope&inSR=32616&outSR=32616'
mkdir -p data/uw
stage=$(mktemp -d data/uw/.paths.XXXXXX)
trap 'rm -rf "$stage"' EXIT

fetch_layer() {
    local layer=$1 target=data/uw/$2.json offset=0 page count
    local key=rings shape=esriGeometryPolygon tag=Layer filter='1=1'
    local -a pages=()
    if [[ $layer == 1 ]]; then
        key=paths shape=esriGeometryPolyline tag=SLOPE_LAYER
        filter="SLOPE_LAYER = 'Stair' OR PAVED = 'N'"
    fi
    if [[ ${REFRESH:-0} != 1 && -s $target ]] && jq -e --arg key "$key" --arg tag "$tag" '
        type=="array" and length>0 and all(.[]; (.attributes[$tag]|type)=="string" and
        (.geometry[$key]|type)=="array" and (.geometry[$key]|length)>0)' "$target" >/dev/null; then
        return 0
    fi
    while true; do
        page=$stage/$layer-$offset.json
        curl -fsSLG --compressed --connect-timeout 10 --max-time 60 --retry 3 --retry-max-time 190 --data-urlencode "where=$filter" \
            "$base/$layer/query?$bounds&outFields=OBJECTID,$tag&orderByFields=OBJECTID&geometryPrecision=2&resultRecordCount=1000&resultOffset=$offset&f=json" -o "$page"
        # ArcGIS occasionally returns a record without geometry (walk 4348).
        jq -e --arg key "$key" --arg tag "$tag" --arg shape "$shape" '
            .geometryType==$shape and .spatialReference.wkid==32616 and
            (.features|type)=="array" and all(.features[];
                (.attributes.OBJECTID|type)=="number" and (.attributes[$tag]|type)=="string" and
                (.geometry==null or ((.geometry[$key]|type)=="array" and
                all(.geometry[$key][]; length>=2 and ($key=="paths" or (length>=4 and first==last)) and
                    all(.[]; (.[0]|type)=="number" and (.[1]|type)=="number")))))' "$page" >/dev/null
        pages+=("$page")
        jq -e '.exceededTransferLimit==true' "$page" >/dev/null || break
        count=$(jq '.features|length' "$page")
        ((count>0)) || return 1
        offset=$((offset+count))
    done
    jq -cs --arg key "$key" '[.[].features[] | select(.geometry[$key]|length>0)]' "${pages[@]}" > "$stage/$2.json"
    jq -e 'map(.attributes.OBJECTID) | length>0 and .==unique' "$stage/$2.json" >/dev/null
    mv "$stage/$2.json" "$target"
}
fetch_layer 4 walls
fetch_layer 6 walks
fetch_layer 1 grades
