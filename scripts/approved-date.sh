#!/usr/bin/env bash
# Prints the Arch day (YYYY/MM/DD) a new ISO is built from: the day computers with a current Settings are moved to.
#
# There are two approval lists in zohara-pipeline (see zohara-settings/docs/UPDATES.md). manifest-v2.json holds the days that need
# a Settings which knows about Plasma without X11, and counts when it exists; otherwise manifest.json does. An ISO has the current
# Settings, so it uses the same order. Built from the first list only, it would install a kernel that is months old.
#
# Package builds (build-store.yml and the others) stay on manifest.json on purpose: a new Settings or Store must still start on
# computers that have not moved to the newer day yet.
set -euo pipefail
base="${ZOHARA_PIPELINE_URL:-https://raw.githubusercontent.com/Zohaib8090/zohara-pipeline/main}"
body="$(mktemp)"; trap 'rm -f "$body"' EXIT
fetch() { curl --silent --show-error --location --retry 3 --max-time 60 --output "$body" --write-out '%{http_code}' "$base/$1"; }
code="$(fetch manifest-v2.json)"
# only "there is no such file" falls back; a server error must not quietly build an old day
if [ "$code" = 404 ]; then code="$(fetch manifest.json)"; fi
[ "$code" = 200 ] || { echo "could not read the approval list (HTTP $code)" >&2; exit 1; }
d="$(sed -n 's/.*"approved_date": *"\([0-9/]*\)".*/\1/p' "$body")"
[[ "$d" =~ ^[0-9]{4}/[0-9]{2}/[0-9]{2}$ ]] || { echo "the approval list has no valid date" >&2; exit 1; }
echo "$d"
