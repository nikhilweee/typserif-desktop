import { rememberWritten, takeOutsideEdit } from "./outside-edits";
import { accentSoft, readableTextOn } from "./colors";
import { recordOpenedTarget } from "./recent";
import {
  CUSTOM_THEME_NAME,
  fetchCustomThemes,
  isCustomTheme,
  showCustomColors,
  storeCustomThemes,
  storedCustomThemes,
  type CustomTheme,
} from "./custom-themes";
import * as api from "./api";
import {
  closeLiveSession,
  initWsSync,
  openLiveSession,
  restartAutoSync,
  syncAfterSave,
  syncBeforeOpening,
} from "./cloud-sync";
import { clearCloudSpaces, refreshCloudSpaces } from "./cloud-spaces";
import { library } from "./library.svelte";
import { listCloudDrawings } from "./drawing/cloud";
import { editorTabs } from "./editor/tabs.svelte";
import type { CollabSession } from "./yjs-client";
import { LivePreview } from "./preview/live-preview";
import { recordSentInput, recordShownResult, resetPreviewSync } from "./preview-sync.svelte";
import type {
  Account,
  BrowseEntry,
  CloudDocument,
  CloudFile,
  CloudFolder,
  CompileResult,
  Conflict,
  Diagnostic,
  DocumentLink,
  LinkedDocument,
  LinkedProject,
  ProjectSummary,
  Settings,
  TargetInfo,
} from "./api";

export type Scope = "local" | "cloud" | "packages" | "templates" | "trash" | "references" | "fonts";
export type View = "files" | "editor" | "drawing";
export type LspStatus = "off" | "starting" | "on" | "unavailable";
export type ThemePreference = "light" | "dark" | "system";
export type TextScale = "small" | "default" | "large" | "xlarge";
export type ContrastLevel = "normal" | "high";
export type ColorTheme = string;

const DEFAULT_COLOR_THEME = "catppuccin";

export const colorThemes: { id: ColorTheme; label: string; accent: string; icon: string }[] = [
  { id: "cerberus", label: "Cerberus", accent: "#4f46e5", icon: "mdi:dog" },
  { id: "catppuccin", label: "Catppuccin", accent: "#1e66f5", icon: "mdi:cat" },
  { id: "archlinux", label: "Arch Linux", accent: "#0a6ea8", icon: "mdi:penguin" },
  { id: "sandstone", label: "Sandstone", accent: "#7a6a52", icon: "mdi:terrain" },
];

interface AppState {
  view: View;
  scope: Scope;
  settings: Settings | null;
  account: Account | null;
  serverFeatures: string[];
  mirrorFolder: string | null;

  currentDir: string;
  entries: BrowseEntry[];
  shortcuts: api.Shortcut[];
  cloudProjects: ProjectSummary[];
  cloudSpaces: api.CloudSpace[];
  cloudSpace: string | null;
  cloudFolder: string | null | "shared";
  cloudFolders: CloudFolder[];
  cloudFolderTree: CloudFolder[];
  cloudDocuments: CloudDocument[];
  cloudDrawings: CloudDocument[];
  cloudFiles: CloudFile[];
  cloudLoading: boolean;
  cloudOffline: boolean;
  wsStatus: string;
  linkedDocuments: LinkedDocument[];
  linkedProjects: LinkedProject[];
  documentLink: DocumentLink | null;

  target: TargetInfo | null;
  activePath: string | null;
  editorContent: string;
  dirty: boolean;
  compiled: CompileResult | null;
  diagnostics: Diagnostic[];
  compiling: boolean;
  lspStatus: LspStatus;

  download: DownloadProgress | null;
  syncing: boolean;
  conflicts: Conflict[];
  collab: CollabSession | null;
  collabIntent: boolean;
  collabStatus: "connecting" | "connected" | "offline" | null;
  collabConflict: Conflict | null;
  status: string;
  error: string;
  theme: "light" | "dark";
  themePreference: ThemePreference;
  colorTheme: ColorTheme;
  customThemes: CustomTheme[];
  accent: string | null;
  textScale: TextScale;
  reduceMotion: boolean;
  contrast: ContrastLevel;
}

