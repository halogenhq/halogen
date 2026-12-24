import {
    changeField,
    descriptionId,
    errorId,
    hintId,
    isDisabled,
    leaveField,
    type FieldComponent,
    type FieldSnapshot,
    type FieldState,
    type FormField,
    type Operation,
} from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import { hasHelperText, hasHint } from '@/components/fields/field-label';
import type { FormContext } from './context';

export type ControlBindings = ReturnType<typeof controlProps>;

// What every control takes, with the listeners of its events.
export function controlProps(
    component: FormField,
    { value, state, error }: FieldSnapshot,
    { store, operation, idPrefix = '' }: FormContext,
    disablesReadOnly: boolean,
) {
    const id = idPrefix + component.name;
    return {
        value,
        onChange: (next: FormDataConvertible) => changeField(store, component, next),
        onBlur: () => leaveField(store, component, operation),
        id,
        ariaDescribedBy:
            [hasHelperText(component) && descriptionId(id), hasHint(component) && hintId(id), error && errorId(id)]
                .filter(Boolean)
                .join(' ') || undefined,
        error,
        disabled: isControlDisabled(component, state, operation, disablesReadOnly),
    };
}

// The View page shows the form read-only, and a read-only field is disabled too when its control `disablesReadOnly`.
export function isControlDisabled(
    component: FormField,
    state: FieldState,
    operation: Operation,
    disablesReadOnly: boolean,
): boolean {
    return (
        operation === 'view' ||
        state.hidden ||
        state.disabled ||
        isDisabled(component, operation) ||
        (!!component.readOnly && disablesReadOnly)
    );
}

// Fused fields keep their labels for screen readers alone.
export function inGroup<C extends FormField>(component: C, context: FormContext): C {
    return context.fused ? { ...component, hiddenLabel: true } : component;
}

// Core's `inline-label` puts the label beside the control once the field's grid is `sm` wide.
export function inlineLabel(component: FormField, context: FormContext) {
    return component.inlineLabel || context.inlineLabel ? 'inline-label' : undefined;
}

// `required` when `requiredOn` names the page or `requiredWhen` holds.
export function onPage<C extends FormField>(component: C, operation: Operation, requiredWhen: boolean): C {
    const required = component.required || (component.requiredOn ?? []).includes(operation) || requiredWhen;
    return required === component.required ? component : { ...component, required };
}

const READ_ONLY = new Set<FieldComponent['component']>([
    'TextInput',
    'Textarea',
    'Select',
    'DateTimePicker',
    'TimePicker',
    'ColorPicker',
    'PhoneInput',
    'OneTimeCodeInput',
    'TagsInput',
    'KeyValue',
    'FileUpload',
    'RichEditor',
    'MarkdownEditor',
    'CodeEditor',
    'Slider',
]);

// Whether the field's control shows a read-only value itself, as a text input does.
export function showsReadOnly(component: FieldComponent) {
    return READ_ONLY.has(component.component);
}
