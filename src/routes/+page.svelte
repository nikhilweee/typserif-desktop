<script lang="ts">
  import type { EditorView } from "@codemirror/view";
  import WritingGoal from "#lib/components/editor/WritingGoal.svelte";
  import { focusModeStore } from "#lib/ts/editor/writing-goals";
  import { formatBeforeSave } from "#lib/ts/editor/format-on-save";
  import Icon from "@iconify/svelte";
  import { listen } from "@tauri-apps/api/event";
  import { onMount, tick, untrack } from "svelte";
  import BrowserSidebar from "#lib/components/BrowserSidebar.svelte";
  import Editor from "#lib/components/Editor.svelte";
  import EditorToolbar from "#lib/components/EditorToolbar.svelte";
  import FileViewer from "#lib/components/FileViewer.svelte";
  import PresentationMode from "#lib/components/PresentationMode.svelte";
  import Preview from "#lib/components/Preview.svelte";
  import ShortcutsPanel from "#lib/components/ShortcutsPanel.svelte";
  import Toasts from "#lib/components/Toasts.svelte";
  import SplitDivider from "#lib/components/SplitDivider.svelte";
  import CloudView from "#lib/components/cloud/CloudView.svelte";
  import DrawingView from "#lib/components/drawing/DrawingView.svelte";
  import { isDrawingPath, openDrawing } from "#lib/ts/drawing/open.svelte";
  import TrashView from "#lib/components/cloud/TrashView.svelte";
  import EditorContextMenu from "#lib/components/editor/EditorContextMenu.svelte";
  import EditorTabBar from "#lib/components/editor/EditorTabBar.svelte";
  import MarkdownFormattingBar from "#lib/components/editor/MarkdownFormattingBar.svelte";
  import MarkdownPreview from "#lib/components/editor/MarkdownPreview.svelte";
  import PageMarkTracker from "#lib/components/editor/PageMarkTracker.svelte";
  import PageObjectBar from "#lib/components/editor/PageObjectBar.svelte";
  import PlainFileBar from "#lib/components/editor/PlainFileBar.svelte";
  import PreviewWindowHost from "#lib/components/editor/PreviewWindowHost.svelte";
  import SelectionFormatBar from "#lib/components/editor/SelectionFormatBar.svelte";
  import SlashCommandPalette from "#lib/components/editor/SlashCommandPalette.svelte";
  import SourcePopupHeader from "#lib/components/editor/SourcePopupHeader.svelte";
  import InsertDialogs from "#lib/components/editor/insert/InsertDialogs.svelte";
  import PackagesView from "#lib/components/packages/PackagesView.svelte";
  import ReferencesView from "#lib/components/references/ReferencesView.svelte";
  import FontsView from "#lib/components/fonts/FontsView.svelte";
  import AppDialogs from "#lib/components/page/AppDialogs.svelte";
  import AppHeader from "#lib/components/page/AppHeader.svelte";
  import AppNotices from "#lib/components/page/AppNotices.svelte";
  import UpdateNotice from "#lib/components/page/UpdateNotice.svelte";
  import CloudDialogs from "#lib/components/page/CloudDialogs.svelte";
  import DropOverlay from "#lib/components/page/DropOverlay.svelte";
  import EditorSidebar from "#lib/components/page/EditorSidebar.svelte";
  import EntryDialogs from "#lib/components/page/EntryDialogs.svelte";
  import TargetDialogs from "#lib/components/page/TargetDialogs.svelte";
  import FileSwitcher from "#lib/components/palette/FileSwitcher.svelte";
  import FindInFiles from "#lib/components/palette/FindInFiles.svelte";
  import ReviewBar from "#lib/components/review/ReviewBar.svelte";
  import ReviewLayer from "#lib/components/review/ReviewLayer.svelte";
  import ReviewPanel from "#lib/components/review/ReviewPanel.svelte";
  import SearchBar from "#lib/components/search/SearchBar.svelte";
  import TemplatesView from "#lib/components/templates/TemplatesView.svelte";
  import FileViewerOverlay from "#lib/components/viewer/FileViewerOverlay.svelte";
  import ImageView from "#lib/components/viewer/ImageView.svelte";
  import PdfView from "#lib/components/viewer/PdfView.svelte";
  import { editorTabs } from "#lib/ts/editor/tabs.svelte";
  import { close, dialogs } from "#lib/ts/page/dialogs.svelte";
  import { previewMode, splitRatio, type PreviewMode } from "#lib/ts/preview-mode.svelte";
  import { isPreviewCurrent, previewPointForCursor, sourceForPreviewClick } from "#lib/ts/preview-sync.svelte";
  import { PageMarks } from "#lib/ts/preview/page-marks.svelte";
  import {
    CODE_TEXT_MESSAGE,
    PreviewTyping,
    caretFollower,
    type PageGesture,
  } from "#lib/ts/preview/preview-typing.svelte";
  import { previewWindow } from "#lib/ts/preview/preview-window.svelte";
  import {
    app,
    closeTab,
    openTarget,
    downloadCloudFile,
    downloadDocument,
    openFile,
    removeDownloadedDocument,
    saveActiveFile,
    saveAndCompile,
    scheduleAutosave,
    scheduleCompile,
    trackDownload,
    type DownloadProgress,
  } from "#lib/ts/state.svelte";
  import * as api from "#lib/ts/api";
  import type { Diagnostic, PagePoint } from "#lib/ts/api";
  import { isLatexPath } from "#lib/ts/document-language";
  import { redoEdit, undoEdit } from "#lib/ts/editor-actions";
  import { cursorClickSync, revealOffset } from "#lib/ts/editor-preview-sync";
  import { commentMarkerFor, editorFileKind, fileKindLabel } from "#lib/ts/editor/file-kind";
  import { formattingCommandIds, runFormattingCommand } from "#lib/ts/editor/formatting-commands";
  import { startsImageCall } from "#lib/ts/editor/image-edit";
  import { editorSettingsStore } from "#lib/ts/editor/settings";
  import { buildPageActions, registerPageActions } from "#lib/ts/editor/slash/page-actions";
  import { registerHotkey, unregisterAll } from "#lib/ts/hotkeys";
  import { openCloudFile, uploadCloudFiles } from "#lib/ts/page/cloud-actions";
  import { requestCloudDelete } from "#lib/ts/page/cloud-delete";
  import { createTemplateEntry, openGit } from "#lib/ts/page/entry-actions";
  import { exportAs } from "#lib/ts/page/export-actions";
  import { onAppMenu, onOpenedFiles } from "#lib/ts/app-events";
  import { importFiles } from "#lib/ts/page/target-actions";
  import { startUpdateChecks, updates } from "#lib/ts/updates.svelte";
  import type { PresentationLayout } from "#lib/ts/presentation-sync";
  import { hiddenSourceClass, sourcePopupClass } from "#lib/ts/preview/hidden-source";
  import { previewTypingKeys } from "#lib/ts/preview/typing-keys";
  import { startCommentOnSelection } from "#lib/ts/review/comments";
  import { openThread, reviewExtensions } from "#lib/ts/review/extensions";
  import { reviewSessionStore } from "#lib/ts/review/session";

  let editorView = $state<EditorView | null>(null);
  let searchBar = $state<SearchBar | null>(null);
  const viewMode = $derived<PreviewMode>(previewWindow.open ? "editor" : previewMode.current);
  const typing = new PreviewTyping(() => editorView);
  const typingInPreview = $derived(
    $editorSettingsStore.typeInPreview && viewMode === "preview" && /\.typ$/i.test(app.activePath ?? ""),
  );
  const fileKind = $derived(editorFileKind(app.activePath ?? ""));
  const codeVisible = $derived(!typingInPreview || typing.popup !== null);
  const editorExtensions = [reviewExtensions(), cursorClickSync(syncPreviewToCursor), caretFollower(followCaret), previewTypingKeys((view, direction, extend) => typing.moveVertically(view, direction, extend))];
  const pageMarks = new PageMarks();
  const commentOnSelection = $derived(
    $reviewSessionStore && $reviewSessionStore.role !== "viewer" ? () => startCommentOnSelection(editorView, $reviewSessionStore?.text ?? null) : null,
  );
  let jumpTo = $state<(PagePoint & { seq: number }) | null>(null);
  let pendingSelection = $state<{ path: string; offset: number } | null>(null);
  let presentationLayout = $state<PresentationLayout | null>(null);

  const editorPaneClass = $derived.by(() => {
    if (typingInPreview) return typing.popup ? sourcePopupClass : hiddenSourceClass;
    if (viewMode === "preview") return "hidden min-w-0 flex-col";
    if (viewMode === "split") return "flex min-w-0 flex-col flex-[var(--editor-grow)_1_0%]";
    return "flex min-w-0 flex-1 flex-col border-r border-[var(--color-line)]";
  });

  function followCaret() {
    if (typingInPreview) typing.follow();
  }

  $effect(() => {
    void app.compiled;
    void app.target?.path;
    if (typingInPreview) untrack(() => typing.follow());
    else untrack(() => typing.reset());
  });

  function jumpPreviewTo(point: PagePoint) {
    jumpTo = { ...point, seq: (jumpTo?.seq ?? 0) + 1 };
  }

  async function syncPreviewToCursor(offset: number) {
    if (typingInPreview || (viewMode === "editor" && !previewWindow.open) || !$editorSettingsStore.previewSync) return;
    const point = await previewPointForCursor(offset);
    if (point) jumpPreviewTo(point);
  }

  async function syncCursorToPreview(point: PagePoint, gesture?: PageGesture) {
    typing.imageSelected = false;
    const target = await sourceForPreviewClick(point, typingInPreview ? "nearest" : undefined);
    if (typingInPreview && !target && isPreviewCurrent()) typing.focusEnd();
    if (target?.kind === "page") jumpPreviewTo(target);
    if (target?.kind !== "source" || (!typingInPreview && !$editorSettingsStore.previewSync)) return;
    if (typingInPreview && gesture && typing.applyGesture(target, gesture)) return;
    pendingSelection = { path: target.path, offset: target.offset };
    if (target.path !== app.activePath) await openFile(target.path, { keepPreview: typingInPreview });
    if (!typingInPreview || target.editable) return;
    if (startsImageCall(app.editorContent, target.offset)) typing.imageSelected = true;
    else typing.openPopup({ reason: "code", message: CODE_TEXT_MESSAGE });
  }

  function openProjectLink(path: string) {
    if (app.target?.files.some((file) => !file.is_dir && file.path === path)) openFile(path);
  }

  async function openFileView(path: string) {
    if (path !== app.activePath) await openFile(path);
    await tick();
    return path === app.activePath ? editorView : null;
  }

  async function openFindInFiles() {
    if (!app.target || app.target.standalone) return;
    if (app.dirty) await saveActiveFile();
    dialogs.current = { kind: "find-in-files" };
  }

  async function revealMatch(match: api.FileMatch) {
    pendingSelection = { path: match.file, offset: match.offset };
    if (match.file !== app.activePath) await openFile(match.file, { keepPreview: typingInPreview });
  }

  async function openError(error: Diagnostic) {
    if (typingInPreview) typing.openPopup({ reason: "error", message: error.message });
    if (!error.file || error.offset === null) return;
    pendingSelection = { path: error.file, offset: error.offset };
    if (error.file !== app.activePath) await openFile(error.file, { keepPreview: typingInPreview });
  }

  $effect(() => {
    const view = editorView;
    if (!view || !pendingSelection || pendingSelection.path !== app.activePath) return;
    if (view.state.doc.toString() !== app.editorContent) return;
    const { offset } = pendingSelection;
    pendingSelection = null;
    revealOffset(view, offset);
  });

  const SIDEBAR_COLLAPSED_KEY = "editor-sidebar-collapsed";
  let sidebarCollapsed = $state(
    localStorage.getItem(SIDEBAR_COLLAPSED_KEY) === "true",
  );

  function toggleSidebar() {
    sidebarCollapsed = !sidebarCollapsed;
    localStorage.setItem(SIDEBAR_COLLAPSED_KEY, String(sidebarCollapsed));
  }

  const activeFile = $derived(
    app.target?.files.find((file) => file.path === app.activePath) ?? null,
  );

  function goToFile() {
    if (app.view === "editor" && dialogs.current.kind === "none") dialogs.current = { kind: "go-to-file" };
  }

  function findInFiles() {
    if (app.view === "editor" && dialogs.current.kind === "none") openFindInFiles();
  }

  function showShortcuts() {
    if (dialogs.current.kind === "none") dialogs.current = { kind: "shortcuts" };
  }

  async function saveWithFormatting() {
    if (app.view !== "editor") return;
    await formatBeforeSave(editorView, app.activePath);
    saveAndCompile();
  }

  function toggleEditorSidebar() {
    if (app.view === "editor" && !app.target?.standalone) toggleSidebar();
  }

  onMount(() => {
    const downloads = listen<DownloadProgress>("download://progress", (event) =>
      trackDownload(event.payload),
    );
    const appMenu = onAppMenu({
      settings: () => {
        if (dialogs.current.kind === "none") dialogs.current = { kind: "settings" };
      },
      "check-for-updates": () => {
        if (dialogs.current.kind === "none") dialogs.current = { kind: "settings", section: "system" };
        updates.check();
      },
      save: saveWithFormatting,
      "export-pdf": () => {
        if (app.view === "editor") exportAs("pdf");
      },
      "go-to-file": goToFile,
      "find-in-files": findInFiles,
      "toggle-sidebar": toggleEditorSidebar,
      "show-shortcuts": showShortcuts,
    });
    const openedFiles = onOpenedFiles(openTarget);
    const stopUpdateChecks = startUpdateChecks();

    registerHotkey("search", (event) => {
      if (app.view !== "files" || !searchBar) return;
      event.preventDefault();
      searchBar.focus();
    });
    registerHotkey("goToFile", (event) => {
      event.preventDefault();
      goToFile();
    });
    registerHotkey("findInFiles", (event) => {
      event.preventDefault();
      findInFiles();
    });
    registerHotkey("showShortcuts", (event) => {
      event.preventDefault();
      showShortcuts();
    });
    registerHotkey("save", (event) => {
      event.preventDefault();
      saveWithFormatting();
    });
    registerHotkey("undo", (event) => {
      event.preventDefault();
      if (app.view === "editor") undoEdit(editorView);
    });
    registerHotkey("redo", (event) => {
      event.preventDefault();
      if (app.view === "editor") redoEdit(editorView);
    });
    registerHotkey("toggleSidebar", (event) => {
      event.preventDefault();
      toggleEditorSidebar();
    });
    for (const commandId of formattingCommandIds) {
      registerHotkey(commandId, (event) => {
        event.preventDefault();
        if (app.view !== "editor") return;
        runFormattingCommand(editorView, commandId, fileKind);
      });
    }

    const unregisterPageActions = registerPageActions(
      buildPageActions({
        isProject: () => app.target !== null && !app.target.standalone,
        exportAs,
        save: saveAndCompile,
        openAssets: () => (dialogs.current = { kind: "assets" }),
        openCitations: () => (dialogs.current = { kind: "citations" }),
        openGit,
        openPageSettings: () => (dialogs.current = { kind: "page-settings" }),
        present: () => (presentationLayout = "audience"),
        openSpeakerView: () => (presentationLayout = "speaker"),
      }),
    );

    return () => {
      unregisterPageActions();
      stopUpdateChecks();
      downloads.then((unlisten) => unlisten());
      appMenu.then((unlisten) => unlisten());
      openedFiles.then((unlisten) => unlisten());
      unregisterAll();
    };
  });
