const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs/promises");
const os = require("node:os");
const path = require("node:path");
const { runRstuCheck } = require("../dist/rstuProcess");
const { DEFAULT_RSTU_PROCESS_CONFIG, readRstuProcessConfig } = require("../dist/rstuConfiguration");
const { sourceRange } = require("../dist/diagnosticBridge");

async function createExecutable(t, script) {
  const directory = await fs.mkdtemp(path.join(os.tmpdir(), "rstu-process-test-"));
  t.after(() => fs.rm(directory, { recursive: true, force: true }));
  const executable = path.join(directory, "fake-rstu");
  await fs.writeFile(executable, `#!/bin/sh\n${script}\n`);
  await fs.chmod(executable, 0o755);
  return executable;
}

test("real parser bridge preserves diagnostics and maps unsaved Unicode text", { skip: !process.env.RSTU_BIN }, async () => {
  const config = { ...DEFAULT_RSTU_PROCESS_CONFIG, executablePath: process.env.RSTU_BIN };
  const text = "😀\t`unclosed";
  const diagnostics = await runRstuCheck(text, config).result;
  const error = diagnostics.find((diagnostic) => diagnostic.code === "E006");
  assert.equal(error.severity, "error");
  assert.deepEqual(sourceRange(
    text,
    error.posStart,
    error.posEnd,
  ), {
    start: { line: 0, character: 3 }, end: { line: 0, character: 12 },
  });
  const warnings = await runRstuCheck("paragraph\n `unclosed", config).result;
  assert.ok(warnings.some((diagnostic) => diagnostic.severity === "warning"));
  assert.ok(warnings.some((diagnostic) => diagnostic.severity === "error"));
  assert.deepEqual(await runRstuCheck("Hello\n", config).result, []);
});

test("executable is the setting, then the bundled binary, then PATH", async (t) => {
  const bundled = await createExecutable(t, "exit 0");
  const extensionPath = path.dirname(bundled);
  const resolve = (setting) =>
    readRstuProcessConfig({ get: (key, fallback) => key === "executablePath" ? setting : fallback }, extensionPath)
      .executablePath;
  assert.equal(resolve(""), "rstu");
  await fs.mkdir(path.join(extensionPath, "bin"));
  await fs.copyFile(bundled, path.join(extensionPath, "bin", "rstu"));
  assert.equal(resolve(""), path.join(extensionPath, "bin", "rstu"));
  assert.equal(resolve("/custom/rstu"), "/custom/rstu");
});

test("missing executable is an operational failure", async () => {
  const config = {
    ...DEFAULT_RSTU_PROCESS_CONFIG,
    executablePath: "/nonexistent/rstu-executable",
  };
  await assert.rejects(runRstuCheck("text", config).result);
});

test("enforces configured stdout and stderr byte limits", { skip: process.platform === "win32" }, async (t) => {
  const stdoutExecutable = await createExecutable(t, "cat >/dev/null; printf '12345'");
  const stdoutConfig = {
    ...DEFAULT_RSTU_PROCESS_CONFIG,
    executablePath: stdoutExecutable,
    maxStdoutLength: 4,
    timeoutMs: 1000,
  };
  await assert.rejects(
    runRstuCheck("", stdoutConfig).result,
    /rstu output exceeded 4 bytes/,
  );
  const stderrExecutable = await createExecutable(t, "cat >/dev/null; printf '12345' >&2");
  const stderrConfig = {
    ...DEFAULT_RSTU_PROCESS_CONFIG,
    executablePath: stderrExecutable,
    maxStderrLength: 4,
    timeoutMs: 1000,
  };
  await assert.rejects(
    runRstuCheck("", stderrConfig).result,
    /rstu error output exceeded 4 bytes/,
  );
});

test("enforces the configured process timeout", { skip: process.platform === "win32" }, async (t) => {
  const executable = await createExecutable(t, "exec sleep 2");
  await assert.rejects(
    runRstuCheck("", {
      ...DEFAULT_RSTU_PROCESS_CONFIG,
      executablePath: executable,
      timeoutMs: 50,
    }).result,
    /rstu check timed out after 50 ms/,
  );
});
