Please read docs/good_practice.md

Keep PRs small. Don't mix issues. In return, I promise a quick review.
Apply https://www.conventionalcommits.org/en/v1.0.0/ on PR level.


Bugs (I expect a lot in this phase)
- Parser:
  * Check the test cases translated from docutils for mistakes.
  * Add a test case as rst file in data  and explain the expected behavior, ideally as a yaml fixture in rstu_parser/tests/expected_yaml.
  * Hint: Generate a YAML fixture with `bash scripts/rst2yaml.sh data/<path>.rst`; it overwrites the matching file under `crates/rstu_parser/tests/expected_yaml/`. The `rst2yaml` VS Code task does the same for the active RST file.
