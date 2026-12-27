import type { SelectOption, SelectOptionPaginator } from '@halogenhq/core';
import { useAsyncOptions } from '@ui-sdk/vue/async-options';
import { computed, ref } from 'vue';
import { getJson } from '@/lib/http';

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
    const { preload, debounce } = related();
    const opened = ref(preload);
    const total = ref<number>();
    const { state, setQuery, reload, loadMore } = useAsyncOptions<SelectOption>(
        async (search, { signal, page }) => {
            const { url, params } = related();
            const found = await getJson<SelectOption[] | SelectOptionPaginator>(url, {
                params: { ...params, ...(search === '' ? {} : { search }), page: page + 1 },
                signal,
            });
            if (Array.isArray(found)) {
                total.value = undefined;
                return found;
            }
            total.value = found.total;
            return { items: found.data, hasMore: found.current_page < found.last_page };
        },
        { immediate: preload, debounce },
    );
    const options = computed(() => (opened.value ? state.value.items : initial()));

    return {
        options,
        failed: computed(() => state.value.status === 'error'),
        total: computed(() => (opened.value ? total.value : undefined)),
        search: setQuery,
        // The combobox's, with its events.
        props: computed(() => ({
            items: options.value,
            filter: false as const,
            status: state.value.status,
            onLoadMore: loadMore,
            onQueryChange: (search: string, details: { reason: string; composing?: boolean }) => {
                if (details.reason === 'input-change' || details.reason === 'clear-press') setQuery(search, details);
            },
            onOpenChange: (open: boolean) => {
                if (!open || opened.value) return;
                opened.value = true;
                reload();
            },
        })),
    };
}

// Labelled by its key when none of them has it.
export function optionOf(options: SelectOption[], key: string): SelectOption {
    return options.find((option) => option.value === key) ?? { value: key, label: key };
}
