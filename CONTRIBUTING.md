Please read docs/good_practice.md

Keep PRs small. Don't mix issues. In return, I promise a quick review.
Apply https://www.conventionalcommits.org/en/v1.0.0/ on PR level.

## Releasing

1. Run `scripts/bump-version.sh patch` (or `minor`, `major`) and merge the result into main.
2. On an up-to-date main, run `scripts/release.sh`. It pushes the tag `vX.Y.Z`.
3. Approve the `publish` job of the Release workflow under the repository's Actions tab.

The workflow publishes missing crates to crates.io, creates a GitHub release and
publishes the Linux VS Code extensions (x64 and arm64). If it fails part way,
re-run the failed jobs; published versions are skipped.

One-time setup by the maintainer (no publishing secrets are needed):

- GitHub: create the environment `release`, add a required reviewer and limit it to `v*` tags.
- crates.io: add a Trusted Publisher to every crate (repository `joppi588/rstutils`,
  workflow `release.yml`, environment `release`).
- [Visual Studio Marketplace](https://marketplace.visualstudio.com/manage): create the
  publisher `jschmaehling` if necessary and add a Trusted Publishing policy with the same values.
  If the very first publish is rejected, upload the VSIX files from the GitHub release manually.


Bugs (I expect a lot in this phase)
- Parser:
  * Check the test cases translated from docutils for mistakes.
  * Add a test case as rst file in data  and explain the expected behavior, ideally as a yaml fixture in rstu_parser/tests/expected_yaml.
  * Hint: Generate a YAML fixture with `bash scripts/rst2yaml.sh data/<path>.rst`; it overwrites the matching file under `crates/rstu_parser/tests/expected_yaml/`. The `rst2yaml` VS Code task does the same for the active RST file.
