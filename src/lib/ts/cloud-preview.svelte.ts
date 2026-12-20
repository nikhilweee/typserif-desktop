import type { CompileResult, Diagnostic, DocumentStats } from "./api";
import { sizesFromPoints } from "./preview-pages";
import { wsUrl } from "./yjs-client";

type Pages = Record<string, string>;
type ServerDiagnostic = { message: string; severity: string; file?: string; hints?: string[] };

type ServerMessage =
  | { type: "update"; version: number; hashes?: (string | null)[]; sizes?: ([number, number] | null)[]; pages: Pages; stats?: DocumentStats; errors: ServerDiagnostic[] }
  | { type: "more"; version: number; hashes?: Record<number, string>; pages: Pages }
  | { type: "other" };

const RETRY_MIN_MS = 1000;
const RETRY_MAX_MS = 30000;
const MAX_REFUSED = 4;

function toDiagnostic(error: ServerDiagnostic): Diagnostic {
  return { message: error.message, severity: error.severity, file: error.file ?? null, line: null, column: null, offset: null, excerpt: null, hints: error.hints ?? [] };
}

export class CloudPreview {
  compiled = $state.raw<CompileResult | null>(null);
  diagnostics = $state.raw<Diagnostic[]>([]);
  connected = $state(false);
  refused = $state(false);

  private held = new Map<string, string>();
  private hashes: (string | null)[] = [];
  private sizes: CompileResult["sizes"] = [];
  private visible: number[] = [];
  private version = 0;
  private socket: WebSocket | null = null;
  private retryTimer: ReturnType<typeof setTimeout> | undefined;
  private retryDelay = RETRY_MIN_MS;
  private refusedCount = 0;
  private closed = false;

  constructor(
    private serverUrl: string,
    private deviceToken: string,
    private kind: "document" | "project",
    private id: string,
  ) {
    this.connect();
  }

  lookAt(pages: number[]) {
    this.visible = pages;
    this.sendVisible();
  }

  private sendVisible() {
    if (this.visible.length === 0 || this.socket?.readyState !== WebSocket.OPEN) return;
    this.socket.send(JSON.stringify({ type: "viewport", pages: this.visible }));
  }

  close() {
    this.closed = true;
    clearTimeout(this.retryTimer);
    this.socket?.close(1000);
  }

  private connect() {
    const path = `/yjs/preview/${this.kind}/${encodeURIComponent(this.id)}`;
    const socket = new WebSocket(`${wsUrl(this.serverUrl)}${path}?partial=1&token=${encodeURIComponent(this.deviceToken)}`);
    let opened = false;
    this.socket = socket;
    socket.onopen = () => {
      opened = true;
      this.connected = true;
      this.refusedCount = 0;
      this.retryDelay = RETRY_MIN_MS;
      if (this.held.size > 0) socket.send(JSON.stringify({ type: "known", hashes: [...this.held.keys()] }));
      this.sendVisible();
    };
    socket.onmessage = (event) => this.receive(String(event.data));
    socket.onclose = () => {
      this.connected = false;
      if (this.closed) return;
      if (!opened) this.refusedCount += 1;
      if (this.refusedCount >= MAX_REFUSED) {
        this.refused = true;
        this.compiled = null;
        return;
      }
      this.retryTimer = setTimeout(() => this.connect(), this.retryDelay);
      this.retryDelay = Math.min(this.retryDelay * 2, RETRY_MAX_MS);
    };
  }

  private receive(data: string) {
    const message: ServerMessage = JSON.parse(data);
    if (message.type === "update") {
      this.version = message.version;
      this.diagnostics = message.errors.map(toDiagnostic);
      if (message.hashes) this.hashes = message.hashes;
      if (message.sizes) this.sizes = sizesFromPoints(message.sizes);
      this.show(message.pages, message.stats);
    } else if (message.type === "more" && message.version === this.version) {
      const { hashes = {}, pages } = message;
      this.hashes = this.hashes.map((hash, index) => hashes[index] ?? hash);
      this.show(pages);
    }
  }

  private show(received: Pages, stats = this.compiled?.stats) {
    for (const [hash, svg] of Object.entries(received)) this.held.set(hash, svg);
    const previous = this.compiled?.pages ?? [];
    const pages = this.hashes.map((hash, index) => (hash ? this.held.get(hash) : undefined) ?? previous[index] ?? "");
    const current = new Set(this.hashes);
    for (const hash of this.held.keys()) {
      if (!current.has(hash)) this.held.delete(hash);
    }
    this.compiled = { pages, sizes: this.sizes, stats: stats ?? { pages: pages.length, words: 0, characters: 0 }, diagnostics: this.diagnostics };
  }
}
