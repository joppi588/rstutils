import { spawn } from "node:child_process";
import { parseResponse, ParserDiagnostic } from "./diagnosticBridge";

export interface RstuCheck {
  result: Promise<ParserDiagnostic[]>;
  cancel(): void;
}

export function runRstuCheck(executable: string, text: string): RstuCheck {
  const child = spawn(executable, ["check", "-", "--output", "json"], {
    shell: false,
    stdio: ["pipe", "pipe", "pipe"],
  });
  const result = new Promise<ParserDiagnostic[]>((resolve, reject) => {
    let stdout = "";
    let stderr = "";
    let failure: Error | undefined;
    child.stdout.setEncoding("utf8");
    child.stderr.setEncoding("utf8");
    child.stdout.on("data", (chunk: string) => {
      stdout += chunk;
      if (stdout.length > 8 * 1024 * 1024) {
        failure = new Error("rstu output exceeded 8 MiB");
        child.kill();
      }
    });
    child.stderr.on("data", (chunk: string) => {
      stderr += chunk;
      if (stderr.length > 1024 * 1024) {
        failure = new Error("rstu error output exceeded 1 MiB");
        child.kill();
      }
    });
    child.on("error", (error) => { failure = error; });
    child.stdin.on("error", (error) => { failure ??= error; });
    child.on("close", (code, signal) => {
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
