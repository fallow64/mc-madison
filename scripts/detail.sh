#!/bin/bash
# Only attributes describing places, architecture or street works are requested.
set -euo pipefail
mkdir -p data/civic
base=https://maps.cityofmadison.com/arcgis/rest/services/Public
query='geometry=303538,4770062,306758,4773282&geometryType=esriGeometryEnvelope&inSR=32616&outSR=32616&f=json&maxAllowableOffset=0.25&geometryPrecision=2'
page_status() {
  jq -er --arg name "$1" '
    select((.features|type)=="array" and all(.features[]; (.attributes|type)=="object") and
      (if ($name|startswith("parcels")) then
         (.features|length)>0 and all(.features[].attributes; has("Basement") and has("ExteriorWall1"))
       else true end)) |
    if .exceededTransferLimit then "more" else "done" end' "$2"
}
download_layer() {
  local layer=$1 cols=$2 name=$3 start=0 file status
  while true; do
    file=data/civic/"$name$start.json"
    if [[ ! -s $file ]] || ! status=$(page_status "$name" "$file" 2>/dev/null); then
      curl --connect-timeout 10 --retry 2 --retry-max-time 90 --max-time 40 -fsSL "$base/$layer/query?$query&outFields=$cols&orderByFields=OBJECTID&resultRecordCount=1000&resultOffset=$start" -o "$file.$$.part"
      status=$(page_status "$name" "$file.$$.part") || { rm -f "$file.$$.part"; echo "Invalid $file" >&2; return 1; }
      mv "$file.$$.part" "$file"
    fi
    [[ $status == more ]] || break
    start=$((start+1000))
  done
}
download_layer Property_Lookup/MapServer/9 HouseNbr,StreetDir,StreetName,StreetType,PropertyUse,HomeStyle,YearBuilt,Stories,ExteriorWall1,ExteriorWall2,LocalHistoricalDist,Landmark,Basement,Fireplaces,FinishedAttic,MaxConstructionYear parcels
download_layer OPEN_DATA_TE/MapServer/30 Angle,Text,TextLong,Arrow,MUTCD_ signs
download_layer OPEN_DATA_TE/MapServer/28 Removal_Date,Fixture_Type,Color,Color_Temp lighting
download_layer OPEN_DATA_TE/MapServer/26 Removal_Date,Pole_Type,Fixture_Type utility
download_layer OPEN_DATA_ENGR/MapServer/5 on_street,median_type,structures,Status medians
download_layer OPEN_DATA_PLANNING/MapServer/7 HIST_NAME,CONST_DATE,LM_TYPE,Architecture,URL historic
download_layer OPEN_DATA_TE/MapServer/2 Status,Symbol_Rotation,Side_of_St,Meter_Type parking

# Public neighborhood association polygons for the handheld street atlas.
download_layer OPEN_DATA/MapServer/12 NEIGHB_NAME,STATUS,CLASSIFICA neighborhoods
