import type { Awareness } from "y-protocols/awareness";

const VERSION_FIELDS = ["serverReviewVersion", "reviewVersion"] as const;
const REFRESH_DELAY_MS = 250;

function reviewVersions(awareness: Awareness) {
  const versions = new Map<string, unknown>();
  awareness.getStates().forEach((state, clientId) => {
    if (clientId === awareness.clientID) return;
    for (const field of VERSION_FIELDS) {
      if (state[field] !== undefined) versions.set(`${clientId}:${field}`, state[field]);
    }
  });
  return versions;
}

function isNews(key: string, version: unknown, known: Map<string, unknown>) {
  if (known.has(key)) return known.get(key) !== version;
  return key.endsWith(":serverReviewVersion");
}

export function watchReviewChanges(awareness: Awareness, refresh: () => void) {
  const known = reviewVersions(awareness);
  let timer: ReturnType<typeof setTimeout> | undefined;

  function check() {
    let changed = false;
    for (const [key, version] of reviewVersions(awareness)) {
      if (isNews(key, version, known)) changed = true;
      known.set(key, version);
    }
    if (!changed) return;
    clearTimeout(timer);
    timer = setTimeout(refresh, REFRESH_DELAY_MS);
  }

  awareness.on("change", check);
  return () => {
    clearTimeout(timer);
    awareness.off("change", check);
  };
}
