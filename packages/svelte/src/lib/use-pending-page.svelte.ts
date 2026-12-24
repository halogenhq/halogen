import { watchPageVisits } from '@halogenhq/core';
import { onMount } from 'svelte';
import type { Current } from '@/lib/use-snapshot.svelte';

// The address of the page that a visit is on its way to.
export function usePendingPage(): Current<string | undefined> {
    let url = $state<string>();
    onMount(() => watchPageVisits((address) => (url = address)));
    return {
        get current() {
            return url;
        },
    };
}
