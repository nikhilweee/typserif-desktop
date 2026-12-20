import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export type AppMenuAction =
  | "settings"
  | "check-for-updates"
  | "save"
  | "export-pdf"
  | "go-to-file"
  | "find-in-files"
  | "toggle-sidebar"
  | "show-shortcuts";

export function onAppMenu(handlers: Record<AppMenuAction, () => void>) {
  return listen<string>("app-menu://action", (event) => {
    const handler = handlers[event.payload as AppMenuAction];
    handler?.();
  });
}

export function onOpenedFiles(open: (path: string) => void) {
  async function openWaiting() {
    const paths = await invoke<string[]>("take_opened_files").catch(() => [] as string[]);
    const latest = paths.at(-1);
    if (latest) open(latest);
  }
  openWaiting();
  return listen("opened-files://requested", openWaiting);
}
