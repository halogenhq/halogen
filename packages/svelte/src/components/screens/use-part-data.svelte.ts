import type { ScreenPartData, ScreenPartView } from '@halogenhq/core';
import { screenPartData } from '@halogenhq/core/screens';
import type { ListParams } from '@halogenhq/core/table';
import { untrack } from 'svelte';

type PartState = { data?: ScreenPartData; loading: boolean; failed: boolean };

// A part's data loads once it shows, and again when the screen comes anew, as a refresh brings it. A table's page, sort,
// search and filters go with the request, and it shows what it has while the next one loads.
export function usePartData(part: () => ScreenPartView, params: () => ListParams | undefined) {
    let current = $state.raw<PartState>({ loading: true, failed: false });
    let reads = $state(0);
    const query = $derived(JSON.stringify(params() ?? {}));
    $effect(() => {
        void reads;
        const { dataUrl } = part();
        const asked = JSON.parse(query) as Record<string, unknown>;
        if (!dataUrl) return;
        current = { ...untrack(() => current), loading: true, failed: false };
        const controller = new AbortController();
        screenPartData(dataUrl, asked, controller.signal).then(
            (data) => (current = { data, loading: false, failed: false }),
            () => {
                if (!controller.signal.aborted) current = { ...current, loading: false, failed: true };
            },
        );
        return () => controller.abort();
    });
    return {
        get current() {
            return current;
        },
        retry: () => void (reads += 1),
    };
}
