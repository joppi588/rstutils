const test = require("node:test");
const assert = require("node:assert/strict");
const Module = require("node:module");

test("publishes active-editor diagnostics and clears them after switching", { skip: !process.env.RSTU_BIN }, async () => {
  const handlers = {};
  const event = (name) => (handler) => { handlers[name] = handler; return { dispose() {} }; };
  const values = new Map();
  const collection = {
    set(uri, diagnostics) { values.set(uri.toString(), diagnostics); },
    clear() { values.clear(); },
    dispose() {},
  };
  const uri = { toString: () => "untitled:example" };
  let text = "paragraph\n `unclosed";
  const document = {
    uri, version: 1, languageId: "restructuredtext", fileName: "Untitled-1",
    getText: () => text,
  };
  const vscode = {
    DiagnosticSeverity: { Error: 0, Warning: 1 },
    Diagnostic: class { constructor(range, message, severity) { Object.assign(this, { range, message, severity }); } },
    Range: class { constructor(sl, sc, el, ec) { Object.assign(this, { sl, sc, el, ec }); } },
    languages: { createDiagnosticCollection: () => collection },
    window: {
      activeTextEditor: { document },
      createOutputChannel: () => ({ appendLine() {}, show() {}, dispose() {} }),
      showErrorMessage: async () => undefined,
      onDidChangeActiveTextEditor: event("editor"),
    },
    workspace: {
      getConfiguration: () => ({
        get: (key, fallback) => key === "executablePath" ? process.env.RSTU_BIN : fallback,
      }),
      onDidChangeTextDocument: event("change"),
      onDidCloseTextDocument: event("close"),
      onDidOpenTextDocument: event("open"),
      onDidChangeConfiguration: event("configuration"),
    },
  };
  const load = Module._load;
  Module._load = function(request, ...args) {
    return request === "vscode" ? vscode : load.call(this, request, ...args);
  };
  const context = { subscriptions: [] };
  try {
    require("../dist/extension").activate(context);
    for (let i = 0; i < 100 && !values.has(uri.toString()); i++) {
      await new Promise((resolve) => setTimeout(resolve, 20));
    }
    const diagnostics = values.get(uri.toString());
    assert.ok(diagnostics);
    assert.ok(diagnostics.some((item) => item.severity === 0 && item.code === "E006"));
    assert.ok(diagnostics.some((item) => item.severity === 1 && item.code === "W001"));
    assert.ok(diagnostics.every((item) => item.source === "rstu"));
    text = "valid";
    document.version++;
    handlers.change({ document });
    assert.equal(values.size, 0);
    vscode.window.activeTextEditor = undefined;
    handlers.editor();
    await new Promise((resolve) => setTimeout(resolve, 350));
    assert.equal(values.size, 0);
  } finally {
    for (const subscription of context.subscriptions) subscription.dispose();
    Module._load = load;
  }
});
