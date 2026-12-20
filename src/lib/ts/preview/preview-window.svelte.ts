import { TauriEvent, emit, listen, type UnlistenFn } from "@tauri-apps/api/event";
import { WebviewWindow } from "@tauri-apps/api/webviewWindow";
import type { Diagnostic, DocumentStats, PagePoint, PageSize } from "#lib/ts/api";

export type PreviewJump = PagePoint & { seq: number };

export type EditorMessage =
  | { type: "pages"; count: number; changed: Record<number, string>; sizes: (PageSize | null)[]; stats: DocumentStats }
  | { type: "status"; diagnostics: Diagnostic[]; compiling: boolean }
  | { type: "jump"; jump: PreviewJump };

export type PreviewWindowMessage =
  | { type: "hello" }
  | { type: "click"; point: PagePoint }
  | { type: "error"; error: Diagnostic }
  | { type: "visible"; pages: number[] };

const WINDOW_LABEL = "preview";
const EDITOR_EVENT = "preview-window-editor";
const PREVIEW_EVENT = "preview-window-preview";

export const previewWindow = $state({ open: false });

export function sendToPreviewWindow(message: EditorMessage) {
  emit(EDITOR_EVENT, message).catch(() => {});
}

export function sendToEditor(message: PreviewWindowMessage) {
  emit(PREVIEW_EVENT, message).catch(() => {});
}

export function listenToEditor(handler: (message: EditorMessage) => void): Promise<UnlistenFn> {
  return listen<EditorMessage>(EDITOR_EVENT, ({ payload }) => handler(payload));
}

export function listenToPreviewWindow(handler: (message: PreviewWindowMessage) => void): Promise<UnlistenFn> {
  return listen<PreviewWindowMessage>(PREVIEW_EVENT, ({ payload }) => handler(payload));
}

export async function openPreviewWindow(title: string, onclosed: () => void) {
  const existing = await WebviewWindow.getByLabel(WINDOW_LABEL);
  const opened = existing ?? new WebviewWindow(WINDOW_LABEL, { url: "/preview", title, width: 900, height: 1000 });
  if (existing) await existing.setFocus();
  opened.once("tauri://error", onclosed);
  return opened.once(TauriEvent.WINDOW_DESTROYED, onclosed);
}

export async function closePreviewWindow() {
  const existing = await WebviewWindow.getByLabel(WINDOW_LABEL);
  await existing?.close();
}
