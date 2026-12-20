<script lang="ts">
  import { onMount } from "svelte";
  import LatexEngineCard from "./LatexEngineCard.svelte";
  import SettingsCard from "./SettingsCard.svelte";
  import SettingsHeader from "./SettingsHeader.svelte";
  import SettingsRow from "./SettingsRow.svelte";
  import ToggleSwitch from "./ToggleSwitch.svelte";
  import UpdatesCard from "./UpdatesCard.svelte";
  import { setKeepInTray, setLaunchAtLogin, setMinimizeOnClose, systemOptions, type SystemOptions, quickCaptureEnabled, setQuickCapture } from "#lib/ts/system-options";

  let options = $state<SystemOptions | null>(null);
  let problem = $state("");

  async function refresh() {
    options = await systemOptions();
  }

  async function change(action: Promise<void>) {
    problem = "";
    try {
      await action;
    } catch (error) {
      problem = String(error);
    }
    await refresh().catch((error) => (problem = String(error)));
  }

  let quickCapture = $state(true);

  onMount(() => {
    quickCaptureEnabled().then((enabled) => (quickCapture = enabled)).catch(() => {});
    refresh().catch((error) => (problem = String(error)));
  });
</script>

<SettingsHeader title="System" description="How the app runs on this computer. Changes here apply right away." icon="ph:desktop-tower" />
<div class="flex flex-col gap-4">
  <SettingsCard>
    {#if options}
      <SettingsRow label="Keep running in the tray" description="Closing the window hides it, so cloud sync keeps running. Quit from the tray icon.">
        <ToggleSwitch label="Keep running in the tray" checked={options.keep_in_tray} onchange={(value) => change(setKeepInTray(value))} />
      </SettingsRow>
      <SettingsRow label="Minimize instead of closing" description="Closing the window minimizes it to the taskbar. Close it again from the taskbar to quit. The tray option above wins when both are on.">
        <ToggleSwitch label="Minimize instead of closing" checked={options.minimize_on_close} onchange={(value) => change(setMinimizeOnClose(value))} />
      </SettingsRow>
      <SettingsRow label="Quick note shortcut" description="Press Ctrl+Alt+N (Cmd+Option+N on a Mac) anywhere to write a quick note. The tray menu has Quick note too.">
        <ToggleSwitch label="Quick note shortcut" checked={quickCapture} onchange={(value) => change(setQuickCapture(value).then(() => { quickCapture = value; }))} />
      </SettingsRow>
      <SettingsRow label="Launch at login" description="Starts the app when you sign in. It starts hidden if it keeps running in the tray.">
        <ToggleSwitch label="Launch at login" checked={options.launch_at_login} onchange={(value) => change(setLaunchAtLogin(value))} />
      </SettingsRow>
    {/if}
  </SettingsCard>
  <UpdatesCard />
  <LatexEngineCard />
  {#if problem}
    <p class="text-xs text-[var(--color-danger)]" role="alert">{problem}</p>
  {/if}
</div>
