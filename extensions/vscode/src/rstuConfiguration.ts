import { existsSync } from "node:fs";
import { join } from "node:path";
import type { WorkspaceConfiguration } from "vscode";

export interface RstuProcessConfig {
  executablePath: string;
  maxStdoutLength: number;
  maxStderrLength: number;
  timeoutMs: number;
}

export const DEFAULT_RSTU_PROCESS_CONFIG: RstuProcessConfig = {
  executablePath: "rstu",
  maxStdoutLength: 8 * 1024 * 1024,
  maxStderrLength: 1024 * 1024,
  timeoutMs: 10_000,
};

function bundledExecutable(extensionPath: string | undefined): string | undefined {
  if (!extensionPath) return undefined;
  const bundled = join(extensionPath, "bin", "rstu");
  return existsSync(bundled) ? bundled : undefined;
}

export function readRstuProcessConfig(
  settings: WorkspaceConfiguration,
  extensionPath?: string,
): RstuProcessConfig {
  return {
    executablePath: settings.get("executablePath", "") ||
      (bundledExecutable(extensionPath) ?? DEFAULT_RSTU_PROCESS_CONFIG.executablePath),
    maxStdoutLength: settings.get(
      "maxStdoutLength",
      DEFAULT_RSTU_PROCESS_CONFIG.maxStdoutLength,
    ),
    maxStderrLength: settings.get(
      "maxStderrLength",
      DEFAULT_RSTU_PROCESS_CONFIG.maxStderrLength,
    ),
    timeoutMs: settings.get(
      "timeoutMs",
      DEFAULT_RSTU_PROCESS_CONFIG.timeoutMs,
    ),
  };
}
