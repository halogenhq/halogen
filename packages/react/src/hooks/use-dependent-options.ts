import type { SelectOption } from '@halogenhq/core';
import { offeredValue } from '@halogenhq/core/choices';
import type { FormDataConvertible } from '@inertiajs/core';
import { useAsyncOptions } from '@ui-sdk/react/async-options';
import { useEffect, useEffectEvent, useRef, useState } from 'react';
import { getJson } from '@/lib/http';

// How long a field waits for its parents' values to settle.
const DEBOUNCE_MS = 250;

type DependentOptions = { options: SelectOption[]; loading: boolean; loaded: boolean; failed: boolean };

// Sends one parent's value as `?parent=3`, and several as `?parent[]=3&parent[]=en`: at once for the values the form
// starts with, and once a parent's changes pause, which drops the choices that the new options don't include. `parents`
// is `null` while a parent has no value. The result is `null` for a field whose options don't depend on a field.
export function useDependentOptions(
    url: string | null,
    parents: string | string[] | null,
    value: FormDataConvertible,
    onChange: (value: FormDataConvertible) => void,
): DependentOptions | null {
    // The parents' values as the query that the options load for, empty while one has no value.
    const parent = parents === null ? '' : JSON.stringify(parents);
    const found = useAsyncOptions<SelectOption>(
        (query, { signal }) =>
            url === null
                ? Promise.resolve([])
                : getJson<SelectOption[]>(url, { params: { parent: JSON.parse(query) as string | string[] }, signal }),
        // An empty query, as while a parent has no value, clears the options at once and loads nothing.
        { debounce: DEBOUNCE_MS, query: parent, immediate: url !== null && parent !== '', minLength: 1 },
    );
    // The choice the form starts with stands until a parent changes, as the server keeps it alongside its parents.
    const initial = useRef(parent);
    const changed = useRef(false);
    const [loaded, setLoaded] = useState(false);
    const { items, status, setQuery } = found;
    useEffect(() => {
        if (url === null || (parent === initial.current && !changed.current)) return;
        changed.current = true;
        setQuery(parent);
    }, [url, parent, setQuery]);
    const dropOthers = useEffectEvent(() => {
        const kept = offeredValue(value, items);
        if (kept !== value) onChange(kept);
    });
    // The options of the parents that the form holds have come, or failed to.
    const settled = status !== 'loading' && found.query === parent;
    useEffect(() => {
        if (!settled) return;
        setLoaded(true);
        if (changed.current && status !== 'error') dropOthers();
    }, [settled, status, items]);

    if (url === null) return null;
    const failed = status === 'error';
    // A failed load keeps the items of the parents before, which these don't offer.
    return { options: failed ? [] : items, loading: status === 'loading', loaded, failed };
}
