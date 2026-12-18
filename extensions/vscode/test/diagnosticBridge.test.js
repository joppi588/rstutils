const test = require("node:test");
const assert = require("node:assert/strict");
const { parseResponse, sourceRange } = require("../dist/diagnosticBridge");

test("validates diagnostic shape and exit status", () => {
  const warning = {
    severity: "warning", code: "W001", message: "Warning",
    posStart: { line: 1, column: 1 },
    posEnd: { line: 1, column: 2 },
  };
  const error = {
    severity: "error", code: "E006", message: "Error",
    posStart: { line: 2, column: 4 },
    posEnd: { line: 2, column: 8 },
  };
  const warningJson = {
    severity: "warning", code: "W001", message: "Warning",
    pos_start: { line: 1, column: 1 },
    pos_end: { line: 1, column: 2 },
  };
  const errorJson = {
    severity: "error", code: "E006", message: "Error",
    pos_start: { line: 2, column: 4 },
    pos_end: { line: 2, column: 8 },
  };
  assert.deepEqual(parseResponse(JSON.stringify({ diagnostics: [warningJson, errorJson] }), 1), [warning, error]);
  assert.throws(() => parseResponse(JSON.stringify({ diagnostics: [errorJson] }), 0), /exit status/);
  assert.throws(() => parseResponse('{"diagnostics":[{"severity":"error"}]}', 1), /malformed/);
  assert.throws(() => parseResponse(JSON.stringify({
    diagnostics: [{ ...errorJson, pos_end: { line: 2, column: "8" } }],
  }), 1), /malformed/);
  assert.throws(() => parseResponse("not json", 0));
});

test("maps start and end positions to UTF-16 ranges, including tabs and surrogate pairs", () => {
  const text = "😀\t`x";
  assert.deepEqual(sourceRange(text, { line: 1, column: 1 }, { line: 1, column: 2 }), {
    start: { line: 0, character: 0 }, end: { line: 0, character: 2 },
  });
  assert.deepEqual(sourceRange(text, { line: 1, column: 5 }, { line: 1, column: 9 }), {
    start: { line: 0, character: 2 }, end: { line: 0, character: 3 },
  });
  assert.deepEqual(sourceRange(text, { line: 1, column: 9 }, { line: 1, column: 10 }), {
    start: { line: 0, character: 3 }, end: { line: 0, character: 4 },
  });
  assert.deepEqual(sourceRange("one\ntwo", { line: 1, column: 2 }, { line: 2, column: 2 }), {
    start: { line: 0, character: 1 }, end: { line: 1, character: 1 },
  });
});

test("maps synthetic lines, EOF, CRLF and trimmed trailing whitespace", () => {
  assert.deepEqual(sourceRange("a \t\r\nlast", { line: 1, column: 2 }, { line: 1, column: 4 }), {
    start: { line: 0, character: 1 }, end: { line: 0, character: 1 },
  });
  assert.deepEqual(sourceRange("a \t\r\nlast", { line: 2, column: 1 }, { line: 2, column: 2 }), {
    start: { line: 1, character: 0 }, end: { line: 1, character: 1 },
  });
  assert.deepEqual(sourceRange("last", { line: 2, column: 1 }, { line: 2, column: 1 }), {
    start: { line: 0, character: 4 }, end: { line: 0, character: 4 },
  });
  assert.deepEqual(sourceRange("", { line: 0, column: 1 }, { line: 0, column: 1 }), {
    start: { line: 0, character: 0 }, end: { line: 0, character: 0 },
  });
});
