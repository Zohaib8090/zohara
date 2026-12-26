#!/usr/bin/env bash
# Prints the commit of zohara-settings an ISO is built from. zohara-profile/settings-ref holds either a full commit (a release:
# the ISO gets exactly that Settings) or a branch name such as "main" (development: whatever that branch holds now).
set -euo pipefail
ref="$(tr -d '[:space:]' < "$(dirname "${BASH_SOURCE[0]}")/../zohara-profile/settings-ref")"
if [[ "$ref" =~ ^[0-9a-f]{40}$ ]]; then
    echo "$ref"
elif [[ "$ref" =~ ^[A-Za-z0-9][A-Za-z0-9._/-]*$ ]]; then
    sha="$(git ls-remote https://github.com/Zohaib8090/zohara-settings.git "refs/heads/$ref" | cut -f1)"
    [ -n "$sha" ] || { echo "zohara-settings has no branch '$ref'" >&2; exit 1; }
    echo "$sha"
else
    echo "zohara-profile/settings-ref is empty or not a commit or branch name" >&2; exit 1
fi
