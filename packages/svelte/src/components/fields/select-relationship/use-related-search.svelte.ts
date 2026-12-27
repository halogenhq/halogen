import type { SelectOption, SelectOptionPaginator } from '@halogenhq/core';
import { useAsyncOptions } from '@ui-sdk/svelte/async-options';
import { untrack } from 'svelte';
import { getJson } from '@/lib/http.svelte';

export type Related = {
    url: string;
    preload: boolean;
    params: Record<string, string | string[]>;
    debounce?: number;
    optionForm: OptionFormTarget;
    table: TableTarget;
};

type OptionFormTarget = {
    url: string;
    // Follows each of the modal's URLs, as the type of a polymorphic relation's record select.
    query: string;
    create: boolean;
    edit: boolean;
    label: string;
    // The related model's column that labels its records, which a created record takes from the search.
    titleAttribute?: string;
};

type TableTarget = { url: string; show: boolean; label: string };

// The server filters the records, so the combobox keeps every one it gets. Its first load waits until it opens, or with
// `preload` until it shows. The endpoint sends a page at a time with the total, and the next page loads as the list
// reaches its last option. One that sends a plain list has no more.
export function useRelatedSearch(
    related: () => Pick<Related, 'url' | 'preload' | 'params' | 'debounce'>,
    initial: () => SelectOption[],
) {
    const { preload, debounce } = untrack(related);
    let opened = $state(preload);
    let total = $state<number>();
    const found = useAsyncOptions<SelectOption>(
        async (search, { signal, page }) => {
            const { url, params } = related();
            const answer = await getJson<SelectOption[] | SelectOptionPaginator>(url, {
                params: { ...params, ...(search === '' ? {} : { search }), page: page + 1 },
                signal,
            });
            if (Array.isArray(answer)) {
                total = undefined;
                return answer;
            }
            total = answer.total;
            return { items: answer.data, hasMore: answer.current_page < answer.last_page };
        },
        { immediate: preload, debounce },
    );
    const options = $derived(opened ? found.state.items : initial());

    return {
        get options() {
            return options;
        },
        get failed() {
            return found.state.status === 'error';
        },
        get total() {
            return opened ? total : undefined;
        },
        search: found.setQuery,
        open: () => {
            if (opened) return;
            opened = true;
            found.reload();
        },
        // The combobox's.
        get props() {
            return {
                items: options,
                filter: false as const,
                status: found.state.status,
                onLoadMore: found.loadMore,
                onQueryChange: (search: string, details: { reason: string; composing?: boolean }) => {
                    if (details.reason === 'input-change' || details.reason === 'clear-press') {
                        found.setQuery(search, details);
                    }
                },
            };
        },
    };
}

// Labelled by its key when none of them has it.
export function optionOf(options: SelectOption[], key: string): SelectOption {
    return options.find((option) => option.value === key) ?? { value: key, label: key };
}
