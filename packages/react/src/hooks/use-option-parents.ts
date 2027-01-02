import { optionParent, type FormStore, type OptionsFrom } from '@halogenhq/core';
import { useFormSelector } from '@/hooks/use-form-store';

// The value of the field that options depend on, or the list of several's, and the first one's label.
export function useOptionParents(store: FormStore, optionsFrom?: OptionsFrom) {
    const names = typeof optionsFrom === 'string' ? [optionsFrom] : (optionsFrom ?? []);
    const values = useFormSelector(store, (form) => names.map((name) => optionParent(form, name).value));
    const label = useFormSelector(store, (form) =>
        names[0] === undefined ? undefined : optionParent(form, names[0]).label,
    );
    return { value: typeof optionsFrom === 'string' ? values[0] : optionsFrom ? values : undefined, label };
}