export const app = $state<AppState>({
  view: "files",
  scope: "local",
  settings: null,
  account: null,
  serverFeatures: [],
  mirrorFolder: null,

  currentDir: "",
  entries: [],
  shortcuts: [],
  cloudProjects: [],
  cloudSpaces: [],
  cloudSpace: null,
  cloudFolder: null,
  cloudFolders: [],
  cloudFolderTree: [],
  cloudDocuments: [],
  cloudDrawings: [],
  cloudFiles: [],
  cloudLoading: false,
  cloudOffline: false,
  wsStatus: "offline",
  linkedDocuments: [],
  linkedProjects: [],
  documentLink: null,

  target: null,
  activePath: null,
  editorContent: "",
  dirty: false,
  compiled: null,
  diagnostics: [],
  compiling: false,
  lspStatus: "off",

  download: null,
  syncing: false,
  conflicts: [],
  collab: null,
  collabIntent: false,
  collabStatus: null,
  collabConflict: null,
  status: "",
  error: "",
  theme: "light",
  themePreference: "light",
  colorTheme: "catppuccin",
  customThemes: [],
  accent: null,
  textScale: "default",
  reduceMotion: false,
  contrast: "normal",
});

export interface DownloadProgress {
  label: string;
  current: number;
  total: number;
  done: boolean;
}

let downloadClearTimer: ReturnType<typeof setTimeout> | null = null;

export function trackDownload(progress: DownloadProgress) {
  if (downloadClearTimer) {
    clearTimeout(downloadClearTimer);
    downloadClearTimer = null;
  }

  app.download = progress;

  if (progress.done) {
    downloadClearTimer = setTimeout(() => {
      app.download = null;
      downloadClearTimer = null;
    }, 1200);
  }
}

export function setError(error: unknown) {
  app.error = api.errorMessage(error);
  app.status = "";
}

export function setStatus(message: string) {
  app.status = message;
  app.error = "";
}

export function clearMessages() {
  app.status = "";
  app.error = "";
}

const THEME_KEY = "typst-desktop-theme";
const COLOR_THEME_KEY = "typst-desktop-color-theme";
const ACCENT_KEY = "typst-desktop-accent";
const TEXT_SCALE_KEY = "typst-desktop-text-scale";
const REDUCE_MOTION_KEY = "typst-desktop-reduce-motion";
const CONTRAST_KEY = "typst-desktop-contrast";

const TEXT_SCALE_PX: Record<TextScale, number> = {
  small: 14,
  default: 16,
  large: 18,
  xlarge: 20,
};

let systemThemeQuery: MediaQueryList | null = null;

function resolveTheme(preference: ThemePreference): "light" | "dark" {
  if (preference !== "system") return preference;

  if (!systemThemeQuery) {
    systemThemeQuery = window.matchMedia("(prefers-color-scheme: dark)");
    systemThemeQuery.addEventListener("change", () => {
      if (app.themePreference === "system") applyTheme("system");
    });
  }

  return systemThemeQuery.matches ? "dark" : "light";
}

export function applyTheme(preference: ThemePreference) {
  app.themePreference = preference;
  app.theme = resolveTheme(preference);
  document.documentElement.dataset.theme = app.theme;
  showCustomColors(app.colorTheme, app.theme);
  localStorage.setItem(THEME_KEY, preference);

  if (app.accent) applyAccent(app.accent);
}

function showColorTheme(theme: ColorTheme) {
  app.colorTheme = theme;
  document.documentElement.dataset.colorTheme = isCustomTheme(theme) ? CUSTOM_THEME_NAME : theme;
  showCustomColors(theme, app.theme);
}

export function updateCustomThemes(themes: CustomTheme[]) {
  const removed = isCustomTheme(app.colorTheme) && !themes.some((theme) => theme.key === app.colorTheme);
  storeCustomThemes(themes);
  app.customThemes = themes;
  if (removed) applyColorTheme(DEFAULT_COLOR_THEME);
  else showColorTheme(app.colorTheme);
}

export function applyColorTheme(theme: ColorTheme) {
  showColorTheme(theme);
  localStorage.setItem(COLOR_THEME_KEY, theme);
  applyAccent(null);
}

