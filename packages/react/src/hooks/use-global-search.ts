import { trim, type GlobalSearchResultGroup } from '@halogenhq/core';
import { http, HttpResponseError } from '@inertiajs/core';
import { usePage } from '@inertiajs/react';
import { useAsyncOptions } from '@ui-sdk/react/async-options';

/** Where a search stands: none asked, loading, found, or refused by the server's throttle or by a failure. */
export type GlobalSearchState = 'idle' | 'loading' | 'found' | 'throttled' | 'failed';

/**
 * The panel's global search, which the command palette runs as the user types: UI SDK's async options wait for the
 * panel's debounce, cancel the request that a newer search replaces, and keep the last groups while the next loads.
 * Each search asks `GET {panel}/global-search` through Inertia's HTTP client, which sends the XSRF token and runs the
 * app's request handlers, so the page's URL, history and props stay as they are. An empty search asks nothing, and a
 * panel without a global search (`panel.globalSearch`) never searches.
 */
export function useGlobalSearch() {
    const { panel } = usePage().props;
    const options = panel.globalSearch;
    const search = useAsyncOptions<GlobalSearchResultGroup>(
        async (query, { signal }) => {
            const response = await http.getClient().request({
                method: 'get',
                url: `${panel.path}/global-search`,
                params: { search: query },
                headers: { Accept: 'application/json' },
                signal,
            });
            return JSON.parse(response.data) as GlobalSearchResultGroup[];
        },
        { debounce: options?.debounce ?? 0, minLength: 1 },
    );
    const isEnabled = options !== undefined && options !== null;
    const searching = isEnabled && search.query !== '';
    const throttled = search.error instanceof HttpResponseError && search.error.response.status === 429;
    const state: GlobalSearchState = !searching
        ? 'idle'
        : search.status === 'loading'
          ? 'loading'
          : search.status === 'error'
            ? throttled
                ? 'throttled'
                : 'failed'
            : 'found';
    const groups = searching ? search.items : [];

    return {
        isEnabled,
        groups,
        count: groups.reduce((count, group) => count + group.results.length, 0),
        state,
        status: searching ? search.status : ('idle' as const),
        /** Searches for `query`, trimmed as the server trims it; a composition in progress waits for its end. */
        setQuery: (query: string, details?: { composing?: boolean }) => {
            if (isEnabled) search.setQuery(trim(query), details);
        },
    };
}
