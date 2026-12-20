import { Channel, invoke } from "@tauri-apps/api/core";
import type { CompileResult, Diagnostic, DocumentStats, SpeakerNote } from "#lib/ts/api";
import { sizesFromPoints } from "#lib/ts/preview-pages";
import { onVisiblePagesChange, visiblePages } from "./viewport";

type Pages = Record<string, string>;

type LiveMessage =
  | { type: "cached"; pages: string[]; stats: DocumentStats }
  | { type: "update"; seq: number; hashes: string[]; sizes: [number, number][]; pages: Pages; stats: DocumentStats; diagnostics: Diagnostic[] }
  | { type: "more"; pages: Pages }
  | { type: "notes"; seq: number; notes: (SpeakerNote | null)[] | null }
  | { type: "failed"; seq: number; diagnostics: Diagnostic[] };

interface LiveEvents {
  onresult: (result: CompileResult, seq: number) => void;
  onpages: (result: CompileResult) => void;
  onfailed: (diagnostics: Diagnostic[], seq: number) => void;
}

export interface LiveInput {
  entrypoint?: string;
  overrides?: Record<string, string>;
}

const VIEW_DELAY_MS = 60;

export class LivePreview {
  private held = new Map<string, string>();
  private hashes: string[] = [];
  private result: CompileResult = { pages: [], stats: { pages: 0, words: 0, characters: 0 }, diagnostics: [] };
  private lastSeq = 0;
  private closed = false;
  private waiting: { seq: number; resolve: () => void }[] = [];
  private opened: Promise<void>;
  private stopWatchingView: () => void;
  private viewTimer: ReturnType<typeof setTimeout> | undefined;
  private wantsWhole = false;

  constructor(
    path: string,
    private events: LiveEvents,
  ) {
    const channel = new Channel<LiveMessage>();
    channel.onmessage = (message) => this.receive(message);
    this.opened = invoke<void>("live_open", { path, channel });
    this.opened.catch(() => {});
    this.stopWatchingView = onVisiblePagesChange(() => this.viewSoon());
  }

  compile(input: LiveInput): { seq: number; finished: Promise<void> } {
    const seq = ++this.lastSeq;
    return { seq, finished: this.send(seq, input) };
  }

  isLatest(seq: number) {
    return seq === this.lastSeq;
  }

  wantWhole(whole: boolean) {
    this.wantsWhole = whole;
    this.sendView();
  }

  get isComplete() {
    return this.hashes.length > 0 && this.hashes.every((hash) => this.held.has(hash));
  }

  private viewSoon() {
    clearTimeout(this.viewTimer);
    this.viewTimer = setTimeout(() => this.sendView(), VIEW_DELAY_MS);
  }

  private async sendView() {
    clearTimeout(this.viewTimer);
    await this.opened;
    if (!this.closed) invoke("live_view", { visible: visiblePages(), whole: this.wantsWhole }).catch(() => {});
  }

  detach() {
    this.closed = true;
    this.stopWatchingView();
    clearTimeout(this.viewTimer);
    this.answer(this.lastSeq);
  }

  close() {
    this.detach();
    invoke("live_close").catch(() => {});
  }

  private async send(seq: number, input: LiveInput) {
    await this.opened;
    if (this.closed) return;
    const answered = new Promise<void>((resolve) => this.waiting.push({ seq, resolve }));
    await invoke("live_compile", { request: { seq, visible: visiblePages(), ...input } });
    await answered;
  }

  private answer(seq: number) {
    this.waiting.filter((entry) => entry.seq <= seq).forEach((entry) => entry.resolve());
    this.waiting = this.waiting.filter((entry) => entry.seq > seq);
  }

  private receive(message: LiveMessage) {
    if (this.closed) return;
    if (message.type === "cached") {
      this.result = { ...this.result, pages: message.pages, stats: message.stats };
      this.events.onresult(this.result, 0);
      return;
    }
    if (message.type === "failed") {
      this.events.onfailed(message.diagnostics, message.seq);
      this.answer(message.seq);
      return;
    }
    if (message.type === "more") {
      this.assemble(message.pages);
      this.events.onpages(this.result);
      return;
    }
    if (message.type === "update") {
      this.hashes = message.hashes;
      this.result = { ...this.result, sizes: sizesFromPoints(message.sizes), stats: message.stats, diagnostics: message.diagnostics };
      this.assemble(message.pages);
    } else {
      this.result = { ...this.result, notes: message.notes ?? undefined };
    }
    this.events.onresult(this.result, message.seq);
    this.answer(message.seq);
  }

  private assemble(received: Pages) {
    for (const [hash, svg] of Object.entries(received)) this.held.set(hash, svg);
    const previous = this.result.pages;
    const pages = this.hashes.map((hash, index) => this.held.get(hash) ?? previous[index] ?? "");
    const current = new Set(this.hashes);
    for (const hash of this.held.keys()) {
      if (!current.has(hash)) this.held.delete(hash);
    }
    this.result = { ...this.result, pages };
  }
}
