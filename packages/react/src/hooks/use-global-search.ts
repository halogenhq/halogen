import { trim, type GlobalSearchResultGroup } from '@halogenhq/core';
import { HttpResponseError } from '@inertiajs/core';
import { usePage } from '@inertiajs/react';
import { useAsyncOptions } from '@ui-sdk/react/async-options';
import { getJson } from '@/lib/http';

// The server's throttle refuses a search as `throttled`.
export type GlobalSearchState = 'idle' | 'loading' | 'found' | 'throttled' | 'failed';

// Each search asks `GET {panel}/global-search` as JSON, so the page's URL, history and props stay as they are, at once
// rather than after a save in flight, as the user waits for it.
export function useGlobalSearch() {
    const { panel } = usePage().props;
    const options = panel.globalSearch;
    const search = useAsyncOptions<GlobalSearchResultGroup>(
        (query, { signal }) =>
            getJson<GlobalSearchResultGroup[]>(`${panel.path}/global-search`, {
                params: { search: query },
                signal,
                background: false,
            }),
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
        // The server trims the query too. A composition in progress waits for its end.
        setQuery: (query: string, details?: { composing?: boolean }) => {
            if (isEnabled) search.setQuery(trim(query), details);
        },
    };
}
