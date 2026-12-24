import { trim, type GlobalSearchResultGroup } from '@halogenhq/core';
import { HttpResponseError } from '@inertiajs/core';
import { useAsyncOptions } from '@ui-sdk/vue/async-options';
import { computed } from 'vue';
import { getJson } from '@/lib/http';
import { usePanel } from '@/lib/panel-context';

// The server's throttle refuses a search as `throttled`.
export type GlobalSearchState = 'idle' | 'loading' | 'found' | 'throttled' | 'failed';

// Each search asks `GET {panel}/global-search` as JSON, so the page's URL, history and props stay as they are.
export function useGlobalSearch() {
    const panel = usePanel();
    const options = panel.value.globalSearch;
    const search = useAsyncOptions<GlobalSearchResultGroup>(
        (query, { signal }) =>
            getJson<GlobalSearchResultGroup[]>(`${panel.value.path}/global-search`, {
                params: { search: query },
                signal,
            }),
        { debounce: options?.debounce ?? 0, minLength: 1 },
    );
    const isEnabled = computed(() => panel.value.globalSearch !== undefined && panel.value.globalSearch !== null);
    const searching = computed(() => isEnabled.value && search.state.value.query !== '');
    const groups = computed(() => (searching.value ? search.state.value.items : []));
    const state = computed<GlobalSearchState>(() => {
        const { status, error } = search.state.value;
        if (!searching.value) return 'idle';
        if (status === 'loading') return 'loading';
        if (status !== 'error') return 'found';
        return error instanceof HttpResponseError && error.response.status === 429 ? 'throttled' : 'failed';
    });

    return {
        isEnabled,
        groups,
        count: computed(() => groups.value.reduce((count, group) => count + group.results.length, 0)),
        state,
        status: computed(() => (searching.value ? search.state.value.status : ('idle' as const))),
        // The server trims the query too. A composition in progress waits for its end.
        setQuery: (query: string, details?: { composing?: boolean }) => {
            if (isEnabled.value) search.setQuery(trim(query), details);
        },
    };
}
