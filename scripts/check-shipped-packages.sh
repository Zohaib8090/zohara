#!/bin/sh
# The shipped-package list that Settings and the Store carry must equal zohara-profile/packages.x86_64.
# Usage: scripts/check-shipped-packages.sh [path to the zohara-settings checkout]
here="$(cd "$(dirname "$0")/.." && pwd)"
settings="${1:-$here/../zohara-settings}"
list() { grep -v -e '^[[:space:]]*#' -e '^[[:space:]]*$' "$1" | tr -d ' \r' | LC_ALL=C sort -u; }
want="$(list "$here/zohara-profile/packages.x86_64")"
bad=0
for f in "$here/zohara-store-rs/data/shipped-packages.txt" "$settings/data/shipped-packages.txt"; do
  if [ ! -f "$f" ]; then echo "missing: $f"; bad=1
  elif [ "$(list "$f")" != "$want" ]; then echo "differs from packages.x86_64: $f"; bad=1
  else echo "same: $f"; fi
done
exit "$bad"
