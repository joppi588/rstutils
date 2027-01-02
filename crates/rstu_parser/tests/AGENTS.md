The tests "test_parser_xxx.rs" list rst files that are expected to be parsed without errors
and files that shall produce a specific error.

The ok files need to have a second fixture in yaml format that specifies the expected parsing output.

All other tests are to be placed in the parser sources directly.
