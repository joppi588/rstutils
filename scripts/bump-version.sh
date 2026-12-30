#!/usr/bin/env bash
set -euo pipefail

cargo set-version --workspace --bump "$1"

version=$(cargo metadata --no-deps --format-version 1 |
    python3 -c 'import json, sys; print(json.load(sys.stdin)["packages"][0]["version"])')
npm version "$version" --no-git-tag-version --prefix extensions/vscode
