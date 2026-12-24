import { isConfirmationRequired } from '@halogenhq/core';
import { router } from '@inertiajs/svelte';
import { useJson } from '@/lib/http.svelte';

// A wrong code leaves the dialog open, and the page's props then show the new state of each factor.
export const VISIT = { preserveScroll: true, preserveState: true } as const;

// What a dialog asks for as it opens. A user who hasn't confirmed it's them recently goes to the confirm page before they
// enter anything.
export function useSetUp<T>(url: () => string | null, confirmUrl: () => string) {
    const answer = useJson<T>(url);
    const confirms = $derived(isConfirmationRequired(answer.error));
    $effect(() => {
        if (confirms) router.visit(confirmUrl());
    });
    return {
        get data() {
            return answer.data;
        },
        get failed() {
            return answer.error !== undefined && !confirms;
        },
        reload: () => answer.reload(),
    };
}
