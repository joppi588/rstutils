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

cargo publish --workspace
