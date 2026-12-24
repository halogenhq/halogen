import { trim, type GlobalSearchResultGroup } from '@halogenhq/core';
import { HttpResponseError } from '@inertiajs/core';
import { useAsyncOptions } from '@ui-sdk/svelte/async-options';
import { getJson } from '@/lib/http.svelte';
import { usePanel } from '@/lib/panel-context.svelte';

// The server's throttle refuses a search as `throttled`.
export type GlobalSearchState = 'idle' | 'loading' | 'found' | 'throttled' | 'failed';

// Each search asks `GET {panel}/global-search` as JSON, so the page's URL, history and props stay as they are.
export function useGlobalSearch() {
    const panel = usePanel();
    const options = panel.current.globalSearch;
    const search = useAsyncOptions<GlobalSearchResultGroup>(
        (query, { signal }) =>
            getJson<GlobalSearchResultGroup[]>(`${panel.current.path}/global-search`, {
                params: { search: query },
                signal,
            }),
        { debounce: options?.debounce ?? 0, minLength: 1 },
    );
    const isEnabled = $derived(panel.current.globalSearch !== undefined && panel.current.globalSearch !== null);
    const searching = $derived(isEnabled && search.state.query !== '');
    const groups = $derived(searching ? search.state.items : []);
    const state = $derived.by<GlobalSearchState>(() => {
        const { status, error } = search.state;
        if (!searching) return 'idle';
        if (status === 'loading') return 'loading';
        if (status !== 'error') return 'found';
        return error instanceof HttpResponseError && error.response.status === 429 ? 'throttled' : 'failed';
    });

    return {
        get isEnabled() {
            return isEnabled;
        },
        get groups() {
            return groups;
        },
        get count() {
            return groups.reduce((count, group) => count + group.results.length, 0);
        },
        get state() {
            return state;
        },
        get status() {
            return searching ? search.state.status : 'idle';
        },
        // The server trims the query too. A composition in progress waits for its end.
        setQuery: (query: string, details?: { composing?: boolean }) => {
            if (isEnabled) search.setQuery(trim(query), details);
        },
    };
}
