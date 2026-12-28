import { router, type PendingVisit } from '@inertiajs/core';
import type { Locale } from './i18n';

// `locale` is that of the page that the user leaves, for a renderer whose question reads it.
type Leaving = { visit: PendingVisit; open: boolean; locale?: Locale };

let leaving: Leaving | undefined;
let discarding = false;
const listeners = new Set<() => void>();

function show(next: Leaving) {
    leaving = next;
    for (const listener of listeners) listener();
}

/** @internal */
export function subscribeToLeaving(listener: () => void): () => void {
    listeners.add(listener);
    return () => void listeners.delete(listener);
}

/** @internal */
export const getLeaving = () => leaving;

// Whether the visit goes on. It waits for the answer of the renderer's prompt instead, once for all the page's changed
// forms.
/** @internal */
export function mayLeave(visit: PendingVisit, locale?: Locale): boolean {
    if (discarding) return true;
    if (leaving?.visit !== visit) show({ visit, locale, open: true });
    return false;
}

/** @internal */
export function keepEditing() {
    if (leaving?.open) show({ ...leaving, open: false });
}

/** @internal */
export function leave() {
    if (!leaving) return;
    const {
        url,
        id: _id,
        completed: _completed,
        cancelled: _cancelled,
        interrupted: _interrupted,
        ...visit
    } = leaving.visit;
    keepEditing();
    discarding = true;
    try {
        router.visit(url, visit);
    } finally {
        discarding = false;
    }
}
