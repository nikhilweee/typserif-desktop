<script lang="ts">
  import { onDestroy, untrack } from "svelte";
  import Icon from "@iconify/svelte";
  import Preview from "../Preview.svelte";
  import { CloudPreview } from "#lib/ts/cloud-preview.svelte";
  import { app } from "#lib/ts/state.svelte";

  interface PreviewItem {
    kind: "document" | "project";
    id: string;
    name: string;
  }

  let { item, onclose }: { item: PreviewItem; onclose: () => void } = $props();

  const preview = untrack(
    () => new CloudPreview(app.settings?.server_url ?? "", app.settings?.device_token ?? "", item.kind, item.id),
  );

  onDestroy(() => preview.close());
</script>

<svelte:window onkeydown={(event) => event.key === "Escape" && onclose()} />

<div class="fixed inset-0 z-50 flex bg-[var(--backdrop)] p-6" role="dialog" aria-modal="true" aria-label={`Preview of ${item.name}`}>
  <div class="card flex min-h-0 flex-1 flex-col overflow-hidden shadow-2xl">
    <div class="bar gap-2 pl-3">
      <Icon icon="ph:cloud" class="text-sm text-[var(--color-accent)]" />
      <span class="min-w-0 truncate text-xs font-medium">{item.name}</span>
      <span class="flex-1 text-xs text-[var(--color-ink-muted)]">{preview.connected ? "Live, read only" : preview.refused ? "" : "Connecting..."}</span>
      <button class="icon-btn" onclick={onclose} aria-label="Close preview" title="Close preview"><Icon icon="ph:x" /></button>
    </div>
    {#if preview.refused}
      <div class="empty-state flex-1">
        <Icon icon="ph:cloud-slash" class="text-3xl" />
        <p class="text-sm">The preview could not be opened. You may be offline or no longer have access, or the server needs an update.</p>
      </div>
    {:else}
      <div class="min-h-0 flex-1">
        <Preview compiled={preview.compiled} diagnostics={preview.diagnostics} compiling={preview.compiled === null} onvisiblepages={(pages) => preview.lookAt(pages)} />
      </div>
    {/if}
  </div>
</div>
