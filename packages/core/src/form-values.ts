import type { FormDataConvertible } from '@inertiajs/core';
import { isBuiltin, isCustomField, shownFields, type FormField, type RelatedRecord } from './components';
import { derive, derivedFrom } from './derive';
import { isTranslatable } from './form-locales';
import { readDigits } from './format';
import type { Translator } from './i18n';
import { holdsNested, isObject, keyValuePairs, sameJson } from './json';
import { isBlankText } from './whitespace';
import type {
    ColorPicker,
    FieldBase,
    FieldFocus,
    FormTransform,
    Notification,
    OneTimeCodeInput,
    Operation,
    OptionLabel,
    PhoneInput,
    RecordActionState,
    TextInput,
    Textarea,
} from './contract.gen';

// A form's values by field name, as the JSON the server receives.
export type FormValues = Record<string, FormDataConvertible>;

// A field that a policy shows to some users alone, or that a condition shows or hides, tells the record's presence
// channel nothing, since the others may not see it.
export function fieldFocus(fields: FormField[], name: string | null): FieldFocus | undefined {
    if (name === null) return { path: null };
    const field = fields.find((candidate) => candidate.name === name);
    if (!field || field.visibleTo || field.visibleWhen || field.hiddenWhen) return undefined;
    return { path: field.name };
}

export function isDisabled(field: FieldBase, operation: Operation) {
    return field.disabled === true || (field.disabledOn ?? []).includes(operation);
}

// A locked field submits nothing.
export function isLocked(field: FieldBase, operation: Operation) {
    return isDisabled(field, operation) || field.readOnly === true;
}

// The fields whose value is the one they would derive follow the fields they derive it from. So does an empty one whose
// sources are empty too, as a blank create form's are, though its template has text of its own. Any other, such as a
// slug edited before, starts edited. A locked one of the edit page shows what the record holds, which no save changes.
export function followers(fields: FormField[], values: FormValues, operation: Operation): Set<string> {
    const isKept = (field: FormField) => operation === 'edit' && isLocked(field, operation);
    return new Set(fields.filter((field) => !isKept(field) && follows(field, values)).map(({ name }) => name));
}

function follows(field: FormField, values: FormValues): boolean {
    if (!field.deriveFrom) return false;
    const empty = (name: string) => values[name] == null || values[name] === '';
    if ([field.name, ...derivedFrom(field.deriveFrom)].every(empty)) return true;
    const derived = derive(field.deriveFrom.using, values[field.deriveFrom.field], values);
    return sameJson(initialValue(field, derived), values[field.name]);
}

// `values` already hold the changed value of the field `name`.
export function derivedValues(
    fields: FormField[],
    following: Set<string>,
    name: string,
    values: FormValues,
): FormValues {
    return Object.fromEntries(
        fields.flatMap((field) =>
            field.deriveFrom && derivedFrom(field.deriveFrom).includes(name) && following.has(field.name)
                ? [
                      [
                          field.name,
                          initialValue(field, derive(field.deriveFrom.using, values[field.deriveFrom.field], values)),
                      ],
                  ]
                : [],
        ),
    );
}

// Without a record, the fields start from their defaults, and a repeater from its `defaultItems`, or its `minItems`
// when that is more.
/** @internal */
export function initialValues(fields: FormField[], record?: Record<string, unknown>): FormValues {
    return Object.fromEntries(
        fields.flatMap((component) => {
            const value = record ? initialValue(component, record[component.name]) : startValue(component);
            return value === undefined ? [] : [[component.name, value]];
        }),
    );
}

function startValue(component: FormField): FormDataConvertible | undefined {
    if (isBuiltin(component) && component.component === 'Repeater') {
        const count = Math.max(component.defaultItems ?? 0, component.minItems ?? 0);
        if (count > 0) return Array.from({ length: count }, () => initialValues(shownFields(component.children)));
    }
    return givenValue(component, component.default);
}

// A field's value from what the application's code gives it, as its default or as a hook or an action sets it. A
// password takes that, though it never starts from a record's value.
export function givenValue(component: FormField, value: unknown): FormDataConvertible | undefined {
    if (isBuiltin(component) && component.component === 'TextInput' && component.type === 'password') {
        return textValue(component, typeof value === 'string' ? value : '');
    }
    return initialValue(component, value);
}

