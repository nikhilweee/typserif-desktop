<script lang="ts">
  import { onMount, untrack } from "svelte";
  import Icon from "@iconify/svelte";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import * as api from "#lib/ts/api";
  import { openCloudSpace } from "#lib/ts/cloud-spaces";
  import { cloudStars } from "#lib/ts/cloud-stars.svelte";
  import { library } from "#lib/ts/library.svelte";
  import { app, browseTo } from "#lib/ts/state.svelte";
  import { teamColor, teamIcon } from "#lib/ts/team-icons";
  import AccountMenu from "./sidebar/AccountMenu.svelte";
  import SidebarCloudStars from "./sidebar/SidebarCloudStars.svelte";
  import SidebarItem from "./sidebar/SidebarItem.svelte";
  import SidebarLibrary from "./sidebar/SidebarLibrary.svelte";
  import SidebarStorage from "./sidebar/SidebarStorage.svelte";
  import SidebarShortcuts from "./SidebarShortcuts.svelte";

  interface Props {
    onsettings: () => void;
    onsignin: () => void;
    oncloneproject: (projectId: string, name: string) => void;
  }

  let { onsettings, onsignin, oncloneproject }: Props = $props();

  const COLLAPSED_KEY = "typst-desktop-browser-sidebar-collapsed";
  const UNIVERSE_URL = "https://typst.app/universe/";

  function readCollapsed() {
    try {
      return localStorage.getItem(COLLAPSED_KEY) === "true";
    } catch {
      return false;
    }
  }

  let collapsed = $state(readCollapsed());
  let version = $state("");

  const inWorkspace = $derived(app.scope === "local" && !app.currentDir.startsWith("shortcut:"));
  const inPersonalCloud = $derived(app.scope === "cloud" && app.cloudSpace === null);

  onMount(async () => {
    version = await api.appInfo().then((info) => info.version).catch(() => "");
  });

  $effect(() => {
    void app.account;
    void app.linkedDocuments;
    untrack(() => cloudStars.refresh());
  });

  function toggleCollapsed() {
    collapsed = !collapsed;
    try {
      localStorage.setItem(COLLAPSED_KEY, String(collapsed));
    } catch {}
  }

  function openWorkspace() {
    app.scope = "local";
    browseTo("");
  }
</script>

{#snippet groupLabel(label: string)}
  {#if collapsed}
    <div class="mx-1.5 mb-1.5 h-px bg-[var(--color-line)]"></div>
  {:else}
    <p class="px-2 pb-1 text-[10px] font-semibold uppercase tracking-wider text-[var(--color-ink-subtle)]">{label}</p>
  {/if}
{/snippet}

<aside
  class="flex shrink-0 flex-col border-r border-[var(--color-line)] bg-[var(--color-surface)] transition-[width] duration-200
    {collapsed ? 'w-12' : 'w-56'}"
>
  <div class={collapsed ? "p-1.5" : "px-2 pb-1 pt-2"}>
    <button class="btn btn-primary h-8 w-full text-[13px] {collapsed ? 'px-0' : ''}" title="New document or project" aria-label="New" onclick={() => (app.scope = "templates")}>
      <Icon icon="ph:plus" class="text-base" />
      {#if !collapsed}New{/if}
    </button>
  </div>

  <nav class="scroll-thin flex-1 space-y-3 overflow-y-auto overflow-x-hidden {collapsed ? 'p-1.5' : 'p-2'}">
    <div class="space-y-px">
      {@render groupLabel("This computer")}
      <SidebarItem label="Workspace" icon="ph:house" {collapsed} active={inWorkspace} onclick={openWorkspace} />
      <SidebarShortcuts {collapsed} />
    </div>

    {#if library.starred.length > 0 || cloudStars.items.length > 0}
      <div class="space-y-px">
        {@render groupLabel("Starred")}
        <SidebarLibrary items={library.starred} {collapsed} />
        <SidebarCloudStars {collapsed} {oncloneproject} />
      </div>
    {/if}

    {#if library.recent.length > 0 && !collapsed}
      <div class="space-y-px">
        {@render groupLabel("Recent")}
        <SidebarLibrary items={library.recent} {collapsed} />
      </div>
    {/if}

    {#if app.account}
      <div class="space-y-px">
        {@render groupLabel("Cloud")}
        <SidebarItem label="Home" icon="ph:cloud" {collapsed} active={inPersonalCloud && app.cloudFolder !== "shared"} onclick={() => openCloudSpace(null)} />
        <SidebarItem label="Shared" icon="ph:users-three" {collapsed} active={inPersonalCloud && app.cloudFolder === "shared"} onclick={() => openCloudSpace(null, "shared")} />
        <SidebarItem label="Trash" icon="ph:trash" {collapsed} active={app.scope === "trash"} onclick={() => (app.scope = "trash")} />
      </div>
      {#if app.cloudSpaces.length > 0}
        <div class="space-y-px">
          {@render groupLabel("Teams")}
          {#each app.cloudSpaces as space (space.id)}
            <SidebarItem
              label={space.name}
              icon={teamIcon(space)}
              color={teamColor(space)}
              {collapsed}
              title={space.description || space.name}
              active={app.scope === "cloud" && app.cloudSpace === space.id}
              onclick={() => openCloudSpace(space.id)}
            />
          {/each}
        </div>
      {/if}
    {/if}

    <div class="space-y-px">
      {@render groupLabel("Library")}
      <SidebarItem label="Packages" icon="ph:package" {collapsed} active={app.scope === "packages"} onclick={() => (app.scope = "packages")} />
      <SidebarItem label="Fonts" icon="ph:text-aa" {collapsed} active={app.scope === "fonts"} onclick={() => (app.scope = "fonts")} />
      <SidebarItem label="References" icon="ph:quotes" {collapsed} active={app.scope === "references"} onclick={() => (app.scope = "references")} />
      <SidebarItem label="Typst Universe" icon="ph:planet" {collapsed} trailingIcon="ph:arrow-square-out" onclick={() => openUrl(UNIVERSE_URL)} />
    </div>
  </nav>

  <div class="flex flex-col border-t border-[var(--color-line)] {collapsed ? 'gap-1.5 p-1.5' : 'gap-2 px-2 py-3'}">
    <SidebarStorage {collapsed} />
    <AccountMenu {collapsed} {onsettings} {onsignin} />
    <div class="flex items-center gap-1 {collapsed ? 'flex-col' : 'pl-1'}">
      {#if !collapsed}
        <span class="flex-1 text-[11px] text-[var(--color-ink-subtle)]">{version ? `v${version}` : ""}</span>
      {/if}
      <button class="icon-btn" title={collapsed ? "Expand sidebar" : "Collapse sidebar"} aria-label={collapsed ? "Expand sidebar" : "Collapse sidebar"} aria-expanded={!collapsed} onclick={toggleCollapsed}>
        <Icon icon="ph:sidebar-simple" class="text-base" />
      </button>
    </div>
  </div>
</aside>
