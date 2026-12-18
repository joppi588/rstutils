import { spawn } from "node:child_process";
import { parseResponse, ParserDiagnostic } from "./diagnosticBridge";

export interface RstuCheck {
  result: Promise<ParserDiagnostic[]>;
  cancel(): void;
}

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

export function runRstuCheck(
  text: string,
  config: RstuProcessConfig = DEFAULT_RSTU_PROCESS_CONFIG,
): RstuCheck {
  if (typeof config.executablePath !== "string" || config.executablePath.length === 0 ||
    !Number.isSafeInteger(config.maxStdoutLength) || config.maxStdoutLength < 0 ||
    !Number.isSafeInteger(config.maxStderrLength) || config.maxStderrLength < 0 ||
    !Number.isSafeInteger(config.timeoutMs) || config.timeoutMs <= 0) {
    throw new Error("Invalid rstu process configuration");
  }
  const child = spawn(config.executablePath, ["check", "-", "--output", "json"], {
    shell: false,
    stdio: ["pipe", "pipe", "pipe"],
  });
  const result = new Promise<ParserDiagnostic[]>((resolve, reject) => {
    let stdout = "";
    let stderr = "";
    let failure: Error | undefined;
    let stdoutLength = 0;
    let stderrLength = 0;
    const timeout = setTimeout(() => {
      failure ??= new Error(`rstu check timed out after ${config.timeoutMs} ms`);
      child.kill();
    }, config.timeoutMs);
    child.stdout.setEncoding("utf8");
    child.stderr.setEncoding("utf8");
    child.stdout.on("data", (chunk: string) => {
      stdout += chunk;
      stdoutLength += Buffer.byteLength(chunk, "utf8");
      if (stdoutLength > config.maxStdoutLength && !failure) {
        failure = new Error(`rstu output exceeded ${config.maxStdoutLength} bytes`);
        child.kill();
      }
    });
    child.stderr.on("data", (chunk: string) => {
      stderr += chunk;
      stderrLength += Buffer.byteLength(chunk, "utf8");
      if (stderrLength > config.maxStderrLength && !failure) {
        failure = new Error(`rstu error output exceeded ${config.maxStderrLength} bytes`);
        child.kill();
      }
    });
    child.on("error", (error) => { failure = error; });
    child.stdin.on("error", (error) => { failure ??= error; });
    child.on("close", (code, signal) => {
      clearTimeout(timeout);
      if (failure) {
        reject(failure);
      } else if (code !== 0 && code !== 1) {
        reject(new Error(stderr.trim() || `rstu exited with ${signal ?? code}`));
      } else {
        try {
          resolve(parseResponse(stdout, code));
        } catch (error) {
          reject(error);
        }
      }
    });
    child.stdin.end(text, "utf8");
  });
  return { result, cancel: () => { child.kill(); } };
}
