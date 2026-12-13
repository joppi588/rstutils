const test = require("node:test");
const assert = require("node:assert/strict");
const { runCheck } = require("../dist/process");
const { sourceRange } = require("../dist/protocol");

test("real parser bridge preserves diagnostics and maps unsaved Unicode text", { skip: !process.env.RSTU_BIN }, async () => {
  const text = "😀\t`unclosed";
  const diagnostics = await runCheck(process.env.RSTU_BIN, text).result;
  const error = diagnostics.find((diagnostic) => diagnostic.code === "E006");
  assert.equal(error.severity, "error");
  assert.deepEqual(sourceRange(
    text,
    error.start_line,
    error.start_column,
    error.end_line,
    error.end_column,
  ), {
    start: { line: 0, character: 3 }, end: { line: 0, character: 12 },
  });
  const warnings = await runCheck(process.env.RSTU_BIN, "paragraph\n `unclosed").result;
  assert.ok(warnings.some((diagnostic) => diagnostic.severity === "warning"));
  assert.ok(warnings.some((diagnostic) => diagnostic.severity === "error"));
  assert.deepEqual(await runCheck(process.env.RSTU_BIN, "Hello\n").result, []);
});

test("missing executable is an operational failure", async () => {
  await assert.rejects(runCheck("/nonexistent/rstu-executable", "text").result);
});
