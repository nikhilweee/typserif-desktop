const FALLBACK_DELAY_MS = 50;
const LONGEST_WAIT_MS = 1000;
const BUDGET_MS = 8;

export function whenIdle(work: (hasTime: () => boolean) => void) {
  const runFor = (deadline?: IdleDeadline) => {
    const started = performance.now();
    work(() => (deadline ? deadline.timeRemaining() > 0 : performance.now() - started < BUDGET_MS));
  };
  if (typeof requestIdleCallback === "function") {
    const handle = requestIdleCallback(runFor, { timeout: LONGEST_WAIT_MS });
    return () => cancelIdleCallback(handle);
  }
  const timer = setTimeout(() => runFor(), FALLBACK_DELAY_MS);
  return () => clearTimeout(timer);
}
