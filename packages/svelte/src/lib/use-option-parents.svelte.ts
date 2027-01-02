import { optionParent, type FormStore, type OptionsFrom } from '@halogenhq/core';
import { useFormSelector } from '@/lib/use-form-store.svelte';

// The value of the field that options depend on, or the list of several's, and the first one's label.
export function useOptionParents(store: FormStore, optionsFrom: () => OptionsFrom | undefined) {
    const names = $derived.by(() => {
        const from = optionsFrom();
        return typeof from === 'string' ? [from] : (from ?? []);
    });
    const values = useFormSelector(store, (form) => names.map((name) => optionParent(form, name).value));
    const label = useFormSelector(store, (form) =>
        names[0] === undefined ? undefined : optionParent(form, names[0]).label,
    );
    return {
        get value() {
            const from = optionsFrom();
            return typeof from === 'string' ? values.current[0] : from ? values.current : undefined;
        },
        get label() {
            return label.current;
        },
    };
}
