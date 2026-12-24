import { hasError, type FormStore } from '@halogenhq/core';
import { useFormSelector } from '@/lib/use-form-store.svelte';
import { useNestedStore } from '@/lib/use-nested-store.svelte';

// The item at `index` as a form of its own, and what the list shows of it around its fields.
export function useItem(store: FormStore, list: () => string, index: () => number) {
    const path = () => `${list()}.${index()}`;
    return {
        item: useNestedStore(() => store.item(list(), index())),
        error: useFormSelector(store, (form): string | undefined => form.errors[path()]),
        invalid: useFormSelector(store, (form) => hasError(form.errors, path())),
    };
}
