#!/usr/bin/env bash
# A change to the catalog must raise catalog/VERSION (security arena A5): online updates
# and app upgrades only take a catalog whose version is higher than the one in use.
#   scripts/check-catalog-version.sh <base commit>
set -euo pipefail
base=${1:-}
if [ -z "$base" ] || [ "$base" = 0000000000000000000000000000000000000000 ] || ! git cat-file -e "$base^{commit}" 2>/dev/null; then
  echo "no base commit to compare with – skipped"; exit 0
fi
changed=$(git diff --name-only "$base" HEAD -- catalog ':(exclude)catalog/VERSION')
[ -z "$changed" ] && { echo "catalog unchanged"; exit 0; }
old=$(git show "$base:catalog/VERSION" 2>/dev/null || echo 0)
new=$(cat catalog/VERSION)
key() { echo "$1" | tr -d '[:space:]' | awk -F. '{printf "%04d%02d%02d%06d\n",$1,$2,$3,$4}'; }
if [ "$(key "$new")" -le "$(key "$old")" ]; then
  echo "catalog changed ($(echo "$changed" | wc -l | tr -d ' ') files) but catalog/VERSION was not raised ($old → $new)" >&2
  exit 1
fi
echo "catalog/VERSION $old → $new"
