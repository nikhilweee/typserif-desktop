import { app, setError, setStatus } from "../state.svelte";
import { trackUnsavedWork } from "../unsaved-work";
import { pickFiles } from "../import";
import { reviewRequest } from "../review/client";
import { cloudShapeLibrary, saveCloudDrawingImages } from "./cloud";
import type { SceneElement } from "./elements";
import { createDrawingEntry, localShapeLibrary, readLocalDrawing, readSceneFile, saveLocalDrawing } from "./local";
import type { OpenDrawing } from "./open.svelte";
import { imageFileName, sceneVersion, type DrawingExporter, type Scene, type ShapeLibrary } from "./scene";
import { DrawingSession, PNG_ENABLED_KEY } from "./session";
import { templateShapes } from "./templates";

const LOCAL_SAVE_DELAY_MS = 1500;
const CLOUD_SAVE_DELAY_MS = 4000;
const FIRST_SAVE_DELAY_MS = 1500;
const TEMPLATE_DELAY_MS = 300;

export class DrawingController {
  title = $state("");
  canEdit = $state(true);
  keepPng = $state(false);
  saving = $state(false);
  readonly session: DrawingSession | null = null;
  readonly initialScene: Promise<Scene>;
  readonly library: Promise<ShapeLibrary>;
  private exporter: DrawingExporter | null = null;
  private saveTimer: ReturnType<typeof setTimeout> | undefined;
  private pending = false;
  private lastVersion: number | null = null;
  private stopListening: (() => void) | null = null;
  private closed = false;
  private missingImages = false;
  private readonly stopTracking = trackUnsavedWork(() => this.finishSaving());

  constructor(
    private readonly drawing: OpenDrawing,
    private readonly template: string | null,
  ) {
    if (drawing.kind === "local") {
      this.title = drawing.name;
      this.initialScene = readLocalDrawing(drawing.path).then((loaded) => {
        this.keepPng = loaded.keepPng;
        this.missingImages = !loaded.hasImages;
        return loaded.scene;
      });
      this.library = localShapeLibrary();
      return;
    }

    this.title = drawing.title;
    this.canEdit = drawing.role === "owner" || drawing.role === "editor";
    const settings = app.settings;
    if (!settings?.device_token || !app.account) {
      this.initialScene = Promise.reject(new Error("Sign in to open cloud drawings"));
      this.library = Promise.resolve({ items: [], save: () => {} });
      return;
    }
    const session = new DrawingSession(settings.server_url, settings.device_token, drawing.id, app.account);
    this.session = session;
    this.initialScene = session.firstScene();
    this.library = cloudShapeLibrary(drawing.id);
    this.stopListening = session.onLocalChange(() => this.scheduleSave());
    session.onSynced(() => (this.keepPng = session.meta.get(PNG_ENABLED_KEY) === true));
    reviewRequest("PUT", `/recent/document/${encodeURIComponent(drawing.id)}`).catch(() => {});
  }

  get imageName() {
    return imageFileName(this.title, "svg");
  }

  get isCloud() {
    return this.drawing.kind === "cloud";
  }

  ready(exporter: DrawingExporter) {
    this.exporter = exporter;
    if (!this.canEdit) return;
    if (this.template) {
      setTimeout(() => {
        if (exporter.isEmpty()) exporter.importShapes(templateShapes(this.template ?? ""));
      }, TEMPLATE_DELAY_MS);
    }
    if (this.isCloud || this.missingImages) setTimeout(() => this.saveNow(), FIRST_SAVE_DELAY_MS);
  }

  changed(elements: readonly SceneElement[]) {
    const version = sceneVersion(elements);
    if (this.lastVersion === null) {
      this.lastVersion = version;
      return;
    }
    if (version === this.lastVersion) return;
    this.lastVersion = version;
    this.scheduleSave();
  }

  private scheduleSave() {
    this.pending = true;
    clearTimeout(this.saveTimer);
    this.saveTimer = setTimeout(() => this.saveNow(), this.isCloud ? CLOUD_SAVE_DELAY_MS : LOCAL_SAVE_DELAY_MS);
  }

  async saveNow() {
    clearTimeout(this.saveTimer);
    if (!this.exporter || !this.canEdit) return;
    this.pending = false;
    this.saving = true;
    try {
      if (this.drawing.kind === "local") await saveLocalDrawing(this.drawing.path, this.exporter, this.keepPng);
      else await saveCloudDrawingImages(this.drawing.id, this.exporter, this.keepPng);
    } catch (error) {
      this.pending = true;
      setError(error);
    } finally {
      this.saving = false;
    }
  }

  private async finishSaving() {
    if (!this.pending && !this.saving) return;
    await this.saveNow();
    if (this.pending) throw new Error("The open drawing could not be saved, so the update was not installed.");
  }

  toggleKeepPng() {
    this.keepPng = !this.keepPng;
    this.session?.meta.set(PNG_ENABLED_KEY, this.keepPng);
    this.saveNow();
  }

  async importFile() {
    const [source] = await pickFiles("drawings");
    if (!source || !this.exporter) return;
    try {
      this.exporter.importScene(await readSceneFile(source));
    } catch (error) {
      setError(error);
    }
  }

  async saveCopyToWorkspace() {
    if (!this.exporter) return;
    try {
      const path = await createDrawingEntry(app.currentDir, this.title);
      await saveLocalDrawing(path, this.exporter, this.keepPng);
      setStatus(`Saved a copy of '${this.title}' to this device`);
    } catch (error) {
      setError(error);
    }
  }

  async close() {
    if (this.closed) return;
    this.closed = true;
    this.stopTracking();
    this.stopListening?.();
    if (this.pending) await this.saveNow();
    this.session?.destroy();
  }
}
