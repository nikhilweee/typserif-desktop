type Save = () => Promise<void>;

const savers = new Set<Save>();

export function trackUnsavedWork(save: Save) {
  savers.add(save);
  return () => {
    savers.delete(save);
  };
}

export async function saveTrackedWork() {
  for (const save of [...savers]) await save();
}
