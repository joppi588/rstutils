run `rstu convert` to convert a rst file to json or yaml.

`rstu check <file>` checks a file; use `-` to read standard input. By default,
diagnostics use `file:line:column: severity code: message` format. Pass
`--output json` for machine-readable output:

```json
{"diagnostics":[{"severity":"error","code":"E006","message":"...","line":1,"column":1}]}
```

Lines are one-based for user input (line zero is synthetic); columns are
one-based Unicode scalar positions after tab expansion to eight-column stops
and removal of trailing spaces. Diagnostics contain all emitted warnings and
at most one fatal error. Exit status is 0 without a fatal error, 1 for a
fatal parser error, and 2 for an input or command-line error.