// What the browser does alone with a form action's `transform`: `set` writes, as the user would, the value that a
// field derives from another, unless the user can't change it, and `copy` puts a value on the clipboard.
export function runTransform(
    transform: FormTransform,
    form: {
        fields: FormField[];
        values: FormValues;
        isLocked: (name: string) => boolean;
        setValue: (name: string, value: FormDataConvertible) => void;
        copied: (done: boolean) => void;
    },
): void {
    switch (transform.type) {
        case 'set': {
            const field = form.fields.find((candidate) => candidate.name === transform.field);
            const value = field && givenValue(field, derive(transform.using, form.values[transform.from], form.values));
            if (value !== undefined && !form.isLocked(transform.field)) form.setValue(transform.field, value);
            return;
        }
        case 'copy': {
            const value = form.values[transform.field];
            // A page without HTTPS has no clipboard, and a browser may write to it only as the click runs.
            const write = async () => navigator.clipboard.writeText(value == null ? '' : String(value));
            void write().then(
                () => form.copied(true),
                () => form.copied(false),
            );
            return;
        }
        default:
            throw new Error(`Unknown transform ${JSON.stringify(transform satisfies never)}`);
    }
}

const SHOWN: RecordActionState = {};
const ENABLED: RecordActionState = { disabled: false };
const DISABLED: RecordActionState = { disabled: true };

// `copy` always shows, and `set` unless the page is read-only. Each state is one object, so that what follows it sees
// no change where there is none.
export function transformState(
    transform: FormTransform,
    operation: Operation,
    isLocked: (name: string) => boolean,
): RecordActionState | undefined {
    if (transform.type === 'copy') return SHOWN;
    if (operation === 'view') return undefined;
    return isLocked(transform.field) ? DISABLED : ENABLED;
}

export function copyNotification(t: Translator, done: boolean): Notification {
    return done
        ? { status: 'success', title: t('forms.actions.copied') }
        : { status: 'danger', title: t('forms.actions.copy_failed') };
}

// A field's value as it submits it: a switch is a boolean, a number input a number, a multiple select a list, and no
// value `null`. A password starts empty, whatever the record holds, a `Hidden` field without a value submits nothing,
// and a host's field starts from its JSON as it is.
export function initialValue(component: FormField, value: unknown): FormDataConvertible | undefined {
    const json = value as FormDataConvertible | undefined;
    if (isCustomField(component)) return json ?? null;
    if (isTranslatable(component)) return isObject(json) ? json : {};
    switch (component.component) {
        case 'TextInput':
            if (component.type === 'number') {
                if (typeof value === 'number') return value;
                return typeof value === 'string' ? readDigits(value) : null;
            }
            return textValue(component, component.type === 'password' || value == null ? '' : String(value));
        case 'Textarea':
            return textValue(component, value == null ? '' : String(value));
        case 'Select':
            if (component.multiple) return Array.isArray(json) ? json : [];
            return json === '' || json === undefined ? null : json;
        case 'Radio':
        case 'TreeSelect':
            return json === '' || json === undefined ? null : json;
        case 'ToggleButtons':
            if (component.multiple) return Array.isArray(json) ? json : [];
            return json === '' || json === undefined ? null : json;
        case 'Toggle':
        case 'Checkbox':
            return value === true;
        case 'DateTimePicker':
        case 'TimePicker':
        case 'IconPicker':
            return typeof value === 'string' && value !== '' ? value : null;
        case 'ColorPicker':
        case 'PhoneInput':
        case 'OneTimeCodeInput':
            return textValue(component, value == null ? '' : String(value));
        case 'TagsInput':
        case 'CheckboxList':
            return Array.isArray(json) ? json : [];
        case 'FileUpload':
            if (component.multiple) return Array.isArray(json) ? json : [];
            return typeof json === 'string' && json !== '' ? json : null;
        case 'KeyValue':
            if (component.reorderable) {
                if (!holdsNested(json)) return keyValuePairs(json);
                return isObject(json) ? Object.entries(json) : json;
            }
            return isObject(json) ? json : {};
        case 'RichEditor':
            if (component.json) return isObject(json) ? json : null;
            return typeof json === 'string' && json !== '' ? json : component.nullable ? null : '';
        case 'MarkdownEditor':
        case 'CodeEditor':
            return typeof value === 'string' && value !== '' ? value : component.nullable ? null : '';
        case 'Slider': {
            const { minValue, maxValue, range, nullable } = component;
            if (range) {
                const ends = Array.isArray(json) && json.length === 2 ? json.map(Number) : [];
                if (ends.length === 2 && ends.every(Number.isFinite)) return ends;
                return nullable ? null : [minValue, maxValue];
            }
            const number = typeof value === 'number' || typeof value === 'string' ? Number(value) : Number.NaN;
            if (value !== '' && Number.isFinite(number)) return number;
            return nullable ? null : minValue;
        }
        case 'Repeater': {
            if (!Array.isArray(json)) return [];
            const fields = shownFields(component.children);
            return json.map((item) => (isObject(item) ? { ...item, ...initialValues(fields, item) } : item));
        }
        case 'Builder': {
            if (!Array.isArray(json)) return [];
            return json.map((item) => {
                const block = isObject(item) && component.blocks.find(({ name }) => name === item.type);
                if (!block) return item;
                const data = isObject(item.data) ? item.data : {};
                return { ...item, data: { ...data, ...initialValues(shownFields(block.children), data) } };
            });
        }
        case 'RelatedRecord': {
            const fields = shownFields(component.children);
            return isObject(json) ? { ...json, ...initialValues(fields, json) } : initialValues(fields);
        }
        case 'Hidden':
            return json;
        default:
            throw new Error(`Unhandled field ${JSON.stringify(component satisfies never)}`);
    }
}

