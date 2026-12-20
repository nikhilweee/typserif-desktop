<script lang="ts">
  import { onMount } from "svelte";
  import type { CompileResult, Diagnostic, PagePoint } from "#lib/ts/api";
  import { setRemoteVisiblePages } from "#lib/ts/preview/viewport";
  import {
    closePreviewWindow,
    listenToPreviewWindow,
    openPreviewWindow,
    previewWindow,
    sendToPreviewWindow,
    type PreviewJump,
    type PreviewWindowMessage,
  } from "#lib/ts/preview/preview-window.svelte";

  let {
    title,
    compiled,
    diagnostics,
    compiling,
    jumpTo,
    onpageclick,
    onopenerror,
  }: {
    title: string;
    compiled: CompileResult | null;
    diagnostics: Diagnostic[];
    compiling: boolean;
    jumpTo: PreviewJump | null;
    onpageclick: (point: PagePoint) => void;
    onopenerror: (error: Diagnostic) => void;
  } = $props();

  let connected = $state(false);
  let sentPages: string[] = [];

  function sendPages() {
    if (!connected || !compiled) return;
    const pages = compiled.pages;
    const changed: Record<number, string> = {};
    pages.forEach((page, index) => {
      if (page !== sentPages[index]) changed[index] = page;
    });
    sentPages = [...pages];
    sendToPreviewWindow({ type: "pages", count: pages.length, changed, sizes: $state.snapshot(compiled.sizes ?? []), stats: $state.snapshot(compiled.stats) });
  }

  function sendStatus() {
    if (connected) sendToPreviewWindow({ type: "status", diagnostics: $state.snapshot(diagnostics), compiling });
  }

  function handleMessage(message: PreviewWindowMessage) {
    if (message.type === "hello") {
      sentPages = [];
      connected = true;
      sendPages();
      sendStatus();
    } else if (message.type === "click") onpageclick(message.point);
    else if (message.type === "error") onopenerror(message.error);
    else setRemoteVisiblePages(message.pages);
  }

  $effect(sendPages);
  $effect(sendStatus);
  $effect(() => {
    if (connected && jumpTo) sendToPreviewWindow({ type: "jump", jump: { ...jumpTo } });
  });

  onMount(() => {
    const stops: (() => void)[] = [];
    let unmounted = false;
    const keep = (stop: () => void) => (unmounted ? stop() : stops.push(stop));
    const closed = () => {
      if (!unmounted) previewWindow.open = false;
    };

    listenToPreviewWindow(handleMessage)
      .then(async (stop) => {
        keep(stop);
        if (!unmounted) keep(await openPreviewWindow(title, closed));
        if (unmounted) await closePreviewWindow();
      })
      .catch(closed);

    return () => {
      unmounted = true;
      previewWindow.open = false;
      stops.forEach((stop) => stop());
      setRemoteVisiblePages([]);
      closePreviewWindow().catch(() => {});
    };
  });
</script>
