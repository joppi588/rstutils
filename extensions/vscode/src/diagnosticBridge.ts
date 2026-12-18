export interface ParserPosition {
  line: number;
  column: number;
}

export interface ParserDiagnostic {
  severity: "warning" | "error";
  code: string;
  message: string;
  posStart: ParserPosition;
  posEnd: ParserPosition;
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
    const positionIsValid = (position: unknown): position is ParserPosition =>
      typeof position === "object" && position !== null &&
      "line" in position && "column" in position &&
      typeof position.line === "number" &&
      Number.isSafeInteger(position.line) && position.line >= 0 &&
      typeof position.column === "number" &&
      Number.isSafeInteger(position.column) && position.column >= 1;
    if (typeof item !== "object" || item === null ||
      (item.severity !== "error" && item.severity !== "warning") ||
      typeof item.code !== "string" || item.code.length === 0 ||
      typeof item.message !== "string" ||
      !positionIsValid(item.pos_start) || !positionIsValid(item.pos_end)) {
      throw new Error(
        `Invalid rstu JSON response: malformed diagnostic: ${JSON.stringify(item)}`,
      );
    }
    diagnostics.push({
      severity: item.severity,
      code: item.code,
      message: item.message,
      posStart: item.pos_start,
      posEnd: item.pos_end,
    });
  }
  if ((exitCode === 1) !== diagnostics.some((diagnostic) => diagnostic.severity === "error")) {
    throw new Error("Invalid rstu JSON response: exit status does not match diagnostics");
  }
  return diagnostics;
}

export function sourceRange(
  text: string,
  posStart: ParserPosition,
  posEnd: ParserPosition,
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
    start: positionAt(posStart.line, posStart.column, false),
    end: positionAt(posEnd.line, posEnd.column, true),
  };
}