// Whether two values of a related record's layout are another record's: each holds the key of its own, or none for one
// that doesn't exist.
export function isAnotherRecord({ key }: RelatedRecord, a: unknown, b: unknown): boolean {
    const keyOf = (value: unknown) => (isObject(value) ? (value[key] ?? null) : null);
    return keyOf(a) !== keyOf(b);
}

// An empty text of a nullable column stores no value.
/** @internal */
export function textValue(component: TextInput | Textarea | ColorPicker | PhoneInput | OneTimeCodeInput, text: string) {
    return component.nullable && text === '' ? null : text;
}

// In a list's items (`inItems`), a select's label lists the options that every item chose, and the item's own is
// the one that its `value` names. Two types of a polymorphic relation may share a key, so an option that names its
// type as `parent` is the item's only while the item's type, `parent`, is that.
/** @internal */
export function chosenOptionLabel(
    label: OptionLabel | undefined,
    value: unknown,
    inItems: boolean,
    parent?: unknown,
): OptionLabel | undefined {
    if (!inItems || !Array.isArray(label) || Array.isArray(value)) return label;
    const key = optionKey(value);
    const of = parent === undefined ? undefined : optionKey(parent);
    return label.find(
        (option) => option.value === key && (of === undefined || option.parent === undefined || option.parent === of),
    )?.label;
}

// The options that the other items of a list chose, from each item's value, which may be a list: every one that isn't
// blank, but those of `own`.
/** @internal */
export function siblingChoices(values: unknown[], own: unknown): string[] {
    const keys = (value: unknown) =>
        (Array.isArray(value) ? value : [value]).map(optionKey).filter((key) => !isBlankText(key));
    const mine = new Set(keys(own));
    return [...new Set(values.flatMap(keys))].filter((key) => !mine.has(key));
}

function optionKey(value: unknown): string {
    return typeof value === 'string' || typeof value === 'number' || typeof value === 'boolean' ? String(value) : '';
}

// An empty filter is left out of the query string, so that its default holds.
/** @internal */
export function appliedFilters(values: FormValues): FormValues {
    return Object.fromEntries(
        Object.entries(values).filter(
            ([, value]) => value !== null && value !== '' && !(Array.isArray(value) && value.length === 0),
        ),
    );
}
