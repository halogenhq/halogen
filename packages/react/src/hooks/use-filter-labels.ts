import { afterWrites, type Filter, type FilterValue, type Translator } from '@halogenhq/core';
import {
    isBuiltinFilter,
    searchesServer,
    selectOptions,
    ternaryOptions,
    toList,
    type FilterOption,
} from '@halogenhq/core/filters';
import { http } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import { useTranslator } from '@/lib/i18n';

/** Labels by filter name, then by value. */
export type FilterLabels = Record<string, Record<string, string>>;

/**
 * The labels of the filters' values: the options that the page carries, and the related records that a relationship
 * filter searching the server has chosen, which it asks the filter-options endpoint under `optionsUrl` for once no save
 * is in flight (see `afterWrites`).
 */
export function useFilterLabels(filters: Filter[], values: Record<string, FilterValue>, optionsUrl: string) {
    const t = useTranslator();
    const [fetched, setFetched] = useState<FilterLabels>({});
    const labels: FilterLabels = {};
    const missing: Record<string, string[]> = {};
    for (const filter of filters) {
        labels[filter.name] = { ...fetched[filter.name], ...Object.fromEntries(optionsOf(filter, t).map(toEntry)) };
        if (!isBuiltinFilter(filter) || filter.component !== 'SelectFilter' || !searchesServer(filter)) continue;
        const unknown = toList(values[filter.name]).filter((value) => !(value in labels[filter.name]));
        if (unknown.length) missing[filter.name] = unknown;
    }
    const wanted = JSON.stringify(missing);

    useEffect(() => {
        const controller = new AbortController();
        for (const [name, keys] of Object.entries(missing)) {
            // Inertia's client, which sends the XSRF token and runs the app's request handlers.
            afterWrites()
                .then(() =>
                    http.getClient().request({
                        method: 'get',
                        url: `${optionsUrl}/filters/${encodeURIComponent(name)}/options`,
                        params: { values: keys },
                        headers: { Accept: 'application/json' },
                        signal: controller.signal,
                    }),
                )
                .then((response) => {
                    const options = JSON.parse(response.data) as FilterOption[];
                    setFetched((known) => ({
                        ...known,
                        [name]: { ...known[name], ...Object.fromEntries(options.map(toEntry)) },
                    }));
                })
                // A label that can't be loaded shows its value.
                .catch(() => {});
        }
        return () => controller.abort();
    }, [wanted, optionsUrl]);

    return labels;
}

/** The choices that the page carries of a ternary, trashed or select filter. */
function optionsOf(filter: Filter, t: Translator): FilterOption[] {
    if (!isBuiltinFilter(filter)) return [];
    switch (filter.component) {
        case 'TernaryFilter':
        case 'TrashedFilter':
            return ternaryOptions(filter, t);
        case 'SelectFilter':
            return selectOptions(filter, t);
        default:
            return [];
    }
}

function toEntry(option: FilterOption): [string, string] {
    return [option.value, option.label];
}
