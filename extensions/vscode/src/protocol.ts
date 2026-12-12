export interface ParserDiagnostic {
  severity: "warning" | "error";
  code: string;
  message: string;
  line: number;
  column: number;
}

export interface SourceRange {
  start: { line: number; character: number };
  end: { line: number; character: number };
}

export function parseResponse(output: string, exitCode: number): ParserDiagnostic[] {
  const parsed: unknown = JSON.parse(output);
  if (typeof parsed !== "object" || parsed === null || !("diagnostics" in parsed) ||
      !Array.isArray(parsed.diagnostics)) {
    throw new Error("Invalid rstu JSON response: expected a diagnostics array");
  }
  const diagnostics: ParserDiagnostic[] = [];
  for (const item of parsed.diagnostics) {
    if (typeof item !== "object" || item === null ||
        (item.severity !== "error" && item.severity !== "warning") ||
        typeof item.code !== "string" || item.code.length === 0 ||
        typeof item.message !== "string" ||
        !Number.isSafeInteger(item.line) || item.line < 0 ||
        !Number.isSafeInteger(item.column) || item.column < 1) {
      throw new Error("Invalid rstu JSON response: malformed diagnostic");
    }
    diagnostics.push({
      severity: item.severity,
      code: item.code,
      message: item.message,
      line: item.line,
      column: item.column,
    });
  }
  if ((exitCode === 1) !== diagnostics.some((diagnostic) => diagnostic.severity === "error")) {
    throw new Error("Invalid rstu JSON response: exit status does not match diagnostics");
  }
  return diagnostics;
}

export function sourceRange(text: string, line: number, column: number): SourceRange {
  const lines = text.split("\n");
  const row = Math.min(Math.max(line - 1, 0), lines.length - 1);
  let content = lines[row];
  if (row < lines.length - 1 && content.endsWith("\r")) {
    content = content.slice(0, -1);
  }
  if (line > lines.length) {
    const position = { line: row, character: content.length };
    return { start: position, end: position };
  }
  content = content.replace(/[ \t]+$/, "");
  const target = column - 1;
  let expandedColumn = 0;
  let offset = 0;
  for (const character of content) {
    const width = character === "\t" ? 8 - expandedColumn % 8 : 1;
    if (target < expandedColumn + width) {
      return {
        start: { line: row, character: offset },
        end: { line: row, character: offset + character.length },
      };
    }
    expandedColumn += width;
    offset += character.length;
  }
  return {
    start: { line: row, character: offset },
    end: { line: row, character: offset },
  };
}
