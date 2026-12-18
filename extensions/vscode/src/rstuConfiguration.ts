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

export function readRstuProcessConfig(settings: WorkspaceConfiguration): RstuProcessConfig {
  return {
    executablePath: settings.get(
      "executablePath",
      DEFAULT_RSTU_PROCESS_CONFIG.executablePath,
    ),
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
