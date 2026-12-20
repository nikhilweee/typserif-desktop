<script lang="ts">
  import Icon from "@iconify/svelte";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import UpdateActions from "./UpdateActions.svelte";
  import { updates } from "#lib/ts/updates.svelte";
</script>

{#if updates.available && updates.showsNotice}
  {@const update = updates.available}
  <div class="flex shrink-0 items-center gap-3 border-b border-[var(--color-line)] bg-[var(--color-surface)] px-4 py-2 text-xs" role="status">
    <Icon icon="ph:arrow-circle-up" class="shrink-0 text-base text-[var(--color-accent)]" />
    <span class="shrink-0 font-medium">Version {update.version} is available</span>
    <button class="shrink-0 text-[var(--color-accent)] hover:underline" onclick={() => openUrl(update.page)}>What's new</button>
    <span class="min-w-0 flex-1 truncate text-[var(--color-danger)]" title={updates.problem}>{updates.problem}</span>
    {#if !updates.busy}
      <button class="btn btn-ghost h-7" onclick={() => updates.later()}>Later</button>
    {/if}
    <UpdateActions {update} />
  </div>
{/if}
