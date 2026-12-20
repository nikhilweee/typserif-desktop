<script lang="ts">
  import { onMount } from "svelte";
  import Preview from "#lib/components/Preview.svelte";
  import type { CompileResult, Diagnostic } from "#lib/ts/api";
  import { loadAppearance } from "#lib/ts/state.svelte";
  import { onVisiblePagesChange } from "#lib/ts/preview/viewport";
  import { listenToEditor, sendToEditor, type EditorMessage, type PreviewJump } from "#lib/ts/preview/preview-window.svelte";

  let compiled = $state.raw<CompileResult | null>(null);
  let diagnostics = $state.raw<Diagnostic[]>([]);
  let compiling = $state(false);
  let jumpTo = $state.raw<PreviewJump | null>(null);

  function handleMessage(message: EditorMessage) {
    if (message.type === "pages") {
      const previous = compiled?.pages ?? [];
      const pages = Array.from({ length: message.count }, (_, index) => message.changed[index] ?? previous[index] ?? "");
      compiled = { pages, sizes: message.sizes, stats: message.stats, diagnostics: [] };
    } else if (message.type === "status") {
      diagnostics = message.diagnostics;
      compiling = message.compiling;
    } else {
      jumpTo = message.jump;
    }
  }

  onMount(() => {
    let stopListening: (() => void) | null = null;
    let unmounted = false;
    loadAppearance();
    window.addEventListener("storage", loadAppearance);
    const stopTracking = onVisiblePagesChange((pages) => sendToEditor({ type: "visible", pages }));

    listenToEditor(handleMessage).then((stop) => {
      if (unmounted) return stop();
      stopListening = stop;
      sendToEditor({ type: "hello" });
    });

    return () => {
      unmounted = true;
      window.removeEventListener("storage", loadAppearance);
      stopTracking();
      stopListening?.();
    };
  });
</script>

<svelte:head>
  <title>Preview</title>
</svelte:head>

<div class="h-screen">
  <Preview
    {compiled}
    {diagnostics}
    {compiling}
    {jumpTo}
    onpageclick={(point) => sendToEditor({ type: "click", point })}
    onopenerror={(error) => sendToEditor({ type: "error", error })}
  />
</div>