export function applyAccent(color: string | null) {
  app.accent = color;
  const root = document.documentElement.style;

  if (color) {
    root.setProperty("--color-accent", color);
    root.setProperty("--color-accent-soft", accentSoft(color, app.theme === "dark"));
    root.setProperty("--color-on-accent", readableTextOn(color));
    localStorage.setItem(ACCENT_KEY, color);
  } else {
    root.removeProperty("--color-accent");
    root.removeProperty("--color-accent-soft");
    root.removeProperty("--color-on-accent");
    localStorage.removeItem(ACCENT_KEY);
  }
}

export function applyTextScale(scale: TextScale) {
  app.textScale = scale;
  document.documentElement.style.fontSize = `${TEXT_SCALE_PX[scale]}px`;
  localStorage.setItem(TEXT_SCALE_KEY, scale);
}

export function applyReduceMotion(enabled: boolean) {
  app.reduceMotion = enabled;
  if (enabled) {
    document.documentElement.dataset.reduceMotion = "true";
  } else {
    delete document.documentElement.dataset.reduceMotion;
  }
  localStorage.setItem(REDUCE_MOTION_KEY, String(enabled));
}

export function applyContrast(level: ContrastLevel) {
  app.contrast = level;
  if (level === "high") {
    document.documentElement.dataset.contrast = "high";
  } else {
    delete document.documentElement.dataset.contrast;
  }
  localStorage.setItem(CONTRAST_KEY, level);
}

export function breadcrumbs(): { name: string; path: string }[] {
  if (!app.currentDir) return [];
  const segments = app.currentDir.split("/");
  const shortcut = shortcutForPath(app.currentDir);
  return segments.map((name, index) => ({
    name: index === 0 && shortcut ? shortcut.name : name,
    path: segments.slice(0, index + 1).join("/"),
  }));
}

export function shortcutForPath(path: string): api.Shortcut | null {
  const root = path.split("/")[0];
  return app.shortcuts.find((shortcut) => shortcut.browse_path === root) ?? null;
}

export async function refreshShortcuts() {
  try {
    app.shortcuts = await api.listShortcuts();
  } catch (error) {
    setError(error);
  }
}

export function loadAppearance() {
  const storedTheme = localStorage.getItem(THEME_KEY);
  applyTheme(
    storedTheme === "dark" || storedTheme === "light" || storedTheme === "system"
      ? storedTheme
      : "light",
  );

  const storedColorTheme = localStorage.getItem(COLOR_THEME_KEY);
  app.customThemes = storedCustomThemes();
  const knownThemes = [...colorThemes.map((entry) => entry.id), ...app.customThemes.map((theme) => theme.key)];
  showColorTheme(storedColorTheme && knownThemes.includes(storedColorTheme) ? storedColorTheme : DEFAULT_COLOR_THEME);

  const storedAccent = localStorage.getItem(ACCENT_KEY);
  if (storedAccent) applyAccent(storedAccent);

  const storedTextScale = localStorage.getItem(TEXT_SCALE_KEY);
  applyTextScale(
    storedTextScale === "small" ||
      storedTextScale === "large" ||
      storedTextScale === "xlarge"
      ? storedTextScale
      : "default",
  );

  applyReduceMotion(localStorage.getItem(REDUCE_MOTION_KEY) === "true");
  applyContrast(localStorage.getItem(CONTRAST_KEY) === "high" ? "high" : "normal");
}

export async function bootstrap() {
  loadAppearance();

  try {
    app.settings = await api.getSettings();
    restartAutoSync();
    await initWsSync();
    if (app.settings?.device_token) {
      api.cloudWsStart().catch(() => {});
    }
    await refreshShortcuts();
    await browseTo("");
    await refreshAccount();
  } catch (error) {
    setError(error);
  }
}

let lastBrowseRequest = 0;

export async function browseTo(path: string) {
  const request = ++lastBrowseRequest;
  try {
    const entries = await api.browseWorkspace(path);
    if (request !== lastBrowseRequest) return;
    app.entries = entries;
    app.currentDir = path;
    clearMessages();
  } catch (error) {
    if (request === lastBrowseRequest) setError(error);
  }
}

export async function refreshEntries() {
  await browseTo(app.currentDir);
}

