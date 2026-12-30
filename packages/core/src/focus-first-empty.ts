import type { FormStore } from './form-store';

// Focuses the form's first empty field, and answers whether that took the focus: a control whose code still loads
// doesn't, and no later field takes its turn. On a touch screen none does, since it would open the keyboard over the
// form.
/** @internal */
export function focusFirstEmpty(store: FormStore | null): boolean {
    if (!store || window.matchMedia('(pointer: coarse)').matches) return false;
    const { fields, values, states } = store.getSnapshot();
    const empty = fields.find(({ name }) => {
        const state = states.get(name);
        return !state?.hidden && !state?.disabled && isEmpty(values[name]);
    });
    const control = empty && document.getElementById(empty.name);
    control?.focus();
    return !!control && document.activeElement === control;
}

function isEmpty(value: unknown): boolean {
    return value === undefined || value === null || value === '' || (Array.isArray(value) && value.length === 0);
}
