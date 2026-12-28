import type { FormDataConvertible } from '@inertiajs/core';
import { changeField, isFieldLocked, type FormSnapshot, type FormStore } from './form-store';
import type { Operation } from './contract.gen';

export type HostFormSnapshot = Pick<FormSnapshot, 'values'>;

// The form around a host's component, which `useFormContext` of each renderer gives and a custom element gets as its
// `form`. Names are relative to the item around the component in a list field, and to the related record in a layout that
// edits one, as those of a condition are.
export type HostForm = {
    readonly operation: Operation;
    // What the field shows: a translatable one's value in the locale that the form shows.
    get: (name: string) => FormDataConvertible | undefined;
    // Writes the value as the user would. A field that the user can't change, or that the form doesn't have, keeps its own.
    set: (name: string, value: FormDataConvertible) => void;
    // Calls the listener after each change of the form until the returned function stops it.
    subscribe: (listener: () => void) => () => void;
    // The same object until the form changes.
    getSnapshot: () => HostFormSnapshot;
};

const forms = new WeakMap<FormStore, HostForm>();

// The same object for the same store.
/** @internal */
export function hostForm(store: FormStore): HostForm {
    let form = forms.get(store);
    if (!form) {
        form = {
            get operation() {
                return store.getSnapshot().operation;
            },
            get: (name) => store.getField(name).value,
            set: (name, value) => {
                const snapshot = store.getSnapshot();
                const field = snapshot.fields.find((candidate) => candidate.name === name);
                if (field && snapshot.operation !== 'view' && !isFieldLocked(snapshot, name)) {
                    changeField(store, field, value);
                }
            },
            subscribe: (listener) => store.subscribe(listener),
            getSnapshot: () => store.getSnapshot(),
        };
        forms.set(store, form);
    }
    return form;
}

// Whether an element of `tag` takes a `form` property. A form-associated element may have a `form` of its own, the
// `<form>` around it, that can't be set.
export function takesForm(tag: string): boolean {
    for (let at: object | null = customElements.get(tag)?.prototype ?? null; at; at = Object.getPrototypeOf(at)) {
        const property = Object.getOwnPropertyDescriptor(at, 'form');
        if (property) return property.set !== undefined || property.writable === true;
    }
    return true;
}
