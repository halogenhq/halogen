import type { ToolSummary } from '@halogenhq/core';
import { undoTimeLeft } from '@halogenhq/core/assistant';
import { computed, ref, watchPostEffect } from 'vue';

// Whether a step's Undo is still open, until its time passes on an open page too.
export function useUndoIsOpen(summary: () => ToolSummary | undefined) {
    const undo = computed(() => {
        const current = summary();
        return current?.undone ? undefined : current?.undo;
    });
    const now = ref(Date.now());
    watchPostEffect((onCleanup) => {
        if (!undo.value) return;
        const end = Date.parse(undo.value.expiresAt);
        // A timer may run a millisecond early by the clock, which would leave the Undo open for good.
        const timer = setTimeout(() => (now.value = end), undoTimeLeft(undo.value, Date.now()));
        onCleanup(() => clearTimeout(timer));
    });
    return computed(() => !!undo.value && undoTimeLeft(undo.value, now.value) > 0);
}
