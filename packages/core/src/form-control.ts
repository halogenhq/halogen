/** @module @internal */

// `@halogenhq/core/form-control`: what a field's control takes, and the ones that the focus goes to.
import type { FormDataConvertible } from '@inertiajs/core';
import { isBuiltin, type FieldComponent, type FormField } from './components';
import type { FieldBase, FusedGroup, Operation, Component, Select } from './contract.gen';
import type { FieldState } from './expr';
import { descriptionId, errorId, hintId } from './field-text';
import { changeField, leaveField, type FieldSnapshot, type FormStore } from './form-store';
import { isDisabled } from './form-values';

export { inShownLocale, isTranslatable, shownLocales } from './form-locales';

type FormContext = { store: FormStore; operation: Operation; idPrefix?: string };

export function hasHelperText(component: FieldBase) {
    return !!(component.helperText || component.helperTextHtml);
}

export function hasHint(component: FieldBase) {
    return !!(component.hint || component.hintHtml || component.hintIcon);
}

// The ids of the texts that describe the control of `id`.
export function describedBy(component: FieldBase, id: string, error?: string) {
    return (
        [hasHelperText(component) && descriptionId(id), hasHint(component) && hintId(id), error && errorId(id)]
            .filter(Boolean)
            .join(' ') || undefined
    );
}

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
        ariaDescribedBy: describedBy(component, id, error),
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

// `required` when `requiredOn` names the page or `requiredWhen` holds. A View page takes no input, so it requires no field
// and no column of a repeater's table.
export function onPage<C extends FormField>(component: C, operation: Operation, requiredWhen: boolean): C {
    if (operation === 'view') {
        const table = 'table' in component && Array.isArray(component.table) && component.table;
        if (table && table.some(({ required }) => required)) {
            return { ...component, required: false, table: table.map((column) => ({ ...column, required: false })) };
        }
        return component.required ? { ...component, required: false } : component;
    }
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

// Focuses the first invalid control past the field of `after`, and from the top when none is. The `invalid` event that
// the browser's own validation sends opens the tabs, the sections and the items around it.
export function focusError(container: HTMLElement, after?: Element | null) {
    const controls = [...container.querySelectorAll<HTMLElement>('[aria-invalid="true"]')];
    const field = after?.closest('[data-halogen-field]');
    const next = controls.findIndex(
        (control) =>
            !after ||
            (after.compareDocumentPosition(control) & Node.DOCUMENT_POSITION_FOLLOWING &&
                (!field || control.closest('[data-halogen-field]') !== field)),
    );
    // A field marks its control, or with a group such as a radio's, each of its controls, `aria-invalid`. One that a
    // condition hides is disabled, and one that doesn't take the focus gives it to the next.
    for (const control of [...controls.slice(Math.max(next, 0)), ...controls.slice(0, Math.max(next, 0))]) {
        if (control.matches(':disabled')) continue;
        control.dispatchEvent(new Event('invalid'));
        control.focus();
        if (document.activeElement === control) return;
    }
}

// A field, the group of controls of one such as a radio's, or a translatable one in two locales.
const FIELD = '[data-slot="field"], [data-slot="field-set"], [data-halogen-locales]';

// The nearest field around `target` whose heading names one of `names` by its control's id (`data-field-control`), so
// that a field of a repeater's item tells the repeater's own name. A heading precedes its field's control, so the first
// heading in a field's box is its own.
export function fieldOf(target: Element, root: Element, names: ReadonlySet<string>): string | null {
    for (
        let node = target.closest(FIELD);
        node && root.contains(node);
        node = node.parentElement?.closest(FIELD) ?? null
    ) {
        const id = node.querySelector('[data-field-control]')?.getAttribute('data-field-control');
        if (id && names.has(id)) return id;
    }
    return null;
}

// A select's chips take the start of its box, and a prefix the place before it.
export function hasRoomForLabel({ prefix, prefixIcon, suffix, suffixIcon, ...select }: Select): boolean {
    const hasChips =
        select.multiple && (select.relationship || select.searchResults || select.searchable || select.reorderable);
    return !prefix && !prefixIcon && !suffix && !suffixIcon && !hasChips;
}

// The password's label line takes the link unless the host's form gives that line something else, or has no such field.
export function hasRoomForLink(component: Component) {
    return (
        isBuiltin(component) &&
        component.component === 'TextInput' &&
        component.name === 'password' &&
        !component.hiddenLabel &&
        !component.inlineLabel &&
        !component.hintActions?.length &&
        !hasHint(component)
    );
}

// Fused fields keep their labels for screen readers alone.
export function inGroup<C extends FormField>(component: C, { fused }: { fused?: boolean }): C {
    return fused ? { ...component, hiddenLabel: true } : component;
}

// A fused group's label and notes, as those of the one field that it reads as. A View page shows a field's label alone.
export function groupField(group: FusedGroup, readOnly: boolean): FieldBase {
    const { label, hint, hintHtml, helperText, helperTextHtml } = group;
    const field = { name: '', label, required: false };
    return readOnly ? field : { ...field, hint, hintHtml, helperText, helperTextHtml };
}

// `inline-label` puts the label beside the control once the field's grid is `sm` wide.
export function inlineLabel(component: FormField, context: { inlineLabel?: boolean }): string | undefined {
    return component.inlineLabel || context.inlineLabel ? 'inline-label' : undefined;
}
