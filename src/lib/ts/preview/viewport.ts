const FIRST_PAGES = [1, 2, 3];
const visible = new Set<number>();
let remoteVisible: number[] = [];
const changeHandlers = new Set<(pages: number[]) => void>();

function sortedVisible(): number[] {
  return [...visible].sort((first, second) => first - second);
}

function announceChange() {
  for (const handler of changeHandlers) handler(sortedVisible());
}

export function visiblePages(): number[] {
  const pages = [...sortedVisible(), ...remoteVisible];
  return pages.length > 0 ? pages : FIRST_PAGES;
}

export function setRemoteVisiblePages(pages: number[]) {
  remoteVisible = pages;
  announceChange();
}

export function onVisiblePagesChange(handler: (pages: number[]) => void) {
  changeHandlers.add(handler);
  return () => {
    changeHandlers.delete(handler);
  };
}

export function trackVisible(node: HTMLElement, page: number) {
  const observer = new IntersectionObserver((entries) => {
    if (entries[entries.length - 1].isIntersecting) visible.add(page);
    else visible.delete(page);
    announceChange();
  });
  observer.observe(node);
  return {
    destroy() {
      observer.disconnect();
      visible.delete(page);
    },
  };
}
