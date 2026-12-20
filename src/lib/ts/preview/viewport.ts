const FIRST_PAGES = [1, 2, 3];
const visible = new Set<number>();
let remoteVisible: number[] = [];
let changeHandler: ((pages: number[]) => void) | null = null;

function sortedVisible(): number[] {
  return [...visible].sort((first, second) => first - second);
}

export function visiblePages(): number[] {
  const pages = [...sortedVisible(), ...remoteVisible];
  return pages.length > 0 ? pages : FIRST_PAGES;
}

export function setRemoteVisiblePages(pages: number[]) {
  remoteVisible = pages;
}

export function onVisiblePagesChange(handler: (pages: number[]) => void) {
  changeHandler = handler;
  return () => {
    changeHandler = null;
  };
}

export function trackVisible(node: HTMLElement, page: number) {
  const observer = new IntersectionObserver((entries) => {
    if (entries[entries.length - 1].isIntersecting) visible.add(page);
    else visible.delete(page);
    changeHandler?.(sortedVisible());
  });
  observer.observe(node);
  return {
    destroy() {
      observer.disconnect();
      visible.delete(page);
    },
  };
}
