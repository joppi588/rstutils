const test = require("node:test");
const assert = require("node:assert/strict");
const { parseResponse, sourceRange } = require("../dist/protocol");

test("validates diagnostic shape and exit status", () => {
  const warning = {
    severity: "warning", code: "W001", message: "Warning",
    start_line: 1, start_column: 1, end_line: 1, end_column: 2,
  };
  const error = {
    severity: "error", code: "E006", message: "Error",
    start_line: 2, start_column: 4, end_line: 2, end_column: 8,
  };
  assert.deepEqual(parseResponse(JSON.stringify({ diagnostics: [warning, error] }), 1), [warning, error]);
  assert.throws(() => parseResponse(JSON.stringify({ diagnostics: [error] }), 0), /exit status/);
  assert.throws(() => parseResponse('{"diagnostics":[{"severity":"error"}]}', 1), /malformed/);
  assert.throws(() => parseResponse(JSON.stringify({
    diagnostics: [{ ...error, end_column: "8" }],
  }), 1), /malformed/);
  assert.throws(() => parseResponse("not json", 0));
});

test("maps start and end positions to UTF-16 ranges, including tabs and surrogate pairs", () => {
  const text = "😀\t`x";
  assert.deepEqual(sourceRange(text, 1, 1, 1, 2), {
    start: { line: 0, character: 0 }, end: { line: 0, character: 2 },
  });
  assert.deepEqual(sourceRange(text, 1, 5, 1, 9), {
    start: { line: 0, character: 2 }, end: { line: 0, character: 3 },
  });
  assert.deepEqual(sourceRange(text, 1, 9, 1, 10), {
    start: { line: 0, character: 3 }, end: { line: 0, character: 4 },
  });
  assert.deepEqual(sourceRange("one\ntwo", 1, 2, 2, 2), {
    start: { line: 0, character: 1 }, end: { line: 1, character: 1 },
  });
});

test("maps synthetic lines, EOF, CRLF and trimmed trailing whitespace", () => {
  assert.deepEqual(sourceRange("a \t\r\nlast", 1, 2, 1, 4), {
    start: { line: 0, character: 1 }, end: { line: 0, character: 1 },
  });
  assert.deepEqual(sourceRange("a \t\r\nlast", 2, 1, 2, 2), {
    start: { line: 1, character: 0 }, end: { line: 1, character: 1 },
  });
  assert.deepEqual(sourceRange("last", 2, 1, 2, 1), {
    start: { line: 0, character: 4 }, end: { line: 0, character: 4 },
  });
  assert.deepEqual(sourceRange("", 0, 1, 0, 1), {
    start: { line: 0, character: 0 }, end: { line: 0, character: 0 },
  });
});
