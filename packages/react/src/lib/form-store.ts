import type { FormDataConvertible, UseFormSubmitOptions } from '@inertiajs/core';
import { useForm } from '@inertiajs/react';
import { useMemo } from 'react';
import { resolveFields, type FieldState } from '@/lib/expr';
import {
    isBuiltin,
    isEntry,
    isLayout,
    type AnyComponent,
    type FieldComponent,
    type Operation,
    type ResourceRecord,
    type TextInput,
    type Textarea,
} from '@/types';

/** The form's values by field name, as the JSON the server receives. */
export type FormStoreValues = Record<string, FormDataConvertible>;

/**
 * A form's state: one Inertia `useForm` over its fields' values, and what their conditions make of them. Fields
 * write their values through `setValue`, and the form submits them through `submit`.
 */
export type FormStore = {
    components: AnyComponent[];
    operation: Operation;
    record?: ResourceRecord;
    /** The built-in fields the page shows, inside layouts or not. */
    fields: FieldComponent[];
    values: FormStoreValues;
    states: Map<string, FieldState>;
    /** The server's errors, and the error of each field whose conditions never settle. */
    errors: Record<string, string>;
    /** Whether a value differs from the one it started with, or was last saved with. */
    isDirty: boolean;
    processing: boolean;
    setValue: (name: string, value: FormDataConvertible) => void;
    submit: (method: 'post' | 'patch', url: string, options?: UseFormSubmitOptions) => void;
};

/** The error of a field whose conditions never settle, which the form then leaves out, as the server rejects it. */
export const UNSETTLED = "This field's conditions never settle.";

/** The form store of `operation`'s page over `components`, starting from `record` or the fields' defaults. */
export function useFormStore(components: AnyComponent[], operation: Operation, record?: ResourceRecord): FormStore {
    const fields = useMemo(() => shownFields(components, operation), [components, operation]);
    // Inertia's `FormDataType` recurses into each value's type, which never ends on a recursive JSON type such as
    // `FormDataConvertible`, so the form's own type stays loose and the store types its values.
    const form = useForm<Record<string, any>>(initialValues(fields, record));
    const { data, errors, isDirty, processing, setData, transform } = form;
    const { states, unsettled } = useMemo(() => resolveForm(fields, data), [fields, data]);

    return {
        components,
        operation,
        record,
        fields,
        values: data,
        states,
        errors: { ...Object.fromEntries(unsettled.map((name) => [name, UNSETTLED])), ...errors },
        isDirty,
        processing,
        // The callback form keeps a name such as `a.b` a key, where Inertia's `setData(name, value)` reads a path.
        setValue: (name, value) => setData((current: FormStoreValues) => ({ ...current, [name]: value })),
        submit: (method, url, options) => {
            transform((values: FormStoreValues) => resolveForm(fields, values).values);
            form.submit(method, url, {
                ...options,
                onSuccess: (page) => {
                    // A save that lands back on this form keeps its state, so the form starts over from the record
                    // as saved. Its passwords, which no record carries, start empty again instead of being resent.
                    const saved = (page.props as { record?: ResourceRecord }).record;
                    if (saved) {
                        const values = initialValues(fields, saved);
                        form.setDefaults(values);
                        form.setData(values);
                    }
                    return options?.onSuccess?.(page);
                },
            });
        },
    };
}

/**
 * The fields' states over `values`, and the values the form submits with them: a field that conditions hide or
 * disable submits nothing.
 */
export function resolveForm(fields: FieldComponent[], values: FormStoreValues) {
    return resolveFields(fields, (excluded) => {
        const submitted = { ...values };
        for (const name of excluded) delete submitted[name];
        return submitted;
    });
}

/** The values the fields start with: the record's, or on the create page, the fields' defaults. */
export function initialValues(fields: FieldComponent[], record?: ResourceRecord): FormStoreValues {
    return Object.fromEntries(
        fields.flatMap((component) => {
            const value = initialValue(component, record ? record[component.name] : component.default);
            return value === undefined ? [] : [[component.name, value]];
        }),
    );
}

/**
 * The value a field starts with, as it submits it: a switch is a boolean, a number input a number, a multiple select
 * a list, and no value `null`. A password starts empty, and a `Hidden` field without a value submits nothing.
 */
export function initialValue(component: FieldComponent, value: unknown): FormDataConvertible | undefined {
    const json = value as FormDataConvertible | undefined;
    switch (component.component) {
        case 'TextInput':
            if (component.type === 'number') {
                if (typeof value === 'number') return value;
                return typeof value === 'string' ? numberValue(value) : null;
            }
            return textValue(component, component.type === 'password' || value == null ? '' : String(value));
        case 'Textarea':
            return textValue(component, value == null ? '' : String(value));
        case 'Select':
            if (component.multiple) return Array.isArray(json) ? json : [];
            return json === '' || json === undefined ? null : json;
        case 'Radio':
            return json === '' || json === undefined ? null : json;
        case 'Toggle':
        case 'Checkbox':
            return value === true;
        case 'DatePicker':
            return typeof value === 'string' && value !== '' ? value.slice(0, 10) : null;
        case 'DateTimePicker':
            return typeof value === 'string' && value !== '' ? value : null;
        case 'Hidden':
            return json;
        default:
            throw new Error(`Unhandled field ${JSON.stringify(component satisfies never)}`);
    }
}

/** The value of a text: `null` for an empty text of a nullable column, so that clearing it stores no value. */
export function textValue(component: TextInput | Textarea, text: string) {
    return component.nullable && text === '' ? null : text;
}

/**
 * The value of a number input's text: a number, or `null` when it is empty. Text that isn't a number, or an integer
 * that a double can't hold exactly, stays as typed, so that the server checks or decodes it exactly.
 */
export function numberValue(text: string): number | string | null {
    const trimmed = text.trim();
    if (trimmed === '') return null;
    const number = Number(trimmed);
    return Number.isFinite(number) && (!Number.isInteger(number) || Number.isSafeInteger(number)) ? number : text;
}

/** The id of the helper text of the field whose control is `id`. */
export function descriptionId(id: string) {
    return `${id}-description`;
}

/** The id of the error of the field whose control is `id`. */
export function errorId(id: string) {
    return `${id}-error`;
}

/** The components that `operation`'s page shows. */
export function shownComponents(components: AnyComponent[], operation: Operation) {
    return components.filter(
        (component) =>
            !('hiddenOn' in component && Array.isArray(component.hiddenOn) && component.hiddenOn.includes(operation)),
    );
}

/** The built-in fields that `operation`'s page shows, inside layouts or not. Entries write nothing, so they aren't. */
export function shownFields(components: AnyComponent[], operation: Operation): FieldComponent[] {
    return shownComponents(components, operation).flatMap((component) => {
        if (!isBuiltin(component) || isEntry(component)) return [];
        return isLayout(component) ? shownFields(component.children, operation) : [component];
    });
}