export type ServerFeature = "drawings" | "references" | "fonts" | "renames" | "drawing-scenes";

export function serverHas(feature: ServerFeature) {
  return app.account !== null && app.serverFeatures.includes(feature);
}

async function refreshServerFeatures() {
  const serverUrl = app.settings?.server_url ?? (await api.getSettings()).server_url;
  app.serverFeatures = await api.cloudCheckCompatibility(serverUrl).then((status) => status.features ?? [], () => []);
}

export async function refreshAccount() {
  try {
    app.account = await api.cloudAccount();
    if (app.account) {
      await refreshServerFeatures();
      fetchCustomThemes().then(updateCustomThemes, () => {});
      await refreshCloudSpaces();
      await refreshCloudProjects();
    } else {
      app.cloudProjects = [];
      await clearCloudSpaces();
      app.scope = "local";
    }
  } catch {
    app.account = null;
    app.scope = "local";
  }
}

export async function refreshCloudProjects() {
  try {
    app.cloudProjects = await api.cloudListProjects();
  } catch (error) {
    setError(error);
  }
}

interface CloudSnapshot {
  folders: CloudFolder[];
  documents: CloudDocument[];
  drawings?: CloudDocument[];
  projects: ProjectSummary[];
  files: CloudFile[];
}

function cloudCacheKey() {
  return `cloud:${app.account?.email ?? ""}:${app.cloudSpace ?? "personal"}:${app.cloudFolder ?? "root"}`;
}

function applyCloudSnapshot(snapshot: CloudSnapshot) {
  app.cloudDrawings = snapshot.drawings ?? [];
  if (app.cloudFolder === "shared") {
    app.cloudDocuments = snapshot.documents;
    app.cloudProjects = snapshot.projects;
    app.cloudFolders = [];
    app.cloudFiles = [];
  } else {
    app.cloudFolderTree = snapshot.folders;
    app.cloudFolders = snapshot.folders.filter(
      (folder) => (folder.parent_id ?? null) === app.cloudFolder,
    );
    app.cloudDocuments = snapshot.documents;
    app.cloudProjects = snapshot.projects.filter(
      (project) =>
        project.role !== "owner" ||
        (project.folder_id ?? null) === app.cloudFolder,
    );
    app.cloudFiles = snapshot.files;
  }
}

export async function refreshCloud() {
  if (!app.account) return;

  app.cloudLoading = true;
  const cacheKey = cloudCacheKey();

  try {
    app.linkedDocuments = await api.cloudLinkedDocuments().catch(() => []);
    app.linkedProjects = await api.cloudLinkedProjects().catch(() => []);

    let snapshot: CloudSnapshot;
    if (app.cloudFolder === "shared") {
      const [shared, drawings] = await Promise.all([api.cloudListShared(), (serverHas("drawings") ? listCloudDrawings("shared") : Promise.resolve([]))]);
      snapshot = { folders: [], documents: shared.documents, drawings, projects: shared.projects, files: [] };
    } else {
      const [folders, documents, projects, files, drawings] = await Promise.all([
        api.cloudListFolders(),
        api.cloudListDocuments(app.cloudFolder),
        api.cloudListProjects(),
        api.cloudListFiles(app.cloudFolder),
        serverHas("drawings") ? listCloudDrawings(app.cloudFolder) : Promise.resolve([]),
      ]);
      snapshot = { folders, documents, drawings, projects, files };
    }

    applyCloudSnapshot(snapshot);
    app.cloudOffline = false;
    api.saveCloudCache(cacheKey, JSON.stringify(snapshot)).catch(() => {});
  } catch (error) {
    const cached = await api.getCloudCache(cacheKey).catch(() => null);
    if (cached) {
      applyCloudSnapshot(JSON.parse(cached));
      app.cloudOffline = true;
    } else {
      setError(error);
    }
  } finally {
    app.cloudLoading = false;
  }
}

export function cloudBreadcrumbs(): CloudFolder[] {
  if (app.cloudFolder === "shared" || app.cloudFolder === null) return [];

  const byId = new Map(app.cloudFolderTree.map((folder) => [folder.id, folder]));
  const trail: CloudFolder[] = [];

  let current = byId.get(app.cloudFolder);
  while (current) {
    trail.unshift(current);
    current = current.parent_id ? byId.get(current.parent_id) : undefined;
  }

  return trail;
}