</script>

<div class="flex h-screen flex-col" class:focus-mode={$focusModeStore}>
  <div data-focus-hidden class="contents">
    <AppHeader view={editorView} bind:searchBar onpresent={(layout) => (presentationLayout = layout)} />
  </div>
  <AppNotices />
  <div data-focus-hidden class="contents">
    <UpdateNotice />
  </div>

  <div class="flex min-h-0 flex-1">
    {#if app.view === "files"}
      <BrowserSidebar oncloneproject={(id, name) => (dialogs.current = { kind: "clone-cloud-project", id, name })} onsettings={() => (dialogs.current = { kind: "settings" })} onsignin={() => (dialogs.current = { kind: "login" })} />
      <div class="min-w-0 flex-1">
        {#if app.scope === "local"}
          <FileViewer
            onnewproject={() => (dialogs.current = { kind: "new-project" })}
            onnewfromtemplate={() => (app.scope = "templates")}
            oninstallpackage={(entry) => (dialogs.current = { kind: "install-local-package", entry })}
            ongit={(entry) => (dialogs.current = { kind: "git", path: entry.path })}
            onnewdocument={() => (dialogs.current = { kind: "new-document" })}
            onupload={importFiles}
            onrename={(entry) => (dialogs.current = { kind: "rename-entry", entry })}
            ondelete={(entry) => (dialogs.current = { kind: "delete-entry", entry })}
            onlink={(entry) => (dialogs.current = { kind: "link-entry", entry })}
            onsavetocloud={(entry) =>
              (dialogs.current = { kind: "save-document-to-cloud", entry })}
            onviewfile={(paths, index) => (dialogs.viewer = { paths, index })}
          />
        {:else if app.scope === "packages"}
          <PackagesView />
        {:else if app.scope === "references"}
          <ReferencesView />
        {:else if app.scope === "fonts"}
          <FontsView />
        {:else if app.scope === "trash" && app.account}
          <TrashView />
        {:else if app.scope === "templates"}
          <TemplatesView oncreate={createTemplateEntry} />
        {:else}
          <CloudView
            ondownloaddocument={(documentId, title) =>
              downloadDocument(documentId, title)}
            onremovedownload={removeDownloadedDocument}
            ondownloadfile={downloadCloudFile}
            onopenfile={openCloudFile}
            ondeletefile={(id) => requestCloudDelete("file", id, { kind: "delete-cloud-file", id })}
            onuploadfile={uploadCloudFiles}
            onrenamefile={(file) => (dialogs.current = { kind: "rename-cloud-file", file })}
            onnewcloudproject={() => (dialogs.current = { kind: "new-cloud-project" })}
            onnewclouddocument={() => (dialogs.current = { kind: "new-cloud-document" })}
            onrenamecloudfolder={(folder) =>
              (dialogs.current = { kind: "rename-cloud-folder", folder })}
            ondeletecloudfolder={(folder) => requestCloudDelete("folder", folder.id, { kind: "delete-cloud-folder", folder })}
            oncloneproject={(id, name) =>
              (dialogs.current = { kind: "clone-cloud-project", id, name })}
            ondeleteproject={(id) => requestCloudDelete("project", id, { kind: "delete-cloud-project", id })}
            onpublishproject={(id, name) => (dialogs.current = { kind: "publish-cloud-project", id, name })}
            ondeletedocument={(id) => requestCloudDelete("document", id, { kind: "delete-cloud-document", id })}
            onsignin={() => (dialogs.current = { kind: "login" })}
          />
        {/if}
      </div>
    {:else if app.view === "drawing" && openDrawing.current}
      {#key openDrawing.current}
        <DrawingView drawing={openDrawing.current} template={openDrawing.template} />
      {/key}
    {:else}
      <div data-focus-hidden class="contents">
        <EditorSidebar view={editorView} collapsed={sidebarCollapsed} ontoggle={toggleSidebar} />
      </div>

      <div
        class="flex min-w-0 flex-1"
        style="--editor-grow: {splitRatio.current}; --preview-grow: {1 - splitRatio.current};"
      >
        <div
          class={editorPaneClass}
          data-code-hidden={codeVisible ? undefined : ""}
          data-focus-editor
        >
          {#if typingInPreview && typing.popup}
            <SourcePopupHeader popup={typing.popup} onclose={() => typing.closePopup()} />
          {/if}
          {#if !typingInPreview && !app.target?.standalone && $editorSettingsStore.multipleTabs}
            <div data-focus-hidden class="contents"><EditorTabBar tabs={editorTabs.paths} active={app.activePath} onselect={openFile} onclose={closeTab} onreorder={(dragged, target) => editorTabs.reorder(dragged, target)} /></div>
          {/if}
          {#if app.activePath && activeFile?.is_text}
            {#if !typingInPreview}
              <div data-focus-hidden class="contents">
              {#if fileKind === "typst" || fileKind === "latex"}
                <EditorToolbar
                  view={editorView}
                  language={isLatexPath(app.activePath) ? "latex" : "typst"}
                  onassets={() => (dialogs.current = { kind: "assets" })}
                  onpagesettings={() => (dialogs.current = { kind: "page-settings" })}
                  oncitations={() => (dialogs.current = { kind: "citations" })}
                  oncomment={commentOnSelection}
                />
              {:else if fileKind === "markdown"}
                <MarkdownFormattingBar view={editorView} />
              {:else}
                <PlainFileBar view={editorView} label={fileKindLabel(app.activePath)} />
              {/if}
              </div>

              <div
                class="flex h-9 shrink-0 items-center gap-2 border-b border-[var(--color-line)] bg-[var(--color-editor)] px-4 text-xs"
              >
                <Icon icon="ph:file-text" class="text-sm text-[var(--color-ink-subtle)]" />
                <span class="truncate font-medium">{app.activePath}</span>
                {#if app.dirty}
                  <span class="chip h-5 bg-[var(--color-surface-sunken)] px-1.5 text-[10px] text-[var(--color-ink-muted)]">Edited</span>
                {/if}
                <ReviewBar />
                {#if $editorSettingsStore.writingGoals && (fileKind === "typst" || fileKind === "latex")}
                  <span class="flex-1"></span>
                  <WritingGoal goalKey={`${app.target?.path}/${app.activePath}`} words={app.compiled?.stats.words ?? 0} />
                {/if}
              </div>
            {/if}

            {#key app.target?.path + ":" + app.activePath}
              <div class="min-h-0 flex-1">
                <Editor
                  content={app.editorContent}
                  filePath={app.activePath}
                  targetPath={app.target?.path ?? ""}
                  diagnostics={app.diagnostics}
                  extensions={editorExtensions}
                  slash={codeVisible}
                  collab={app.collab
                    ? { text: app.collab.text, awareness: app.collab.provider.awareness }
                    : null}
                  onchange={(value) => {
                    app.editorContent = value;
                    app.dirty = true;
                    scheduleCompile();
                    scheduleAutosave();
                  }}
                  onlspstatus={(status) => (app.lspStatus = status)}
                  onready={(view) => (editorView = view)}
                  onopenfile={openFileView}
                />
              </div>
              <ReviewLayer view={editorView} title={app.target?.path.split("/").pop() ?? app.activePath} />
            {/key}
          {:else if app.target && app.activePath && isDrawingPath(app.activePath)}
            {@const drawingPath = `${app.target.path}/${app.activePath}`}
            {#key drawingPath}
              <DrawingView drawing={{ kind: "local", path: drawingPath, name: app.activePath.replace(/\.excalidraw$/i, "") }} template={null} embedded />
            {/key}
          {:else if app.target && app.activePath && api.isViewablePath(app.activePath)}
            {@const viewPath = `${app.target.path}/${app.activePath}`}
            {#key viewPath}
              {#if api.isPdfPath(viewPath)}
                <PdfView path={viewPath} />
              {:else}
                <ImageView path={viewPath} />
              {/if}
            {/key}
          {:else}
            <div
              class="empty-state flex-1 bg-[var(--color-editor)]"
            >
              <Icon icon="ph:file-dashed" class="text-3xl" />
              <p class="text-sm">
                {app.activePath
                  ? "This file cannot be edited as text"
                  : "Select a file to edit"}
              </p>
            </div>
          {/if}
        </div>

        {#if viewMode === "split"}
          <div data-focus-hidden class="contents"><SplitDivider /></div>
        {/if}

        {#if viewMode !== "editor"}
          <div class="min-w-0 {viewMode === 'split' ? 'flex-[var(--preview-grow)_1_0%]' : 'flex-1'}" data-focus-hidden>
            {#if fileKind === "markdown" && app.target && app.activePath}
              <MarkdownPreview content={app.editorContent} filePath={app.activePath} targetPath={app.target.path} onopenfile={openProjectLink} />
            {:else}
              <Preview
                compiled={app.compiled}
                diagnostics={app.diagnostics}
                compiling={app.compiling}
                {jumpTo}
                caret={typingInPreview ? typing.caret : null}
                selection={typingInPreview ? typing.selection : []}
                marks={typingInPreview ? pageMarks.shown : []}
                onpagedrag={typingInPreview ? (start, end) => typing.selectBetween(start, end) : undefined}
                oncommentclick={openThread}
                onpageclick={syncCursorToPreview}
                onopenerror={viewMode === "preview" && !typingInPreview ? undefined : openError}
              />
            {/if}
          </div>
        {/if}

        {#if previewWindow.open}
          <PreviewWindowHost
            title={app.target?.path.split("/").pop() ?? "Preview"}
            compiled={app.compiled}
            diagnostics={app.diagnostics}
            compiling={app.compiling}
            {jumpTo}
            onpageclick={syncCursorToPreview}
            onopenerror={openError}
          />
        {/if}

        <EditorContextMenu view={editorView} />
        <SlashCommandPalette view={editorView} />
        {#if typingInPreview && app.collab}
          <PageMarkTracker marks={pageMarks} source={{ doc: app.collab.doc, text: app.collab.text, awareness: app.collab.provider.awareness }} />
        {/if}
        {#if typingInPreview && !typing.popup}
          <PageObjectBar {typing} view={editorView} />
          <SelectionFormatBar selection={typing.selection} view={editorView} oncomment={commentOnSelection} />
        {/if}
        <ReviewPanel />
      </div>
    {/if}
  </div>
</div>

{#if dialogs.current.kind === "go-to-file" && app.target}
  <FileSwitcher
    files={app.target.files}
    openTabs={editorTabs.paths}
    commands={editorView ? { fileKind, context: { commentMarker: commentMarkerFor(fileKind) } } : null}
    view={editorView}
    onopen={openFile}
    onclose={close}
  />
{:else if dialogs.current.kind === "find-in-files" && app.target}
  <FindInFiles targetPath={app.target.path} onreveal={revealMatch} onclose={close} />
{:else if dialogs.current.kind === "shortcuts"}
  <ShortcutsPanel onclose={close} oncustomize={() => (dialogs.current = { kind: "settings", section: "hotkeys" })} />
{/if}

{#if presentationLayout && app.compiled}
  <PresentationMode
    mode={presentationLayout}
    pages={app.compiled.pages}
    notes={app.compiled.notes}
    onclose={() => (presentationLayout = null)}
  />
{/if}

{#if dialogs.viewer}
  <FileViewerOverlay
    paths={dialogs.viewer.paths}
    index={dialogs.viewer.index}
    onclose={() => (dialogs.viewer = null)}
  />
{/if}

{#if app.view === "editor" && app.target}
  <InsertDialogs
    view={editorView}
    targetPath={app.target.path}
    files={app.target.files}
    activePath={app.activePath}
  />
{/if}

<DropOverlay />
<Toasts />
<EntryDialogs />
<CloudDialogs />
<TargetDialogs view={editorView} />
<AppDialogs />
