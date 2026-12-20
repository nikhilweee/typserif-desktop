<script lang="ts">
  import Icon from "@iconify/svelte";
  import { untrack } from "svelte";
  import type { Caret, CompileResult, Diagnostic, PagePoint, SelectionBox } from "#lib/ts/api";
  import PageMarkOverlay from "#lib/components/editor/PageMarkOverlay.svelte";
  import type { PageMark } from "#lib/ts/preview/page-marks.svelte";
  import type { PageGesture } from "#lib/ts/preview/preview-typing.svelte";
  import ErrorBar from "#lib/components/ErrorBar.svelte";
  import { trackVisible } from "#lib/ts/preview/viewport";
  import { PreviewPageCache, type PreparedPage } from "#lib/ts/preview-pages";
  import { whenIdle } from "#lib/ts/preview/idle-work";
  import PreviewZoomMenu from "#lib/components/editor/PreviewZoomMenu.svelte";
  import { BASE_PAGE_WIDTH, clampZoom, DEFAULT_PAGE_ASPECT, fittedZoom, steppedZoom, type AvailableSpace, type ZoomMode } from "#lib/ts/preview/preview-zoom";
  import { contentSpace, currentPage, scrollToPage } from "#lib/ts/preview/preview-navigation";

  type JumpTarget = PagePoint & { seq: number };

  interface Props {
    compiled: CompileResult | null;
    diagnostics: Diagnostic[];
    compiling: boolean;
    jumpTo?: JumpTarget | null;
    caret?: Caret | null;
    selection?: SelectionBox[];
    marks?: PageMark[];
    onpageclick?: (point: PagePoint, gesture: PageGesture) => void;
    onpagedrag?: (start: PagePoint, end: PagePoint) => void;
    oncommentclick?: (threadId: string) => void;
    onopenerror?: (error: Diagnostic) => void;
    onvisiblepages?: (pages: number[]) => void;
  }

  let { compiled, diagnostics, compiling, jumpTo = null, caret = null, selection = [], marks = [], onpageclick, onpagedrag, oncommentclick, onopenerror, onvisiblepages }: Props = $props();

  const MARKER_DURATION_MS = 900;
  const NEAR_AT_START = new Set([1, 2, 3]);
  const pageCache = new PreviewPageCache();
  let nearPages = $state.raw(NEAR_AT_START);
  let preparedRevision = $state(0);
  let shownPages: PreparedPage[] = [];

  let zoomMode = $state<ZoomMode>("auto");
  let manualZoom = $state(1);
  let space = $state<AvailableSpace>({ width: 0, height: 0 });
  let pageNumber = $state(0);
  let viewport: HTMLDivElement;
  let pageCheckQueued = false;
  let marker = $state<JumpTarget | null>(null);
  let markerTimer: ReturnType<typeof setTimeout> | undefined;

  const errors = $derived(diagnostics.filter((d) => d.severity === "error"));
  const rawPages = $derived(compiled?.pages ?? []);
  const pages = $derived.by(() => {
    void preparedRevision;
    shownPages = pageCache.show(rawPages, compiled?.sizes ?? [], (page) => nearPages.has(page), shownPages);
    return shownPages;
  });
  const pageCount = $derived(pages.length);
  const pageAspect = $derived(pages[0]?.size ? pages[0].size.height / pages[0].size.width : DEFAULT_PAGE_ASPECT);
  const zoom = $derived(zoomMode === "manual" ? manualZoom : clampZoom(fittedZoom(zoomMode, space, pageAspect)));

  $effect(() => {
    if (!viewport) return;
    const observer = new ResizeObserver(() => (space = contentSpace(viewport)));
    observer.observe(viewport);
    return () => observer.disconnect();
  });

  $effect(() => {
    void pages;
    if (pageCache.hasAll(rawPages)) return;
    return whenIdle((hasTime) => {
      if (pageCache.prepareSome(rawPages, hasTime) > 0) preparedRevision++;
    });
  });

  $effect(() => {
    if (!viewport || pageCount === 0) return;
    const near = new Set<number>();
    const observer = new IntersectionObserver(
      (entries) => {
        for (const entry of entries) {
          const page = Number((entry.target as HTMLElement).dataset.page);
          if (entry.isIntersecting) near.add(page);
          else near.delete(page);
        }
        nearPages = new Set(near);
        onvisiblepages?.([...near].sort((first, second) => first - second));
      },
      { root: viewport, rootMargin: "50% 0px" },
    );
    for (const element of viewport.querySelectorAll<HTMLElement>("[data-page]")) observer.observe(element);
    return () => observer.disconnect();
  });

  $effect(() => {
    void pages.length;
    void zoom;
    queuePageCheck();
  });

  function queuePageCheck() {
    if (pageCheckQueued) return;
    pageCheckQueued = true;
    requestAnimationFrame(() => {
      pageCheckQueued = false;
      if (viewport) pageNumber = pages.length > 0 ? currentPage(viewport) : 0;
    });
  }

  function setManualZoom(value: number) {
    manualZoom = clampZoom(value);
    zoomMode = "manual";
  }

  function goToPage(target: number) {
    if (viewport && pages.length > 0) scrollToPage(viewport, Math.min(pages.length, Math.max(1, target)));
  }

  $effect(() => {
    if (jumpTo) untrack(() => scrollToPoint(jumpTo!));
  });

  function scrollToPoint(target: JumpTarget) {
    const page = viewport?.querySelector<HTMLElement>(`[data-page="${target.page}"]`);
    if (!page) return;
    const pageRect = page.getBoundingClientRect();
    const viewRect = viewport.getBoundingClientRect();
    viewport.scrollTo({
      top: viewport.scrollTop + pageRect.top - viewRect.top + target.y * pageRect.height - viewport.clientHeight / 2,
      left: viewport.scrollLeft + pageRect.left - viewRect.left + target.x * pageRect.width - viewport.clientWidth / 2,
      behavior: "smooth",
    });
    marker = target;
    clearTimeout(markerTimer);
    markerTimer = setTimeout(() => (marker = null), MARKER_DURATION_MS);
  }

  const DRAG_DISTANCE = 4;
  let dragStart: { point: PagePoint; clientX: number; clientY: number } | null = null;
  let dragged = false;
  let caretElement = $state<HTMLElement | null>(null);
  let caretPosition = $derived(caret ? `${caret.page}:${caret.x}:${caret.y}` : "");

  $effect(() => {
    if (caretPosition) caretElement?.scrollIntoView({ block: "nearest", inline: "nearest" });
  });

  function pointOnPage(event: MouseEvent, element: Element): PagePoint {
    const rect = element.getBoundingClientRect();
    return {
      page: Number((element as HTMLElement).dataset.page),
      x: (event.clientX - rect.left) / rect.width,
      y: (event.clientY - rect.top) / rect.height
    };
  }

  function startDrag(event: MouseEvent) {
    dragged = false;
    if (!onpagedrag || event.button !== 0 || (event.target as Element).closest("a")) return;
    event.preventDefault();
    dragStart = { point: pointOnPage(event, event.currentTarget as Element), clientX: event.clientX, clientY: event.clientY };
  }

  function drag(event: MouseEvent) {
    if (!dragStart || !onpagedrag) return;
    if (!dragged && Math.hypot(event.clientX - dragStart.clientX, event.clientY - dragStart.clientY) < DRAG_DISTANCE) return;
    const pageElement = document.elementFromPoint(event.clientX, event.clientY)?.closest("[data-page]");
    if (!pageElement || !viewport.contains(pageElement)) return;
    dragged = true;
    onpagedrag(dragStart.point, pointOnPage(event, pageElement));
  }

  function commentAt(point: PagePoint): string | null {
    for (const mark of marks) {
      if (mark.kind !== "comment") continue;
      const isInside = mark.boxes.some(
        (box) => box.page === point.page && point.x >= box.x && point.x <= box.x + box.width && point.y >= box.y && point.y <= box.y + box.height
      );
      if (isInside) return mark.threadId;
    }
    return null;
  }

  function pageClick(event: MouseEvent) {
    if (dragged) return;
    if (!onpageclick || !window.getSelection()?.isCollapsed) return;
    if ((event.target as Element).closest("a")) return;
    const point = pointOnPage(event, event.currentTarget as Element);
    const threadId = event.detail === 1 && !event.shiftKey ? commentAt(point) : null;
    if (threadId) oncommentclick?.(threadId);
    onpageclick(point, { extend: event.shiftKey, clicks: event.detail });
  }