export async function openCloudFolder(id: string | null | "shared") {
  app.cloudFolder = id;
  await refreshCloud();
}

export async function downloadDocument(documentId: string, title: string) {
  try {
    const path = await api.cloudDownloadDocument(documentId, app.currentDir);
    await refreshCloud();
    setStatus(`Downloaded '${title}' to this device`);
    return path;
  } catch (error) {
    setError(error);
    return null;
  }
}

export function linkedDocument(documentId: string) {
  return app.linkedDocuments.find(
    (linked) => linked.document_id === documentId,
  );
}

export async function downloadCloudFile(fileId: string, name: string) {
  try {
    const path = await api.cloudDownloadFile(fileId);
    setStatus(`'${name}' added to your shared assets`);
    return path;
  } catch (error) {
    setError(error);
    return null;
  }
}

export function linkedProject(cloudProjectId: string) {
  return app.linkedProjects.find(
    (linked) => linked.cloud_project_id === cloudProjectId,
  );
}

export async function removeDownloadedDocument(path: string) {
  try {
    await api.deleteEntry(path);
    await api.cloudUnlinkDocument(path);
    await refreshCloud();
    setStatus("Removed from this device");
  } catch (error) {
    setError(error);
  }
}

export async function openTarget(path: string) {
  try {
    const target = await api.targetInfo(path);
    app.target = target;
    api.cloudSetOpenItem(path).catch(() => {});
    library.opened({ path, kind: target.standalone ? "document" : "project" });
    recordOpenedTarget(path);
    app.view = "editor";
    app.activePath = null;
    app.editorContent = "";
    app.dirty = false;
    app.compiled = null;
    app.diagnostics = [];
    app.lspStatus = "off";
    openLivePreview(path);
    clearMessages();

    app.documentLink = target.standalone
      ? await api.cloudDocumentLink(path).catch(() => null)
      : null;

    await syncBeforeOpening();

    const savedFile = editorTabs.restore(path, target.files.filter((file) => !file.is_dir).map((file) => file.path));
    const preferred =
      target.files.find((file) => file.path === savedFile) ??
      target.files.find((file) => file.path === target.entrypoint) ??
      target.files.find((file) => /\.(typ|tex)$/i.test(file.path)) ??
      target.files[0];

    if (preferred) await openFile(preferred.path);
  } catch (error) {
    setError(error);
  }
}

export async function closeTarget() {
  cancelScheduledCompile();
  cancelAutosave();
  if (app.dirty) await saveActiveFile();
  closeLiveSession();
  closeLivePreview();
  app.view = "files";
  app.target = null;
  api.cloudSetOpenItem(null).catch(() => {});
  app.activePath = null;
  app.editorContent = "";
  app.compiled = null;
  app.diagnostics = [];
  app.lspStatus = "off";
  await refreshEntries();
}

export async function refreshTarget() {
  if (!app.target) return;
  const path = app.target.path;
  try {
    const target = await api.targetInfo(path);
    if (app.target?.path !== path) return;
    app.target = target;
    editorTabs.keepExisting(app.target.files.map((file) => file.path));
  } catch (error) {
    setError(error);
  }
}

export async function openFile(file: string, options: { keepPreview?: boolean } = {}) {
  if (!app.target) return;
  keptEntrypoint = options.keepPreview === true ? (activeEntrypoint() ?? app.target.entrypoint) : null;

  cancelScheduledCompile();
  cancelAutosave();

  if (app.dirty && app.activePath) await saveActiveFile();
  closeLiveSession();

  try {
    const payload = await api.readTargetFile(app.target.path, file);
    app.activePath = file;
    editorTabs.opened(file);
    app.editorContent = payload.is_text ? payload.content : "";
    app.dirty = false;
    if (payload.is_text) await compile();
    if (payload.is_text) await openLiveSession(file, app.editorContent);
  } catch (error) {
    setError(error);
  }
}

