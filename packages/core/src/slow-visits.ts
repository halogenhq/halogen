import { router, type PendingVisit } from '@inertiajs/core';

// In milliseconds, before the layout swaps the page that the visit leaves for a skeleton.
export const SLOW_VISIT_DELAY = 300;

// A visit that brings a whole page: a write, a prefetch, and an async or partial reload stay on the page.
/** @internal */
export function isPageVisit(visit: PendingVisit): boolean {
    return (
        visit.method === 'get' &&
        !visit.prefetch &&
        !visit.async &&
        [visit.only, visit.except, visit.reset].every((props) => props.length === 0)
    );
}

// A page visit to another path, but an instant one, which renders its page at once.
export function awaitsAnotherPage(visit: PendingVisit, location: Pick<Location, 'pathname'>): boolean {
    return isPageVisit(visit) && !visit.component && visit.url.pathname !== location.pathname;
}

// Tells the address, as a page's own `url` writes it, that a visit to another page is on its way to, and `undefined` once
// it lands, fails or gives way to another. A link's click can take over the prefetch that its hover sent, which starts
// and finishes no visit, so it follows the click from `before`. Returns the function that stops.
/** @internal */
export function watchPageVisits(onVisit: (url: string | undefined) => void): () => void {
    let pending: string | undefined;
    const follow = (visit?: PendingVisit) => {
        if (!visit && pending === undefined) return;
        pending = visit?.id;
        onVisit(visit && visit.url.pathname + visit.url.search);
    };
    const stops = [
        router.on('before', (event) => {
            const { visit } = event.detail;
            if (visit.async || visit.prefetch) return;
            const awaited = awaitsAnotherPage(visit, window.location) ? visit : undefined;
            // Another listener may still refuse the visit, as a changed form's does.
            queueMicrotask(() => event.defaultPrevented || follow(awaited));
        }),
        router.on('finish', ({ detail: { visit } }) => {
            if (visit.id === pending) follow();
        }),
        router.on('navigate', ({ detail: { type, visitId } }) => {
            if (type === 'history' || visitId === pending) follow();
        }),
        router.on('networkError', () => follow()),
        router.on('httpException', () => follow()),
    ];
    return () => stops.forEach((stop) => stop());
}

// Tells that a visit or a step through the history drew another page, or the same one again without what had the focus,
// for which Inertia fires no `navigate`. `drawn` settles once the renderer has drawn the page that it was given.
/** @internal */
export function watchLandings(onLand: () => void, drawn: () => Promise<void> = () => Promise.resolve()): () => void {
    let hasLanded = false;
    const stops = [
        router.on('start', () => {
            hasLanded = false;
        }),
        router.on('navigate', ({ detail: { type } }) => {
            if (type === 'initial') return;
            hasLanded = true;
            onLand();
        }),
        router.on('finish', ({ detail: { visit } }) => {
            if (hasLanded || !visit.completed || visit.preserveState || !isPageVisit(visit)) return;
            void drawn().then(() => document.activeElement === document.body && onLand());
        }),
    ];
    return () => stops.forEach((stop) => stop());
}

// The same of a visit that has run for `delay`.
/** @internal */
export function watchSlowVisits(onSlow: (url: string | undefined) => void, delay = SLOW_VISIT_DELAY): () => void {
    let timer: ReturnType<typeof setTimeout> | undefined;
    const stop = watchPageVisits((url) => {
        clearTimeout(timer);
        if (url === undefined) onSlow(undefined);
        else timer = setTimeout(() => onSlow(url), delay);
    });
    return () => {
        clearTimeout(timer);
        stop();
    };
}

// A background reload that the leaving page starts while the instant page resolves its component, such as a widget's
// that comes into view after the click, would take the page over as one in flight would. The page's request, which
// starts once the instant page is in, lets them run again.
/** @internal */
export function holdBackgroundReloads() {
    const refuse = router.on('before', ({ detail: { visit } }) => !visit.async || visit.prefetch);
    const release = router.on('start', ({ detail: { visit } }) => {
        if (visit.async) return;
        refuse();
        release();
    });
}
