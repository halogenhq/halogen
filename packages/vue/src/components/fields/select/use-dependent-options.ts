import type { SelectOption } from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import { useAsyncOptions } from '@ui-sdk/vue/async-options';
import { computed, ref, watch, type ComputedRef } from 'vue';
import { toKey } from '@/components/fields/select-parts';
import { getJson } from '@/lib/http';

// How long a dependent select waits for its parents' values to settle.
export const DEBOUNCE_MS = 250;

export type DependentOptions = { options: SelectOption[]; loading: boolean; loaded: boolean; failed: boolean };

// Sends one parent's value as `?parent=3`, and several as `?parent[]=3&parent[]=en`: at once for the values the form
// starts with, and once a parent's changes pause, which drops the choices that the new options don't include. `parents`
// is `null` while a parent has no value. The result is `null` for a select whose options don't depend on a field.
export function useDependentOptions(
    url: () => string | null,
    parents: () => string | string[] | null,
    value: () => FormDataConvertible,
    change: (value: FormDataConvertible) => void,
): ComputedRef<DependentOptions | null> {
    // The parents' values as the query that the options load for, empty while one has no value.
    const parent = computed(() => {
        const held = parents();
        return held === null ? '' : JSON.stringify(held);
    });
    const { state, setQuery } = useAsyncOptions<SelectOption>(
        (query, { signal }) => {
            const address = url();
            if (address === null) return Promise.resolve([]);
            return getJson<SelectOption[]>(address, {
                params: { parent: JSON.parse(query) as string | string[] },
                signal,
            });
        },
        // An empty query, as while a parent has no value, clears the options at once and loads nothing.
        {
            debounce: DEBOUNCE_MS,
            query: parent.value,
            immediate: url() !== null && parent.value !== '',
            minLength: 1,
        },
    );
    // The choice the form starts with stands until a parent changes, as the server keeps it alongside its parents.
    let changed = false;
    const loaded = ref(false);
    watch(parent, (next) => {
        if (url() === null) return;
        changed = true;
        setQuery(next);
    });
    watch(
        // The options of the parents that the form holds have come, or failed to.
        [() => state.value.status !== 'loading' && state.value.query === parent.value, () => state.value.items],
        ([settled]) => {
            if (!settled) return;
            loaded.value = true;
            if (!changed || state.value.status === 'error') return;
            const kept = offered(value(), state.value.items);
            if (kept !== value()) change(kept);
        },
        { immediate: true },
    );

    return computed(() => {
        if (url() === null) return null;
        const { items, status } = state.value;
        const failed = status === 'error';
        // A failed load keeps the items of the parents before, which these don't offer.
        return { options: failed ? [] : items, loading: status === 'loading', loaded: loaded.value, failed };
    });
}

// The value itself when every choice is among the options, or else without the others.
function offered(value: FormDataConvertible, options: SelectOption[]): FormDataConvertible {
    const isOffered = (key: string) => options.some((option) => option.value === key);
    if (Array.isArray(value)) {
        const kept = value.filter((key) => isOffered(String(key)));
        return kept.length === value.length ? value : kept;
    }
    const key = toKey(value);
    return key === null || isOffered(key) ? value : null;
}
