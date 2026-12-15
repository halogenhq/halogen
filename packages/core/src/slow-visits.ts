import { router, type PendingVisit } from '@inertiajs/core';

// In milliseconds, before the layout swaps the page that the visit leaves for a skeleton.
export const SLOW_VISIT_DELAY = 300;

// A write shows its own progress, a prefetch, async or partial reload stays on the page, and an instant visit renders
// its page at once.
export function awaitsAnotherPage(visit: PendingVisit, location: Pick<Location, 'pathname'>): boolean {
    return (
        visit.method === 'get' &&
        !visit.prefetch &&
        !visit.async &&
        visit.only.length === 0 &&
        !visit.component &&
        visit.url.pathname !== location.pathname
    );
}

// A visit that another one supersedes is forgotten for it. Returns the function that stops.
export function watchSlowVisits(onSlow: (slow: boolean) => void, delay = SLOW_VISIT_DELAY): () => void {
    let pending: PendingVisit | undefined;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const stopStart = router.on('start', (event) => {
        const { visit } = event.detail;
        if (!awaitsAnotherPage(visit, window.location)) return;
        clearTimeout(timer);
        pending = visit;
        timer = setTimeout(() => onSlow(true), delay);
    });
    const stopFinish = router.on('finish', (event) => {
        if (event.detail.visit !== pending) return;
        clearTimeout(timer);
        pending = undefined;
        onSlow(false);
    });
    return () => {
        clearTimeout(timer);
        stopStart();
        stopFinish();
    };
}
