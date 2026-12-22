#!/bin/bash
set -euo pipefail
mkdir -p data/laz
base=https://rockyweb.usgs.gov/vdelivery/Datasets/Staged/Elevation/LPC/Projects/WI_5County_B24/WI_5County_2_B24/LAZ
export base

# wc is portable; stat flags differ between GNU and BSD.
size() { if [[ -f $1 ]]; then echo $(($(wc -c < "$1"))); else echo 0; fi; }
fetch_laz() {
  local file=data/laz/$1.laz expected=$2
  local part=$file.part bytes
  local -a resume=()
  bytes=$(size "$file")
  if ((bytes == expected)); then return; fi
  # Preserve legacy partial downloads. Only resume a short staged file.
  if ((bytes > 0 && bytes < expected)) && [[ ! -e $part ]]; then
    cp "$file" "$part"
  fi
  bytes=$(size "$part")
  if ((bytes > expected)); then rm -f "$part"; fi
  if ((bytes > 0 && bytes < expected)); then resume=(-C -); fi
  if ((bytes != expected)); then
    curl -fsSL --connect-timeout 15 --max-time 600 --retry 3 --retry-max-time 1800 "${resume[@]}" \
      "$base/USGS_LPC_WI_5County_B24_16TCN$1.laz" -o "$part"
  fi
  if [[ $(size "$part") != "$expected" ]]; then
    echo "Unexpected size for $part" >&2
    rm -f "$part"
    return 1
  fi
  mv "$part" "$file"
}
export -f size fetch_laz
need_grid=0 need_surface=0
missing=()
while read -r id bytes || [[ -n $id ]]; do
  grid=$(size "data/$id.grid")
  surface=$(size "data/$id.surface")
  if ((grid == 5000000 && surface == 4000000)); then continue; fi
  ((grid == 5000000)) || need_grid=1
  ((surface == 4000000)) || need_surface=1
  missing+=("$id" "$bytes")
done < references/tiles.txt
if ((${#missing[@]})); then
  printf '%s %s\n' "${missing[@]}" | xargs -P6 -n2 bash -ec 'fetch_laz "$@"' _
fi
