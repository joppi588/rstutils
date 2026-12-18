import * as vscode from "vscode";
import { Controller, DocumentSnapshot } from "./controller";
import { DEFAULT_RSTU_PROCESS_CONFIG, runRstuCheck } from "./rstuProcess";
import { sourceRange } from "./diagnosticBridge";

function isRst(document: vscode.TextDocument): boolean {
  return document.languageId === "restructuredtext" || document.languageId === "rst" ||
    document.fileName.toLowerCase().endsWith(".rst");
}

function snapshot(document: vscode.TextDocument): DocumentSnapshot {
  return { uri: document.uri.toString(), version: document.version, text: document.getText() };
}

export function activate(context: vscode.ExtensionContext): void {
  const collection = vscode.languages.createDiagnosticCollection("rstu");
  const output = vscode.window.createOutputChannel("RST Utils");
  let lastError: string | undefined;
  let activeUri: string | undefined;
  const controller = new Controller({
    start: (text) => {
      const settings = vscode.workspace.getConfiguration("rstu");
      return runRstuCheck(text, {
        executablePath: settings.get<string>(
          "executablePath",
          DEFAULT_RSTU_PROCESS_CONFIG.executablePath,
        ),
        maxStdoutLength: settings.get<number>(
          "maxStdoutLength",
          DEFAULT_RSTU_PROCESS_CONFIG.maxStdoutLength,
        ),
        maxStderrLength: settings.get<number>(
          "maxStderrLength",
          DEFAULT_RSTU_PROCESS_CONFIG.maxStderrLength,
        ),
        timeoutMs: settings.get<number>(
          "timeoutMs",
          DEFAULT_RSTU_PROCESS_CONFIG.timeoutMs,
        ),
      });
    },
    clear: () => collection.clear(),
    recovered: () => { lastError = undefined; },
    error: (error) => {
      const message = error instanceof Error ? error.message : String(error);
      output.appendLine(`rstu check failed: ${message}`);
      if (message !== lastError) {
        lastError = message;
        void vscode.window.showErrorMessage(`RST Utils: ${message}`, "Show Output").then((choice) => {
          if (choice === "Show Output") output.show();
        });
      }
    },
    publish: (document, diagnostics) => {
      const current = vscode.window.activeTextEditor?.document;
      if (!current || current.uri.toString() !== document.uri || current.version !== document.version) {
        return;
      }
      const converted = diagnostics.map((diagnostic) => {
        const range = sourceRange(
          document.text,
          diagnostic.posStart,
          diagnostic.posEnd,
        );
        const result = new vscode.Diagnostic(
          new vscode.Range(range.start.line, range.start.character, range.end.line, range.end.character),
          diagnostic.message,
          diagnostic.severity === "error" ? vscode.DiagnosticSeverity.Error : vscode.DiagnosticSeverity.Warning,
        );
        result.code = diagnostic.code;
        result.source = "rstu";
        return result;
      });
      collection.set(current.uri, converted);
    },
  });
  const activateEditor = () => {
    const document = vscode.window.activeTextEditor?.document;
    const active = document && isRst(document) ? snapshot(document) : undefined;
    activeUri = active?.uri;
    controller.activate(active);
  };
  context.subscriptions.push(
    { dispose: () => controller.dispose() },
    collection,
    output,
    vscode.window.onDidChangeActiveTextEditor(activateEditor),
    vscode.workspace.onDidChangeTextDocument((event) => {
      const current = vscode.window.activeTextEditor?.document;
      if (current && event.document.uri.toString() === current.uri.toString() && isRst(current)) {
        controller.change(snapshot(current));
      }
    }),
    vscode.workspace.onDidCloseTextDocument((document) => {
      if (activeUri === document.uri.toString()) {
        activeUri = undefined;
        controller.activate(undefined);
      }
    }),
    vscode.workspace.onDidOpenTextDocument((document) => {
      if (vscode.window.activeTextEditor?.document.uri.toString() === document.uri.toString()) {
        activateEditor();
      }
    }),
    vscode.workspace.onDidChangeConfiguration((event) => {
      if (event.affectsConfiguration("rstu")) activateEditor();
    }),
  );
  activateEditor();
}
