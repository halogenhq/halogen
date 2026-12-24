import { afterVisits } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/svelte';
import { untrack } from 'svelte';

// Back from the confirm page, whose address carries `key`, what the user started opens again, and the URL drops the
// query in place, so that a reload or a step through the history doesn't open it once more. The URL changes once the
// visit that brought the page ends.
export function useResumed(key: string, isAllowed: () => boolean, resume: () => void) {
    const page = usePage();
    $effect(() => {
        const current = new URL(page.url, window.location.origin);
        if (!isAllowed() || !current.searchParams.has(key)) return;
        untrack(resume);
        current.searchParams.delete(key);
        let left = false;
        void afterVisits().then(() => {
            if (left) return;
            router.replace({
                url: current.pathname + current.search + current.hash,
                preserveScroll: true,
                preserveState: true,
            });
        });
        return () => {
            left = true;
        };
    });
}
