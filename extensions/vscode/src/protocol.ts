export interface ParserDiagnostic {
  severity: "warning" | "error";
  code: string;
  message: string;
  start_line: number;
  start_column: number;
  end_line: number;
  end_column: number;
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
      !Number.isSafeInteger(item.start_line) || item.start_line < 0 ||
      !Number.isSafeInteger(item.start_column) || item.start_column < 1 ||
      !Number.isSafeInteger(item.end_line) || item.end_line < 0 ||
      !Number.isSafeInteger(item.end_column) || item.end_column < 1) {
      throw new Error("Invalid rstu JSON response: malformed diagnostic");
    }
    diagnostics.push({
      severity: item.severity,
      code: item.code,
      message: item.message,
      start_line: item.start_line,
      start_column: item.start_column,
      end_line: item.end_line,
      end_column: item.end_column,
    });
  }
  if ((exitCode === 1) !== diagnostics.some((diagnostic) => diagnostic.severity === "error")) {
    throw new Error("Invalid rstu JSON response: exit status does not match diagnostics");
  }
  return diagnostics;
}

export function sourceRange(
  text: string,
  startLine: number,
  startColumn: number,
  endLine: number,
  endColumn: number,
): SourceRange {
  const lines = text.split("\n");
  const positionAt = (line: number, column: number, isEnd: boolean) => {
    const row = Math.min(Math.max(line - 1, 0), lines.length - 1);
    let content = lines[row];
    if (row < lines.length - 1 && content.endsWith("\r")) {
      content = content.slice(0, -1);
    }
    content = content.replace(/[ \t]+$/, "");
    if (line > lines.length) {
      return { line: row, character: content.length };
    }
    const target = column - 1;
    let expandedColumn = 0;
    let offset = 0;
    for (const character of content) {
      const width = character === "\t" ? 8 - expandedColumn % 8 : 1;
      if (target <= expandedColumn) {
        break;
      }
      if (target < expandedColumn + width) {
        if (isEnd) offset += character.length;
        break;
      }
      expandedColumn += width;
      offset += character.length;
    }
    return { line: row, character: offset };
  };
  return {
    start: positionAt(startLine, startColumn, false),
    end: positionAt(endLine, endColumn, true),
  };
}
