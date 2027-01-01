import type { FormDataConvertible, UseFormSubmitOptions } from '@inertiajs/core';
import { isCustomField, isRelatedRecord, type FormField } from './components';
import type { FieldState } from './expr';
import { validatesOnBlur } from './field-text';
import { liveCurrency } from './form-around';
import { inLocaleOf, isTranslatable, withLocaleValue } from './form-locales';
import type { FieldConflict } from './form-merge';
import { initialValue, isLocked, transformState, type FormValues } from './form-values';
import type { PendingUpload } from './upload';
import type {
    Component,
    EditSuggestion,
    FieldPatch,
    FormAction,
    FormLocales,
    Operation,
    RecordActionState,
    ResourceRecord,
    SaveButton,
} from './contract.gen';

export type AutosaveStatus = 'saving' | 'saved';

// Why the form isn't saved: the browser was offline, so the save never left. The server didn't answer, and may have
// saved it. Or it was refused, whose reason a toast words. The errors of a save that the server found invalid are the
// form's `errors`.
export type SaveFailure = 'offline' | 'unreachable' | 'refused';

// What a form shows, or an item of one of its list fields or a related record, whose names are then its own.
export type FormSnapshot = {
    components: Component[];
    operation: Operation;
    // What the entries show: the record, a modal's fill or the item.
    record?: ResourceRecord;
    // An item's alone: the values of the list's others, of the same type of block.
    siblings: Record<string, unknown>[];
    // The form that the item is in.
    around: FormSnapshot | null;
    // Inside layouts or not.
    fields: FormField[];
    values: FormValues;
    // What each field's conditions and the live fields' `patches` make of it.
    states: ReadonlyMap<string, FieldState>;
    // What the live fields' hooks changed, by field, or by an item's field's path, as `sections.2.data.title`.
    patches: Record<string, FieldPatch>;
    // What each list whose items came, went or moved draws them under, by field, or by the path of an item's list
    // (`itemKeys`).
    itemKeys: Readonly<Record<string, string[]>>;
    // The files on their way to the file fields, and those that failed, by field, or by an item's field's path.
    uploads: Readonly<Record<string, readonly PendingUpload[]>>;
    // What the form would send, which the conditions of a layout or a callout read, with what an item's read of the forms
    // around it by those names, as `../title`.
    submitted: FormValues;
    // The server's, and one for each field whose conditions never settle.
    errors: Record<string, string>;
    isDirty: boolean;
    // An edit page that saves, whose sections may save alone and which takes another user's save of its record.
    isEditing: boolean;
    processing: boolean;
    uploading: boolean;
    validating: boolean;
    // Until the user saves the form.
    autosave: AutosaveStatus | null;
    // The last save's, until the next one goes.
    failure: SaveFailure | null;
    // The buttons beside the form's own save that it offers as it stands.
    saveButtons: SaveButton[];
    // The fields that this form and a save that overtook it both changed.
    conflicts: FieldConflict[];
    // The same of another user's save that the page reloaded.
    recordConflicts: FieldConflict[];
    // The values that the assistant suggests, by field, or by an item's field's path, as `chapters.2.title`.
    suggestions: Readonly<Record<string, FieldSuggestion>>;
    // The form action that runs on the server, which keeps the others from running.
    runningAction: string | null;
    // The content locales of a form with translatable fields, the one that it shows them in, and the one that it shows
    // beside it, if the user asked for a second.
    locales: FormLocales | undefined;
    locale: string | null;
    secondLocale: string | null;
};

// A value that the assistant suggests for a field, which the field shows until the user accepts or dismisses it.
export type FieldSuggestion = { value: FormDataConvertible; label: string };

// An upload that the form holds, whose field may be at another path by now, or gone with its item.
export type HeldUpload = {
    update: (change: Pick<PendingUpload, 'progress'> | Required<Pick<PendingUpload, 'error'>>) => void;
    // Writes what `change` makes of the field's value, as the user would.
    finish: (change: (value: unknown) => FormDataConvertible) => void;
};

export type FieldSnapshot = {
    value: FormDataConvertible | undefined;
    state: FieldState;
    error: string | undefined;
    patch: FieldPatch | undefined;
    suggestion: FieldSuggestion | undefined;
};

// The modal of a form action: what it holds, which takes the server's errors in it, and what closes it once the action
// has run.
export type FormActionModal = { form: FormStore; onDone: () => void };

