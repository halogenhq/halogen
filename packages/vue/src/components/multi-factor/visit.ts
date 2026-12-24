import { isConfirmationRequired } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { computed, toValue, watch, type MaybeRefOrGetter } from 'vue';
import { useJson } from '@/lib/http';

// A wrong code leaves the dialog open, and the page's props then show the new state of each factor.
export const VISIT = { preserveScroll: true, preserveState: true } as const;

// What a dialog asks for as it opens. A user who hasn't confirmed it's them recently goes to the confirm page before they
// enter anything.
export function useSetUp<T>(url: MaybeRefOrGetter<string | null>, confirmUrl: MaybeRefOrGetter<string>) {
    const { data, error, reload } = useJson<T>(url);
    const confirms = computed(() => isConfirmationRequired(error.value));
    watch(confirms, (isRequired) => {
        if (isRequired) router.visit(toValue(confirmUrl));
    });
    return { data, failed: computed(() => error.value !== undefined && !confirms.value), reload };
}
