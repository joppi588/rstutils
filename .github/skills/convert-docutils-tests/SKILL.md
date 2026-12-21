---
name: convert-docutils-tests
description: Convert docutils tests
---

# Convert docutils tests

Use this skill when converting docutils tests.
Docutils tests are written in python and located in
/workspaces/rstutils/docutils/test/test_parsers/test_rst
They contain hard-coded rst snippets and the expected parsing result.

For each test file, create two new rust test function types:
    Expected error: If the parsing result has a system_message, create a test case expecting an error
    Ok: Otherwise assert that the parsing result matches the yaml fixture
For each test case in the test file, create a rst fixture, and a test case for rstest.
Store RST input fixtures in rstutils/data and expected YAML fixtures in rstutils/crates/rstu_parser/tests/expected_yaml.
Delete test functions without associated test cases.

Comment out test cases that use features not implemented so far.

Don't run the tests yet.

Double check that no test cases are missed (count the <document source> tags or `["""`)
