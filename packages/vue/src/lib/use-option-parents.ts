import { optionParent, type FormStore, type OptionsFrom } from '@halogenhq/core';
import { computed } from 'vue';
import { useFormSelector } from '@/lib/use-form-store';

// The value of the field that options depend on, or the list of several's, and the first one's label.
export function useOptionParents(store: FormStore, optionsFrom: () => OptionsFrom | undefined) {
    const names = computed(() => {
        const from = optionsFrom();
        return typeof from === 'string' ? [from] : (from ?? []);
    });
    const values = useFormSelector(store, (form) => names.value.map((name) => optionParent(form, name).value));
    const value = computed(() => {
        const from = optionsFrom();
        return typeof from === 'string' ? values.value[0] : from ? values.value : undefined;
    });
    const label = useFormSelector(store, (form) =>
        names.value[0] === undefined ? undefined : optionParent(form, names.value[0]).label,
    );
    return { value, label };
}
