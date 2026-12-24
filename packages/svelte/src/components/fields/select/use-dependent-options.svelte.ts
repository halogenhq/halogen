import type { SelectOption } from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import { useAsyncOptions } from '@ui-sdk/svelte/async-options';
import { untrack } from 'svelte';
import { toKey } from '@/components/fields/select-parts';
import { getJson } from '@/lib/http.svelte';
import type { Current } from '@/lib/use-snapshot.svelte';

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
): Current<DependentOptions | null> {
    // The parents' values as the query that the options load for, empty while one has no value.
    const parent = $derived.by(() => {
        const held = parents();
        return held === null ? '' : JSON.stringify(held);
    });
    const isDependent = $derived(url() !== null);
    const loading = untrack(() =>
        useAsyncOptions<SelectOption>(
            (query, { signal }) => {
                const address = url();
                if (address === null) return Promise.resolve([]);
                return getJson<SelectOption[]>(address, {
                    params: { parent: JSON.parse(query) as string | string[] },
                    signal,
                });
            },
            // An empty query, as while a parent has no value, clears the options at once and loads nothing.
            { debounce: DEBOUNCE_MS, query: parent, immediate: isDependent && parent !== '', minLength: 1 },
        ),
    );
    // The choice the form starts with stands until a parent changes, as the server keeps it alongside its parents.
    let asked = untrack(() => parent);
    let changed = false;
    let loaded = $state(false);
    $effect(() => {
        if (!isDependent || parent === asked) return;
        asked = parent;
        changed = true;
        untrack(() => loading.setQuery(parent));
    });
    $effect(() => {
        const { status, query, items } = loading.state;
        // The options of the parents that the form holds have come, or failed to.
        if (status === 'loading' || query !== parent) return;
        untrack(() => {
            loaded = true;
            if (!changed || status === 'error') return;
            const kept = offered(value(), items);
            if (kept !== value()) change(kept);
        });
    });

    return {
        get current() {
            if (!isDependent) return null;
            const { items, status } = loading.state;
            const failed = status === 'error';
            // A failed load keeps the items of the parents before, which these don't offer.
            return { options: failed ? [] : items, loading: status === 'loading', loaded, failed };
        },
    };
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
