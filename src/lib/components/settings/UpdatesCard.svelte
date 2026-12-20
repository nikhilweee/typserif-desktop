<script lang="ts">
  import { onMount } from "svelte";
  import UpdateActions from "#lib/components/page/UpdateActions.svelte";
  import SettingsCard from "./SettingsCard.svelte";
  import SettingsRow from "./SettingsRow.svelte";
  import ToggleSwitch from "./ToggleSwitch.svelte";
  import { appInfo } from "#lib/ts/api";
  import { automaticUpdateChecks, setAutomaticUpdateChecks, updates } from "#lib/ts/updates.svelte";

  let checksAutomatically = $state(true);
  let version = $state("");
  let problem = $state("");

  const description = $derived.by(() => {
    if (updates.available) return `Version ${updates.available.version} is available. You have ${version}.`;
    if (updates.upToDate) return `Version ${version} is the latest.`;
    return `You have version ${version}.`;
  });

  async function changeAutomaticChecks(enabled: boolean) {
    problem = "";
    try {
      await setAutomaticUpdateChecks(enabled);
      checksAutomatically = enabled;
    } catch (error) {
      problem = String(error);
    }
  }

  onMount(() => {
    appInfo().then((info) => (version = info.version)).catch(() => {});
    automaticUpdateChecks().then((enabled) => (checksAutomatically = enabled)).catch(() => {});
  });
</script>

<SettingsCard title="Updates">
  <SettingsRow label="Typserif Desktop" {description}>
    {#if updates.available}
      <UpdateActions update={updates.available} />
    {:else}
      <button class="btn btn-secondary h-8" disabled={updates.busy} onclick={() => updates.check()}>{updates.step === "checking" ? "Checking..." : "Check for updates"}</button>
    {/if}
  </SettingsRow>
  <SettingsRow label="Check automatically" description="Looks for a new version on GitHub when the app starts and every 6 hours. Nothing is installed until you choose to.">
    <ToggleSwitch label="Check for updates automatically" checked={checksAutomatically} onchange={changeAutomaticChecks} />
  </SettingsRow>
</SettingsCard>
{#if problem || updates.problem}
  <p class="text-xs text-[var(--color-danger)]" role="alert">{problem || updates.problem}</p>
{/if}
