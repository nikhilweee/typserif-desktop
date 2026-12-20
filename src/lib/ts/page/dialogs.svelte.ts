import { setError } from "#lib/ts/state.svelte";
import type { BrowseEntry, CloudFile, CloudFolder } from "#lib/ts/api";
import type { DocumentLanguage } from "#lib/ts/document-language";

export type Dialog =
  | { kind: "none" }
  | { kind: "new-project" }
  | { kind: "install-local-package"; entry: BrowseEntry }
  | { kind: "git"; path: string }
  | { kind: "import-git" }
  | { kind: "new-folder" }
  | { kind: "new-document" }
  | { kind: "new-drawing"; cloud: boolean }
  | { kind: "import-document" }
  | { kind: "rename-entry"; entry: BrowseEntry }
  | { kind: "delete-entry"; entry: BrowseEntry }
  | { kind: "link-entry"; entry: BrowseEntry }
  | { kind: "save-document-to-cloud"; entry: BrowseEntry }
  | { kind: "new-cloud-project" }
  | { kind: "new-cloud-document" }
  | { kind: "new-cloud-folder" }
  | { kind: "rename-cloud-folder"; folder: CloudFolder }
  | { kind: "delete-cloud-folder"; folder: CloudFolder }
  | { kind: "delete-cloud-project"; id: string }
  | { kind: "delete-cloud-document"; id: string }
  | { kind: "publish-cloud-project"; id: string; name: string }
  | { kind: "delete-cloud-file"; id: string }
  | { kind: "rename-cloud-file"; file: CloudFile }
  | { kind: "clone-cloud-project"; id: string; name: string }
  | { kind: "new-file"; parent: string }
  | { kind: "new-subfolder"; parent: string }
  | { kind: "rename-file"; path: string }
  | { kind: "delete-file"; paths: string[] }
  | { kind: "login" }
  | { kind: "settings"; section?: "citations" | "hotkeys" | "system" }
  | { kind: "go-to-file" }
  | { kind: "find-in-files" }
  | { kind: "shortcuts" }
  | { kind: "citations" }
  | { kind: "assets" }
  | { kind: "page-settings" }
  | { kind: "conflicts" };

class Dialogs {
  current = $state<Dialog>({ kind: "none" });
  createLanguage = $state<DocumentLanguage>("typst");
  viewer = $state<{ paths: string[]; index: number } | null>(null);
}

export const dialogs = new Dialogs();

export function close() {
  dialogs.current = { kind: "none" };
}

export async function guard(action: () => Promise<void>) {
  try {
    await action();
    close();
  } catch (error) {
    setError(error);
  }
}
