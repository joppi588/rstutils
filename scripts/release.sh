#!/usr/bin/env bash
# Tag the current main commit, which starts the release workflow.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

fail() {
    printf '%s\n' "$1" >&2
    exit 1
}

[[ $(git branch --show-current) == main ]] || fail 'Releases must be made from main.'
git diff --quiet HEAD || fail 'Commit or stash your changes first.'
git fetch --quiet origin main
[[ $(git rev-parse HEAD) == $(git rev-parse FETCH_HEAD) ]] || fail 'main differs from origin/main.'

version=$(scripts/check-versions.sh)
tag="v$version"

git rev-parse --quiet --verify "refs/tags/$tag" > /dev/null && fail "Tag $tag already exists."
remote_tag=$(git ls-remote --tags origin "refs/tags/$tag")
[[ -z $remote_tag ]] || fail "Tag $tag already exists on origin."

read -r -p "Release $tag from $(git rev-parse --short HEAD)? [y/N] " answer
[[ $answer == [yY] ]] || fail 'Aborted.'

git tag -a "$tag" -m "Release $tag"
if ! git push origin "refs/tags/$tag"; then
    git tag -d "$tag"
    fail "Could not push $tag."
fi

printf 'Approve the release at https://github.com/joppi588/rstutils/actions\n'
