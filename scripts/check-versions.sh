#!/usr/bin/env bash
# Check that all crates and the VS Code extension share one version.
# Usage: check-versions.sh [vX.Y.Z]
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

metadata=$(cargo metadata --no-deps --format-version 1)
version=$(jq -r '.packages[] | select(.name == "rstu") | .version' <<<"$metadata")

mismatches=$(jq -r --arg v "$version" '
    .packages[]
    | (select(.version != $v) | "\(.name) has version \(.version)"),
      (.name as $name | .dependencies[]
       | select(.path != null and .req != "^\($v)" and .kind != "dev")
       | "\($name) requires \(.name) \(.req)")
' <<<"$metadata")

extension=extensions/vscode
for found in \
    "package.json:$(jq -r .version "$extension/package.json")" \
    "package-lock.json:$(jq -r .version "$extension/package-lock.json")" \
    "package-lock.json root package:$(jq -r '.packages[""].version' "$extension/package-lock.json")"; do
    if [[ ${found##*:} != "$version" ]]; then
        mismatches+=$'\n'"extension ${found%:*} has version ${found##*:}"
    fi
done

if [[ $# -gt 0 && $1 != "v$version" ]]; then
    mismatches+=$'\n'"tag $1 does not match v$version"
fi

if [[ -n $mismatches ]]; then
    printf 'Version mismatch (rstu is %s):\n%s\n' "$version" "$mismatches" >&2
    exit 1
fi

printf '%s\n' "$version"
