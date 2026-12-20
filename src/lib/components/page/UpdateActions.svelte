<script lang="ts">
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { updates, type AvailableUpdate } from "#lib/ts/updates.svelte";

  let { update }: { update: AvailableUpdate } = $props();

  const label = $derived.by(() => {
    if (updates.step === "downloading") return `Downloading ${updates.percent}%`;
    if (updates.step === "installing") return "Installing...";
    return "Restart and update";
  });
</script>

{#if update.can_install}
  <button class="btn btn-primary h-7 tabular-nums" disabled={updates.busy} onclick={() => updates.restartAndUpdate()}>{label}</button>
{:else}
  <button class="btn btn-primary h-7" onclick={() => openUrl(update.page)}>Open download page</button>
{/if}
