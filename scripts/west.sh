#!/bin/bash
set -euo pipefail
# A single 512m wide supplement reuses the LiDAR already cached for campus.
source scripts/aerial.sh
fetch_naip west 303292,4770904,303804,4771928 512x1024
# Reuse the same city's pagination and cache as the mile.
source scripts/detail.sh
query='geometry=303292,4770904,303539,4771928&geometryType=esriGeometryEnvelope&inSR=32616&outSR=32616&f=json&maxAllowableOffset=0.25&geometryPrecision=2'
download_layer OPEN_DATA_ENGR/MapServer/7 source_area_desc west
download_layer OPEN_DATA/MapServer/0 SPP_COM,DIAMETER,STATUS westTrees
download_layer Property_Lookup/MapServer/9 HouseNbr,StreetDir,StreetName,StreetType,PropertyUse,HomeStyle,YearBuilt,Stories,ExteriorWall1,ExteriorWall2,LocalHistoricalDist,Landmark,Basement,Fireplaces,FinishedAttic,MaxConstructionYear parcelsW
download_layer OPEN_DATA_TE/MapServer/30 Angle,Text,TextLong,Arrow,MUTCD_ signsW
download_layer OPEN_DATA_TE/MapServer/28 Removal_Date,Fixture_Type,Color,Color_Temp lightsW
download_layer OPEN_DATA_TE/MapServer/26 Removal_Date,Pole_Type,Fixture_Type utilityW
stage=$(mktemp -d data/.west.XXXXXX)
trap 'rm -rf "$stage"' EXIT
jq -c '.features[] |[.geometry.x-305148.088,4771671.624-.geometry.y,.attributes.SPP_COM,.attributes.DIAMETER,.attributes.STATUS] | select(.[0] < -1640)' data/civic/westTrees*.json > "$stage/west-trees.jsonl"
jq -c '.features[] | select(.attributes.source_area_desc|endswith("Roof")) | .geometry.rings | map(map([.[0]-305148.088,4771671.624-.[1]]))|select((.[0]|map(.[0])|max)< -1639)|{points:.[0],holes:.[1:],tags:{building:"yes"}}' data/civic/west[0-9]*.json > "$stage/west-roofs.jsonl"
[[ -s $stage/west-trees.jsonl && -s $stage/west-roofs.jsonl ]]
mv "$stage"/west-*.jsonl data/
