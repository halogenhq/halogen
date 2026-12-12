import { router, type PendingVisit } from '@inertiajs/core';

/** How long a visit to another page runs before the layout swaps the page it leaves for a skeleton, in milliseconds. */
export const SLOW_VISIT_DELAY = 300;

/**
 * Whether `visit` leaves the page at `location` for another one that Inertia can't render until the server answers: a
 * `GET` to another path that is no prefetch, async or partial reload, and no instant visit, which renders its page at
 * once. A write, whose form shows its own progress, isn't one.
 */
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

/**
 * Calls `onSlow(true)` once a visit to another page has run for `delay` milliseconds, and `onSlow(false)` as it
 * finishes, lands or fails. A visit that another one supersedes is forgotten for it. Returns the function that stops.
 */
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
