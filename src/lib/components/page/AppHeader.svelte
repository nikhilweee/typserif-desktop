<script lang="ts">
  import type { EditorView } from "@codemirror/view";
  import NotificationsBell from "./NotificationsBell.svelte";
  import Icon from "@iconify/svelte";
  import ExportMenu from "#lib/components/ExportMenu.svelte";
  import PreviewModeMenu from "#lib/components/PreviewModeMenu.svelte";
  import WindowControls from "#lib/components/WindowControls.svelte";
  import { isMac } from "#lib/ts/platform";
  import AppLogo from "#lib/components/AppLogo.svelte";
  import PresentMenu from "#lib/components/presentation/PresentMenu.svelte";
  import SearchBar from "#lib/components/search/SearchBar.svelte";
  import { dialogs } from "#lib/ts/page/dialogs.svelte";
  import { app, closeTarget, runSync, saveAndCompile } from "#lib/ts/state.svelte";
  import { redoEdit, undoEdit } from "#lib/ts/editor-actions";
  import { openGit } from "#lib/ts/page/entry-actions";
  import { copyAs, exportAs } from "#lib/ts/page/export-actions";
  import type { PresentationLayout } from "#lib/ts/presentation-sync";

  interface Props {
    view: EditorView | null;
    searchBar: SearchBar | null;
    onpresent: (layout: PresentationLayout) => void;
  }

  let { view, searchBar = $bindable(), onpresent }: Props = $props();

  const nativeTitleBar = isMac();

  const wsLabel: Record<string, string> = {
    connected: "Live sync",
    connecting: "Connecting…",
    offline: "Offline (polling)",
  };

  const collabLabel: Record<string, string> = {
    connected: "Live",
    connecting: "Connecting…",
    offline: "Offline — editing locally",
  };
</script>

{#snippet statusBadge(
  icon: string,
  label: string,
  tone: "success" | "accent" | "muted",
  spin = false,
)}
  <span
    class="chip
      {tone === 'success'
      ? 'bg-[var(--color-success)]/12 text-[var(--color-success)]'
      : tone === 'accent'
        ? 'bg-[var(--color-accent-soft)] text-[var(--color-accent)]'
        : 'bg-[var(--color-surface-sunken)] text-[var(--color-ink-muted)]'}"
  >
    <Icon {icon} class="text-xs {spin ? 'animate-spin' : ''}" />
    {label}
  </span>
{/snippet}

<header
  data-tauri-drag-region
  class="flex h-14 shrink-0 select-none items-center gap-1.5 border-b border-[var(--color-line)] bg-[var(--color-surface)] {nativeTitleBar ? 'pl-20 pr-3' : 'pl-4'}"
