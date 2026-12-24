import type { PendingVisit } from '@inertiajs/core';
import { router } from '@inertiajs/svelte';
import type { Locale } from '@/lib/panel-context.svelte';

type Leaving = { visit: PendingVisit; locale: Locale; open: boolean };

let leaving: Leaving | undefined;
let discarding = false;
const listeners = new Set<() => void>();

function show(next: Leaving | undefined) {
    leaving = next;
    for (const listener of listeners) listener();
}

export function subscribeToLeaving(listener: () => void): () => void {
    listeners.add(listener);
    return () => void listeners.delete(listener);
}

export const getLeaving = () => leaving;

// Whether the visit goes on. It waits for the answer of `LeavePrompt` instead, once for all the page's changed forms.
export function mayLeave(visit: PendingVisit, locale: Locale): boolean {
    if (discarding) return true;
    if (leaving?.visit !== visit) show({ visit, locale, open: true });
    return false;
}

export function keepEditing() {
    if (leaving?.open) show({ ...leaving, open: false });
}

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
