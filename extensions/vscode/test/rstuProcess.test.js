const test = require("node:test");
const assert = require("node:assert/strict");
const { runRstuCheck } = require("../dist/rstuProcess");
const { sourceRange } = require("../dist/diagnosticBridge");

test("real parser bridge preserves diagnostics and maps unsaved Unicode text", { skip: !process.env.RSTU_BIN }, async () => {
  const text = "😀\t`unclosed";
  const diagnostics = await runRstuCheck(process.env.RSTU_BIN, text).result;
  const error = diagnostics.find((diagnostic) => diagnostic.code === "E006");
  assert.equal(error.severity, "error");
  assert.deepEqual(sourceRange(
    text,
    error.posStart,
    error.posEnd,
  ), {
    start: { line: 0, character: 3 }, end: { line: 0, character: 12 },
  });
  const warnings = await runRstuCheck(process.env.RSTU_BIN, "paragraph\n `unclosed").result;
  assert.ok(warnings.some((diagnostic) => diagnostic.severity === "warning"));
  assert.ok(warnings.some((diagnostic) => diagnostic.severity === "error"));
  assert.deepEqual(await runRstuCheck(process.env.RSTU_BIN, "Hello\n").result, []);
});

test("missing executable is an operational failure", async () => {
  await assert.rejects(runRstuCheck("/nonexistent/rstu-executable", "text").result);
});