</script>

<svelte:window onmousemove={drag} onmouseup={() => (dragStart = null)} />

<div class="flex h-full flex-col bg-[var(--color-canvas)]">
  <div
    class="bar gap-2 pl-3 pr-1.5 text-xs"
  >
    <Icon icon="ph:eye" class="text-sm text-[var(--color-ink-subtle)]" />
    <span class="text-[var(--color-ink-muted)]">
      {#if compiled}
        {compiled.stats.pages} {compiled.stats.pages === 1 ? "page" : "pages"} · {compiled.stats.words} {compiled.stats.words === 1 ? "word" : "words"}
      {:else}
        Preview
      {/if}
    </span>

    <div class="flex-1"></div>

    {#if compiling}
      <Icon icon="ph:circle-notch" class="animate-spin text-[var(--color-accent)]" />
    {/if}

    {#if pages.length > 1}
      <button class="icon-btn icon-btn-sm" onclick={() => goToPage(pageNumber - 1)} disabled={pageNumber <= 1} aria-label="Previous page">
        <Icon icon="ph:caret-up" />
      </button>
      <span class="whitespace-nowrap text-[11px] tabular-nums text-[var(--color-ink-muted)]">{pageNumber} / {pages.length}</span>
      <button class="icon-btn icon-btn-sm" onclick={() => goToPage(pageNumber + 1)} disabled={pageNumber >= pages.length} aria-label="Next page">
        <Icon icon="ph:caret-down" />
      </button>
      <div class="divider-v"></div>
    {/if}
    <PreviewZoomMenu
      {zoom}
      mode={zoomMode}
      onmode={(mode) => (zoomMode = mode)}
      onzoom={setManualZoom}
      onstep={(direction) => setManualZoom(steppedZoom(zoom, direction))}
    />
  </div>

  <div bind:this={viewport} onscroll={queuePageCheck} data-preview-viewport class="scroll-thin flex-1 overflow-auto px-8 py-6">
    {#if pages.length > 0}
      <div
        class="mx-auto flex flex-col items-center gap-6"
        style="width: {Math.round(zoom * BASE_PAGE_WIDTH)}px; max-width: none;"
      >
        {#each pages as page, index}
          <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
          <div
            data-page={index + 1}
            use:trackVisible={index + 1}
            onmousedown={startDrag}
            onclick={pageClick}
            class="preview-page relative w-full overflow-hidden rounded-sm bg-white shadow-lg ring-1 ring-black/5"
            class:sized={page.size !== null}
            class:cursor-text={onpagedrag !== undefined}
            style={page.size ? `aspect-ratio: ${page.size.width} / ${page.size.height};` : page.svg ? "" : "aspect-ratio: 210 / 297;"}
          >
            {@html page.svg}
            <PageMarkOverlay {marks} page={index + 1} />
            {#each selection as box}
              {#if box.page === index + 1}
                <span
                  class="typing-selection"
                  style="left: {box.x * 100}%; top: {box.y * 100}%; width: {box.width * 100}%; height: {box.height * 100}%;"
                ></span>
              {/if}
            {/each}
            {#if caret?.page === index + 1}
              <span
                bind:this={caretElement}
                class="typing-caret"
                class:warning={errors.length > 0}
                style="left: {caret.x * 100}%; top: {caret.y * 100}%; height: {caret.height * 100}%;"
              ></span>
            {/if}
            {#if marker?.page === index + 1}
              {#key marker.seq}
                <span class="jump-marker" style="left: {marker.x * 100}%; top: {marker.y * 100}%;"></span>
              {/key}
            {/if}
          </div>
        {/each}
      </div>
    {:else}
      <div
        class="empty-state h-full"
      >
        <Icon icon="ph:file-dashed" class="text-3xl" />
        <p class="text-sm">
          {errors.length > 0 ? "Fix the errors below to see a preview" : "Nothing to preview yet"}
        </p>
      </div>
    {/if}
  </div>

  <ErrorBar {errors} onopen={onopenerror} />
</div>

<style>
  .preview-page.sized {
    content-visibility: auto;
  }

  .typing-selection {
    position: absolute;
    background: color-mix(in srgb, var(--color-accent) 30%, transparent);
    pointer-events: none;
  }

  .typing-caret {
    scroll-margin: 4rem;
    position: absolute;
    width: 2px;
    margin-left: -1px;
    background: var(--color-accent);
    pointer-events: none;
    animation: typing-caret 1s step-end infinite;
  }

  .typing-caret.warning {
    background: var(--color-danger);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--color-danger) 30%, transparent);
    animation: none;
  }

  @keyframes typing-caret {
    50% { opacity: 0; }
  }

  .jump-marker {
    position: absolute;
    width: 1.5rem;
    height: 1.5rem;
    margin: -0.75rem 0 0 -0.75rem;
    border-radius: 9999px;
    background: var(--color-accent);
    pointer-events: none;
    animation: jump-marker 900ms ease-out forwards;
  }

  @keyframes jump-marker {
    from { opacity: 0.6; transform: scale(0.5); }
    to { opacity: 0; transform: scale(2); }
  }
</style>
