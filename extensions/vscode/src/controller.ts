import { RstuCheck } from "./rstuProcess";
import { ParserDiagnostic } from "./diagnosticBridge";

export interface DocumentSnapshot {
  uri: string;
  version: number;
  text: string;
}

export interface CheckHost {
  start(text: string): RstuCheck;
  publish(document: DocumentSnapshot, diagnostics: ParserDiagnostic[]): void;
  clear(): void;
  error(error: unknown): void;
  recovered(): void;
}

export class Controller {
  private active: DocumentSnapshot | undefined;
  private timer: ReturnType<typeof setTimeout> | undefined;
  private running: RstuCheck | undefined;
  private generation = 0;

  constructor(private readonly host: CheckHost) {}

  activate(document: DocumentSnapshot | undefined): void {
    this.invalidate();
    this.active = document;
    this.host.clear();
    if (document) {
      this.check(document);
    }
  }

  change(document: DocumentSnapshot): void {
    if (!this.active || this.active.uri !== document.uri) {
      return;
    }
    this.invalidate();
    this.active = document;
    this.host.clear();
    this.timer = setTimeout(() => {
      this.timer = undefined;
      this.check(document);
    }, 300);
  }

  dispose(): void {
    this.invalidate();
    this.active = undefined;
    this.host.clear();
  }

  private invalidate(): void {
    this.generation++;
    if (this.timer !== undefined) {
      clearTimeout(this.timer);
      this.timer = undefined;
    }
    this.running?.cancel();
    this.running = undefined;
  }

  private check(document: DocumentSnapshot): void {
    const generation = this.generation;
    try {
      const running = this.host.start(document.text);
      this.running = running;
      void running.result.then((diagnostics) => {
        if (generation !== this.generation) return;
        this.running = undefined;
        this.host.recovered();
        this.host.publish(document, diagnostics);
      }, (error: unknown) => {
        if (generation !== this.generation) return;
        this.running = undefined;
        this.host.clear();
        this.host.error(error);
      });
    } catch (error) {
      if (generation === this.generation) {
        this.host.clear();
        this.host.error(error);
      }
    }
  }
}
