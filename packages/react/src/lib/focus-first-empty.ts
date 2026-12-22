import type { FormStore } from '@halogenhq/core';

// Focuses the first field of the form that shows without a value, and answers whether there is one. A touch screen has
// none, since the field would open its keyboard over the form.
export function focusFirstEmpty(store: FormStore | null): boolean {
    if (!store || window.matchMedia('(pointer: coarse)').matches) return false;
    const { fields, values } = store.getSnapshot();
    for (const { name } of fields) {
        const value = values[name];
        if (value !== undefined && value !== null && value !== '' && !(Array.isArray(value) && !value.length)) continue;
        const control = document.getElementById(name);
        control?.focus();
        if (control && document.activeElement === control) return true;
    }
    return false;
}
