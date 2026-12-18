#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

cargo install --path crates/rstu --force

cd extensions/vscode
npm ci
npm run build
npx --yes @vscode/vsce package --out rstu.vsix
code --install-extension rstu.vsix --force

printf 'Run Developer: Reload Window in VS Code to activate the updated extension.\n'
