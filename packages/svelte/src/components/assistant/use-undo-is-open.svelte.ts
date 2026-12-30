import type { ToolSummary } from '@halogenhq/core';
import { undoTimeLeft } from '@halogenhq/core/assistant';
import type { Current } from '@/lib/use-snapshot.svelte';

// Whether a step's Undo is still open, until its time passes on an open page too.
export function useUndoIsOpen(summary: () => ToolSummary | undefined): Current<boolean> {
    const undo = $derived.by(() => {
        const current = summary();
        return current?.undone ? undefined : current?.undo;
    });
    let now = $state(Date.now());
    $effect(() => {
        if (!undo) return;
        const end = Date.parse(undo.expiresAt);
        // A timer may run a millisecond early by the clock, which would leave the Undo open for good.
        const timer = setTimeout(() => (now = end), undoTimeLeft(undo, Date.now()));
        return () => clearTimeout(timer);
    });
    return {
        get current() {
            return !!undo && undoTimeLeft(undo, now) > 0;
        },
    };
}