// A form, the same object for as long as it lives, which a renderer follows through `subscribe`.
export type FormStore = {
    subscribe: (listener: () => void) => () => void;
    // The same object until something changes.
    getSnapshot: () => FormSnapshot;
    // The same object until the field changes.
    getField: (name: string) => FieldSnapshot;
    // The item of the list field `list`, or the data of its block, as a form of its own.
    item: (list: string, index: number) => FormStore;
    // The related record that a layout edits under the name `relationship`, as a form of its own.
    related: (relationship: string) => FormStore;
    // Writes what the user gave the field, and the fields that still follow it derive theirs. A translatable field takes
    // it in the locale that the form shows.
    setValue: (name: string, value: FormDataConvertible) => void;
    // Shows the translatable fields in `locale`, keeping every locale's unsaved input. The second one trades places.
    setLocale: (locale: string) => void;
    // Shows them in `locale` too, or in the first that doesn't show yet when that is none of them, and `null` in one alone.
    setSecondLocale: (locale: string | null) => void;
    // The same form with its translatable fields in `locale`.
    inLocale: (locale: string) => FormStore;
    setErrors: (errors: Record<string, string>) => void;
    // Takes away the errors of the field at `path` once its value changed (`errorsAfterChange`).
    clearErrors: (path: string, field: FormField) => void;
    // `wrap` places the values in a larger body, such as a bulk action's beside its selection.
    submit: (
        method: 'post' | 'patch',
        url: string,
        options?: UseFormSubmitOptions,
        wrap?: (values: FormValues) => object,
    ) => void;
    // Saves the form where its `endpoint` does, with the values that the button sets. The form keeps its own until the
    // save is accepted.
    saveWith: (button: SaveButton, options?: UseFormSubmitOptions) => void;
    // Sends the save that failed again, with the form's latest values, and those of the button that sent it.
    retry: () => void;
    // The same as the browser is back online, for a save that the server can't have run, or whose version it checks.
    resume: () => void;
    // Saves the fields `only` of an edit page, and keeps the changes to the others, unsaved.
    saveAlone: (only: string[]) => void;
    // Sends the form to the live field's hook, at once, once its value has been still for `wait` milliseconds, or with
    // `Infinity` as `flushState` asks.
    updateState: (name: string, wait?: number) => void;
    flushState: (name: string) => void;
    // In the form of an item, as the user leaves one of its fields or changes its lists.
    leaveItem?: () => void;
    // The list's item at each index `i` was at `from[i]`, or is new at `-1`, once `write` has written the list.
    moveItems: (list: string, from: number[], write: () => void) => void;
    // Runs `onValid` once the server finds no error in the fields, or at once in a form that saves nowhere.
    validate: (only: string[], onValid: () => void) => void;
    validateField: (name: string) => void;
    // Holds a file that the file field uploads, which follows its item as it moves, and stops with it.
    holdUpload: (name: string, file: Pick<PendingUpload, 'name' | 'controller'>) => HeldUpload;
    dropUpload: (key: number) => void;
    // Counts an upload as pending until the returned function ends it.
    trackUpload: () => () => void;
    // `undefined` when the page doesn't show the action.
    actionState: (action: FormAction) => RecordActionState | undefined;
    // An action whose modal collected something runs with it, from `modal`.
    runAction: (action: FormAction, modal?: FormActionModal) => void;
    // Shows the form of a form action's modal as sending while the action runs.
    setProcessing: (processing: boolean) => void;
    // Takes their values of the fields `theirs`, keeps this form's of the others, and saves.
    resolveConflicts: (theirs: string[]) => void;
    dismissConflicts: () => void;
    // Merges the record as another user saved it, from `snapshot`, the values as the reload began.
    mergeRecord: (record: ResourceRecord, snapshot: FormValues) => void;
    // As `resolveConflicts`, without saving.
    resolveRecordConflicts: (theirs: string[]) => void;
    // Shows the assistant's values beside the fields that the user may fill, until the user accepts or dismisses them.
    suggest: (suggestions: EditSuggestion[]) => void;
    // Writes the field's suggested value as the user would.
    acceptSuggestion: (name: string) => void;
    dismissSuggestion: (name: string) => void;
    // Writes every suggested value, but where the user edited the field since it came, which keeps the edit.
    acceptSuggestions: () => void;
    dismissSuggestions: () => void;
};

const settled: FieldState = { hidden: false, required: false, disabled: false };

