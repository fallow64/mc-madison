#!/bin/bash
# Shared by city.sh and trees.sh. Keep replacements on the data filesystem.
mkdir -p data
stage=$(mktemp -d data/.pages.XXXXXX)
trap 'rm -rf "$stage"' EXIT
base=https://maps.cityofmadison.com/arcgis/rest/services/Public
query='geometry=303508,4770032,306788,4773312&geometryType=esriGeometryEnvelope&inSR=32616&outSR=32616&f=json'

page_state() {
    jq -ser --arg layer "$1" '
        def polygon: .geometry.rings | type=="array" and length>0 and
            all(.[]; type=="array" and length>0 and
                all(.[]; (.[0]|type)=="number" and (.[1]|type)=="number"));
        select(length==1) | .[0] |
        select(.error==null and (.features|type)=="array" and
            all(.features[];
                if $layer=="tree" then
                    (.geometry.x|type)=="number" and (.geometry.y|type)=="number"
                    and (.attributes|has("SPP_COM") and has("DIAMETER") and has("STATUS"))
                elif $layer=="city" then
                    (.attributes.source_area_desc|type)=="string" and polygon
                else polygon end)) |
        if .exceededTransferLimit==true and $layer!="lakes" then "more"
        elif (has("exceededTransferLimit")|not) or .exceededTransferLimit==false then "done"
        else empty end' "$2"
}

load_page() {
    local layer=$1 name=$2 url=$3
    page=data/$name
    if [[ -s $page ]] && state=$(page_state "$layer" "$page" 2>/dev/null); then
        return
    fi
    page=$stage/$name
    curl -fsSL --connect-timeout 15 --max-time 90 --retry 3 --retry-max-time 180 "$url" -o "$page"
    state=$(page_state "$layer" "$page") || {
        echo "Invalid ArcGIS response for $name" >&2
        return 1
    }
}

build_pages() {
    local layer=$1 url=$2 output=$3 filter=$4 offset=0 file
    local -a pages=()
    while true; do
        load_page "$layer" "$layer$offset" "$url&orderByFields=OBJECTID&resultRecordCount=1000&resultOffset=$offset"
        pages+=("$page")
        [[ $state == more ]] || break
        offset=$((offset+1000))
    done
    # Rebuild from the exact ordered chain, ignoring stale pages after its end.
    jq -c "$filter" "${pages[@]}" > "$stage/$output"
    for file in "$stage"/*; do
        [[ $file == "$stage/$output" ]] || mv -f "$file" "data/${file##*/}"
    done
    if ! cmp -s "$stage/$output" "data/$output"; then
        mv -f "$stage/$output" "data/$output"
    fi
}
