import type { Filter, FilterValue, Translator } from '@halogenhq/core';
import {
    isBuiltinFilter,
    searchesServer,
    selectOptions,
    ternaryOptions,
    toList,
    type FilterOption,
} from '@halogenhq/core/filters';
import { useEffect, useState } from 'react';
import { getJson } from '@/lib/http';
import { useTranslator } from '@/lib/i18n';

// By filter name, then by value.
export type FilterLabels = Record<string, Record<string, string>>;

// The page carries an option's label, and the filter-options endpoint under `optionsUrl` gives those of the related
// records that a filter searching the server has chosen.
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
        for (const [name, keys] of Object.entries(JSON.parse(wanted) as typeof missing)) {
            getJson<FilterOption[]>(`${optionsUrl}/filters/${encodeURIComponent(name)}/options`, {
                params: { values: keys },
                signal: controller.signal,
            })
                .then((options) => {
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

// Of a ternary, trashed or select filter.
function optionsOf(filter: Filter, t: Translator): FilterOption[] {
    if (!isBuiltinFilter(filter)) return [];
    switch (filter.component) {
        case 'TernaryFilter': {
            // A screen's query holds JSON's `true` and `false`, which the server reads as `1` and `0`.
            const [yes, no] = ternaryOptions(filter, t);
            return [yes, no, { ...yes, value: 'true' }, { ...no, value: 'false' }];
        }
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
