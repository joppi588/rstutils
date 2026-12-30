#!/usr/bin/env bash
set -euo pipefail

if [[ $# -gt 1 || ( $# -eq 1 && "$1" != "--dry-run" ) ]]; then
    printf 'Usage: %s [--dry-run]\n' "$0" >&2
    exit 2
fi

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

cargo test --workspace

crate_manifests=(crates/*/Cargo.toml)
if [[ ! -e ${crate_manifests[0]} ]]; then
    printf 'No crate manifests found under crates/.\n' >&2
    exit 1
fi

if [[ ${1:-} == "--dry-run" ]]; then
    for manifest in "${crate_manifests[@]}"; do
        cargo package --list --allow-dirty --manifest-path "$manifest" > /dev/null
    done
    printf 'Local package checks passed. No crates were published.\n'
    exit 0
fi

packages=()
metadata=$(cargo metadata --no-deps --format-version 1)
while read -r name version; do
    # Sparse index layout for names of four or more characters.
    url="https://index.crates.io/${name:0:2}/${name:2:2}/$name"
    response=$(curl -sS -A rstutils-release -w '\n%{http_code}' "$url")
    status=${response##*$'\n'}
    if [[ $status != 200 && $status != 404 ]]; then
        printf 'Cannot query crates.io for %s: HTTP %s\n' "$name" "$status" >&2
        exit 1
    fi
    if [[ $status == 200 ]] && jq -es --arg v "$version" 'any(.[]; .vers == $v)' \
        <<<"${response%$'\n'*}" > /dev/null; then
        printf '%s %s is already published.\n' "$name" "$version"
    else
        packages+=(--package "$name")
    fi
done < <(jq -r '.packages[] | select(.publish != []) | "\(.name) \(.version)"' <<<"$metadata")

if [[ ${#packages[@]} -eq 0 ]]; then
    printf 'All crates are up to date on crates.io.\n'
    exit 0
fi

cargo publish "${packages[@]}"