>
  {#if app.view === "editor"}
    <button
      class="btn btn-ghost px-2"
      onclick={closeTarget}
    >
      <Icon icon="ph:arrow-left" />
      Files
    </button>

    {#if view}
      <button
        class="icon-btn"
        title="Undo"
        aria-label="Undo"
        onclick={() => undoEdit(view)}
      >
        <Icon icon="ph:arrow-counter-clockwise" class="text-sm" />
      </button>
      <button
        class="icon-btn"
        title="Redo"
        aria-label="Redo"
        onclick={() => redoEdit(view)}
      >
        <Icon icon="ph:arrow-clockwise" class="text-sm" />
      </button>
    {/if}

    <div class="divider-v"></div>
    <span data-tauri-drag-region class="truncate px-1 text-[13px] font-medium">
      {app.target?.path.split("/").pop()}
    </span>
    {#if app.target?.standalone}
      {@render statusBadge("ph:file", "Single file", "muted")}
    {/if}
    {#if app.dirty}
      <span class="h-1.5 w-1.5 shrink-0 rounded-full bg-[var(--color-accent)]" title="Unsaved changes"></span>
    {/if}
  {:else}
    <AppLogo sizeClass="ml-1 h-5 w-5" />
    <span data-tauri-drag-region class="ml-1 text-[13px] font-semibold tracking-tight">
      Typserif Desktop
    </span>
  {/if}

  <div data-tauri-drag-region class="h-full flex-1"></div>

  {#if app.view === "files" && (app.scope === "local" || app.scope === "cloud")}
    <SearchBar bind:this={searchBar} />
    <div data-tauri-drag-region class="h-full flex-1"></div>
  {/if}

  {#if app.view === "editor"}
    {#if app.account && (app.target?.cloud_project_id || app.documentLink) && !app.collabIntent}
      <span title="Cloud sync connection">
        {@render statusBadge(
          app.wsStatus === "connected"
            ? "ph:cloud-check"
            : app.wsStatus === "connecting"
              ? "ph:circle-notch"
              : "ph:cloud-slash",
          wsLabel[app.wsStatus] ?? "Offline (polling)",
          app.wsStatus === "connected"
            ? "success"
            : app.wsStatus === "connecting"
              ? "accent"
              : "muted",
          app.wsStatus === "connecting",
        )}
      </span>
    {/if}

    {#if app.collabIntent}
      <span title="Realtime cloud sync">
        {@render statusBadge(
          app.collabStatus === "connected"
            ? "ph:broadcast"
            : app.collabStatus === "connecting"
              ? "ph:circle-notch"
              : "ph:wifi-slash",
          collabLabel[app.collabStatus ?? "offline"],
          app.collabStatus === "connected"
            ? "success"
            : app.collabStatus === "connecting"
              ? "accent"
              : "muted",
          app.collabStatus === "connecting",
        )}
      </span>
    {/if}

    {#if !app.collabIntent}
      <button
        class="btn btn-ghost"
        title="Save"
        aria-label="Save"
        onclick={saveAndCompile}
      >
        <Icon icon="ph:floppy-disk" />
        <span class="btn-label">Save</span>
      </button>
    {/if}

    <PreviewModeMenu />

    <PresentMenu disabled={!app.compiled?.pages.length} {onpresent} />

    {#if app.target && !app.target.standalone}
      <button class="btn btn-ghost" onclick={openGit} aria-label="Git" title="Pull and push with Git">
        <Icon icon="ph:git-branch" />
        <span class="btn-label">Git</span>
      </button>
    {/if}

    <ExportMenu onexport={exportAs} />

    <div class="group relative">
      <button
        class="btn btn-ghost" title="Copy" aria-label="Copy"
      >
        <Icon icon="ph:copy" />
        <span class="btn-label">Copy</span>
      </button>
      <div
        class="menu invisible absolute right-0 top-full z-20 w-32 opacity-0 transition-opacity group-hover:visible group-hover:opacity-100 group-focus-within:visible group-focus-within:opacity-100"
      >
        {#each ["png", "svg"] as format}
          <button
            class="menu-item uppercase"
            onclick={() => copyAs(format)}
          >
            {format}
          </button>
        {/each}
      </div>
    </div>

    {#if (app.target?.cloud_project_id || app.documentLink) && !app.collabIntent}
      <button
        class="btn btn-primary ml-1"
        disabled={app.syncing}
        onclick={() => runSync("sync")}
      >
        <Icon
          icon={app.syncing ? "ph:circle-notch" : "ph:arrows-clockwise"}
          class={app.syncing ? "animate-spin" : ""}
        />
        Sync
      </button>
    {/if}
  {/if}

  {#if app.account}
    <NotificationsBell />
  {/if}

  <button class="icon-btn" onclick={() => (dialogs.current = { kind: "shortcuts" })} aria-label="Keyboard shortcuts" title="Keyboard shortcuts">
    <Icon icon="ph:keyboard" />
  </button>

  <button
    class="icon-btn"
    onclick={() => (dialogs.current = { kind: "settings" })}
    aria-label="Settings"
    title="Settings"
  >
    <Icon icon="ph:gear-six" />
  </button>

  {#if !nativeTitleBar}
    <div class="divider-v ml-1 mr-0"></div>

    <WindowControls />
  {/if}
</header>