// A translatable field reads its value and its error in the locale that the form shows.
export function fieldReader(getSnapshot: () => FormSnapshot): FormStore['getField'] {
    const shown = new Map<string, FieldSnapshot>();
    return (name) => {
        const { fields, values, states, errors, patches, suggestions, locale } = getSnapshot();
        const last = shown.get(name);
        const component = fields.find((candidate) => candidate.name === name);
        const currency = component && liveCurrency(getSnapshot(), component);
        const state = { ...(states.get(name) ?? settled), ...(currency && { currency }) };
        const translated = locale !== null && component !== undefined && isTranslatable(component);
        const field: FieldSnapshot = {
            value: translated ? localeValue(component, values[name], locale) : values[name],
            state: last && sameState(last.state, state) ? last.state : state,
            error: (translated ? errors[`${name}.${locale}`] : undefined) ?? errors[name],
            patch: patches[name],
            // A translatable field's suggestion is for one locale's value, which shows while the form shows that locale.
            suggestion: translated ? suggestions[`${name}.${locale}`] : suggestions[name],
        };
        if (
            last &&
            last.value === field.value &&
            last.state === field.state &&
            last.error === field.error &&
            last.patch === field.patch &&
            last.suggestion === field.suggestion
        ) {
            return last;
        }
        shown.set(name, field);
        return field;
    };
}

// The store as `form` has it, for what reads it by its methods. That is the store itself but while a part takes over what
// the server drew, which the form may have changed since.
/** @internal */
export function storeAt(store: FormStore, form: FormSnapshot): FormStore {
    if (form === store.getSnapshot()) return store;
    const getSnapshot = () => form;
    return {
        ...store,
        getSnapshot,
        getField: fieldReader(getSnapshot),
        actionState: (action) =>
            action.transform
                ? transformState(action.transform, form.operation, (name) => isFieldLocked(form, name))
                : store.actionState(action),
    };
}

// Whether the user can't change the field, or the form doesn't have it.
export function isFieldLocked({ fields, states, operation }: FormSnapshot, name: string): boolean {
    const field = fields.find((candidate) => candidate.name === name);
    const state = states.get(name);
    return !field || isLocked(field, operation) || !!state?.hidden || !!state?.disabled;
}

// As the field would start with its value in that locale, such as an empty text for one that its map lacks.
function localeValue(field: FormField, value: FormDataConvertible | undefined, locale: string) {
    return initialValue({ ...field, translatable: false } as FormField, inLocaleOf(value, locale));
}

function sameState(a: FieldState, b: FieldState) {
    return a.hidden === b.hidden && a.required === b.required && a.disabled === b.disabled && a.currency === b.currency;
}

export function changeField(store: FormStore, { name, live }: FormField, value: FormDataConvertible) {
    const { fields, values } = store.getSnapshot();
    store.setValue(name, value);
    // A searched choice was one of the options of the value that this replaces.
    if (values[name] !== value) {
        for (const field of fields) {
            if (isSearchedFrom(field, name)) store.setValue(field.name, field.multiple ? [] : null);
        }
    }
    if (live) store.updateState(name, live.onBlur ? Infinity : live.debounce || undefined);
}

function isSearchedFrom(field: FormField, name: string): field is Extract<FormField, { component: 'Select' }> {
    return (
        field.component === 'Select' &&
        !isCustomField(field) &&
        !!field.searchResults &&
        [field.optionsFrom].flat().includes(name)
    );
}

// Sends the change that waited for the user to be done with `field`, or with the lists around it.
export function flushField(store: FormStore, field: FormField) {
    if (field.live?.onBlur) store.flushState(field.name);
    store.leaveItem?.();
}

export function leaveField(store: FormStore, field: FormField, operation: Operation) {
    flushField(store, field);
    if (validatesOnBlur(field, operation)) store.validateField(field.name);
}

// Writes `value` at `path`, a field's name or an item's field's path, as `chapters.2.title`, as the user would.
export function changeFieldAt(store: FormStore, path: string, value: FormDataConvertible) {
    const [name, index, ...rest] = path.split('.');
    const { fields, values } = store.getSnapshot();
    const field = fields.find((candidate) => candidate.name === name);
    if (!field) return;
    if (index === undefined) {
        changeField(store, field, value);
        return;
    }
    // `title.vi` is a translatable field's value in one locale, which the field takes in its map whichever locale shows.
    if (isTranslatable(field)) {
        changeField(store, field, withLocaleValue(values[name], index, value));
        return;
    }
    if (isRelatedRecord(field)) {
        changeFieldAt(store.related(name), [index, ...rest].join('.'), value);
        return;
    }
    // A block's fields are under its `data`, which its item's form holds as its own.
    const under = field.component === 'Builder' && rest[0] === 'data' ? rest.slice(1) : rest;
    changeFieldAt(store.item(name, Number(index)), under.join('.'), value);
}