export async function closeTab(path: string) {
  const nextPath = editorTabs.close(path);
  if (path !== app.activePath) return;
  if (nextPath) {
    await openFile(nextPath);
    return;
  }
  cancelScheduledCompile();
  cancelAutosave();
  if (app.dirty) await saveActiveFile();
  closeLiveSession();
  app.activePath = null;
  app.editorContent = "";
}

export async function saveActiveFile() {
  if (!app.target || !app.activePath) return;
  const target = app.target.path;
  const file = app.activePath;
  try {
    await takeOutsideEdit();
    if (app.target?.path !== target || app.activePath !== file) return;
    const content = app.editorContent;
    await api.writeTargetFile(target, file, content);
    rememberWritten(target, file, content);
    if (app.activePath === file && app.editorContent === content) app.dirty = false;
    syncAfterSave();
  } catch (error) {
    setError(error);
  }
}

function liveOverrides(): Record<string, string> | undefined {
  if (!app.dirty || !app.activePath) return undefined;
  return { [app.activePath]: app.editorContent };
}

let livePreview: LivePreview | null = null;
let keptEntrypoint: string | null = null;

function activeEntrypoint(): string | undefined {
  if (keptEntrypoint) return keptEntrypoint;
  return app.activePath && /\.(typ|tex)$/i.test(app.activePath) ? app.activePath : undefined;
}

function openLivePreview(path: string) {
  livePreview?.detach();
  resetPreviewSync();
  app.compiling = false;
  const preview: LivePreview = new LivePreview(path, {
    onresult(result, seq) {
      app.compiled = result;
      app.diagnostics = result.diagnostics;
      recordShownResult(seq);
      if (preview.isLatest(seq)) app.compiling = false;
    },
    onpages(result) {
      app.compiled = result;
    },
    onfailed(diagnostics, seq) {
      app.diagnostics = diagnostics;
      if (preview.isLatest(seq)) app.compiling = false;
    },
  });
  livePreview = preview;
}

export function loadEveryPage(wanted: boolean) {
  livePreview?.wantWhole(wanted);
}

export function hasEveryPage() {
  return livePreview?.isComplete ?? true;
}

function closeLivePreview() {
  livePreview?.close();
  livePreview = null;
  resetPreviewSync();
  app.compiling = false;
}

export async function compile() {
  if (!app.target || !livePreview) return;

  const { seq, finished } = livePreview.compile({
    entrypoint: activeEntrypoint(),
    overrides: liveOverrides(),
  });
  recordSentInput(seq, { targetPath: app.target.path, activePath: app.activePath, editorContent: app.editorContent });
  app.compiling = true;

  try {
    await finished;
  } catch (error) {
    app.compiling = false;
    setError(error);
  }
}

const COMPILE_DEBOUNCE_MS = 100;
let compileTimer: ReturnType<typeof setTimeout> | null = null;

export function scheduleCompile() {
  if (compileTimer) clearTimeout(compileTimer);
  compileTimer = setTimeout(() => {
    compileTimer = null;
    compile();
  }, COMPILE_DEBOUNCE_MS);
}

export function cancelScheduledCompile() {
  if (compileTimer) {
    clearTimeout(compileTimer);
    compileTimer = null;
  }
}

let autosaveTimer: ReturnType<typeof setTimeout> | null = null;

const COLLAB_AUTOSAVE_SECONDS = 5;

export function scheduleAutosave() {
  if (autosaveTimer) clearTimeout(autosaveTimer);

  const seconds = app.collabIntent
    ? Math.min(app.settings?.autosave_seconds || COLLAB_AUTOSAVE_SECONDS, COLLAB_AUTOSAVE_SECONDS)
    : (app.settings?.autosave_seconds ?? 0);
  if (seconds <= 0) return;

  autosaveTimer = setTimeout(() => {
    autosaveTimer = null;
    if (app.dirty) saveActiveFile();
  }, seconds * 1000);
}

export function cancelAutosave() {
  if (autosaveTimer) {
    clearTimeout(autosaveTimer);
    autosaveTimer = null;
  }
}

export async function saveAndCompile() {
  cancelScheduledCompile();
  cancelAutosave();
  await saveActiveFile();
  await compile();
}

export {
  autoSync,
  restartAutoSync,
  runSync,
  resolveCollabConflict,
  cancelCollabConflict,
} from "./cloud-sync";
