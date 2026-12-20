import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { app, saveActiveFile } from "./state.svelte";
import { saveTrackedWork } from "./unsaved-work";

export interface AvailableUpdate {
  version: string;
  page: string;
  can_install: boolean;
}

type UpdateStep = "idle" | "checking" | "downloading" | "installing";

const FIRST_CHECK_DELAY_MS = 10_000;
const CHECK_INTERVAL_MS = 6 * 60 * 60 * 1000;
const SKIPPED_VERSION_KEY = "skipped-update-version";

export const automaticUpdateChecks = () => invoke<boolean>("automatic_update_checks");
export const setAutomaticUpdateChecks = (enabled: boolean) => invoke<void>("set_automatic_update_checks", { enabled });

class Updates {
  available = $state<AvailableUpdate | null>(null);
  step = $state<UpdateStep>("idle");
  percent = $state(0);
  problem = $state("");
  upToDate = $state(false);
  private skippedVersion = $state(localStorage.getItem(SKIPPED_VERSION_KEY));

  get busy() {
    return this.step !== "idle";
  }

  get showsNotice() {
    return this.available !== null && this.available.version !== this.skippedVersion;
  }

  async check() {
    if (this.busy) return;
    this.step = "checking";
    this.problem = "";
    this.upToDate = false;
    try {
      this.available = await invoke<AvailableUpdate | null>("check_for_update");
      this.upToDate = this.available === null;
    } catch (error) {
      this.problem = String(error);
    } finally {
      this.step = "idle";
    }
  }

  async checkQuietly() {
    if (this.busy || !(await automaticUpdateChecks().catch(() => false))) return;
    await this.check();
    this.problem = "";
  }

  async restartAndUpdate() {
    if (this.busy || !this.available) return;
    this.problem = "";
    this.percent = 0;
    this.step = "downloading";
    try {
      await invoke("download_update");
      this.step = "installing";
      await saveOpenWork();
      await invoke("install_update");
    } catch (error) {
      this.problem = error instanceof Error ? error.message : String(error);
      this.step = "idle";
    }
  }

  later() {
    this.skippedVersion = this.available?.version ?? null;
    if (this.skippedVersion) localStorage.setItem(SKIPPED_VERSION_KEY, this.skippedVersion);
  }
}

export const updates = new Updates();

async function saveOpenWork() {
  if (app.dirty) await saveActiveFile();
  if (app.dirty) throw new Error("The open file could not be saved, so the update was not installed. Save it and try again.");
  await saveTrackedWork();
}

export function startUpdateChecks() {
  const firstCheck = setTimeout(() => updates.checkQuietly(), FIRST_CHECK_DELAY_MS);
  const repeatedChecks = setInterval(() => updates.checkQuietly(), CHECK_INTERVAL_MS);
  const progress = listen<number>("update://progress", (event) => (updates.percent = event.payload));
  return () => {
    clearTimeout(firstCheck);
    clearInterval(repeatedChecks);
    progress.then((unlisten) => unlisten());
  };
}
