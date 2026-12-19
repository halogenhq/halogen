import type { Filter, FilterValue, Translator } from '@halogenhq/core';
import {
    isBuiltinFilter,
    searchesServer,
    selectOptions,
    ternaryOptions,
    toList,
    type FilterOption,
} from '@halogenhq/core/filters';
import { computed, ref, toValue, watch, type ComputedRef, type MaybeRefOrGetter } from 'vue';
import { getJson } from '@/lib/http';
import { useTranslator } from '@/lib/i18n';

// By filter name, then by value.
export type FilterLabels = Record<string, Record<string, string>>;

// The page carries an option's label, and the filter-options endpoint under `optionsUrl` gives those of the related
// records that a filter searching the server has chosen.
export function useFilterLabels(
    filters: MaybeRefOrGetter<Filter[]>,
    values: MaybeRefOrGetter<Record<string, FilterValue>>,
    optionsUrl: MaybeRefOrGetter<string>,
): ComputedRef<FilterLabels> {
    const t = useTranslator();
    const fetched = ref<FilterLabels>({});
    const known = computed(() => {
        const labels: FilterLabels = {};
        const missing: Record<string, string[]> = {};
        for (const filter of toValue(filters)) {
            labels[filter.name] = {
                ...fetched.value[filter.name],
                ...Object.fromEntries(optionsOf(filter, t).map(toEntry)),
            };
            if (!isBuiltinFilter(filter) || filter.component !== 'SelectFilter' || !searchesServer(filter)) continue;
            const unknown = toList(toValue(values)[filter.name]).filter((value) => !(value in labels[filter.name]));
            if (unknown.length) missing[filter.name] = unknown;
        }
        return { labels, wanted: JSON.stringify(missing) };
    });

    watch(
        [() => known.value.wanted, () => toValue(optionsUrl)],
        ([wanted, url], _, onCleanup) => {
            const controller = new AbortController();
            onCleanup(() => controller.abort());
            for (const [name, keys] of Object.entries(JSON.parse(wanted) as Record<string, string[]>)) {
                getJson<FilterOption[]>(`${url}/filters/${encodeURIComponent(name)}/options`, {
                    params: { values: keys },
                    signal: controller.signal,
                })
                    .then((options) => {
                        fetched.value = {
                            ...fetched.value,
                            [name]: { ...fetched.value[name], ...Object.fromEntries(options.map(toEntry)) },
                        };
                    })
                    // A label that can't be loaded shows its value.
                    .catch(() => {});
            }
        },
        { flush: 'post', immediate: !import.meta.env.SSR },
    );

    return computed(() => known.value.labels);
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
