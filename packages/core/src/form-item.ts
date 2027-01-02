import type { FormDataConvertible } from '@inertiajs/core';
import { entriesAsText, isBuiltin, isRelatedRecord, shownFields, type FormField } from './components';
import type { FieldState } from './expr';
import { hasError } from './field-text';
import { outerNames, valueAround } from './form-around';
import { itemPatches, resolveForm } from './form-patches';
import { changeField, fieldReader, flushField, isFieldLocked, type FormSnapshot, type FormStore } from './form-store';
import {
    copyNotification,
    derivedValues,
    followers,
    runTransform,
    transformState,
    type FormValues,
} from './form-values';
import type { Translator } from './i18n';
import { isObject, sameJson } from './json';
import { keepLast } from './keep-last';
import type { Component, Notification, SaveButton } from './contract.gen';

type Tools = { t: Translator; notify: (notification: Notification) => void };

export function nestedForms(form: () => FormStore, tools: () => Tools): Pick<FormStore, 'item' | 'related'> {
    const nested = new Map<string, FormStore>();
    const kept = (path: string, create: () => Place) => {
        let store = nested.get(path);
        if (!store) {
            store = createNested(form(), create(), tools);
            nested.set(path, store);
        }
        return store;
    };
    return {
        item: (list, index) => kept(`${list}.${index}`, () => itemPlace(list, index)),
        related: (relationship) => kept(relationship, () => relatedPlace(relationship)),
    };
}

// Where a nested form's values are in the form around it: in the value of its field `name`.
type Place = {
    name: string;
    at: (whole: FormSnapshot) => Nested;
    // The field's value with `next` in the place of the nested form's, or `undefined` once that is gone.
    put: (field: FormField, whole: FormValues, next: FormValues) => FormDataConvertible | undefined;
};

type Nested = { path: string; children: Component[]; values: FormValues; siblings: FormValues[] };

// A list field's item, or a related record, as a form of its own, whose names are its own. What it writes goes through
// the field, as what the user gave the field itself, and what it asks of the server names its fields by their paths.
function createNested(form: FormStore, place: Place, tools: () => Tools): FormStore {
    const fieldsOf = keepLast(shownFields);
    const asText = keepLast(entriesAsText);
    const patchesOf = keepLast(itemPatches);
    const errorsOf = keepLast(entriesUnder<string>);
    const suggestionsOf = keepLast(entriesUnder<FormSnapshot['suggestions'][string]>);
    const uploadsOf = keepLast(entriesUnder<FormSnapshot['uploads'][string]>);
    const keysOf = keepLast(entriesUnder<string[]>);
    const resolve = keepLast(resolveForm);
    const outerOf = keepLast(outerNames);
    const aroundOf = keepLast((names: string[], ...values: FormValues[string][]): FormValues =>
        Object.fromEntries(names.map((name, index) => [name, values[index]])),
    );
    const disable = keepLast(
        (states: ReadonlyMap<string, FieldState>) =>
            new Map([...states].map(([name, state]): [string, FieldState] => [name, { ...state, disabled: true }])),
    );

    const snapshotOf = keepLast((whole: FormSnapshot): FormSnapshot => {
        const { path, children, values, siblings } = place.at(whole);
        const fields = fieldsOf(children, whole.operation);
        const patches = patchesOf(whole.patches, path);
        const outer = outerOf(children);
        const around = aroundOf(outer, ...outer.map((name) => valueAround(whole, name)));
        const resolved = resolve(fields, values, whole.operation, patches, undefined, around);
        const { states, unsettled } = resolved;
        const errors = errorsOf(whole.errors, path);
        return {
            ...whole,
            components: asText(children),
            record: values,
            siblings,
            around: whole,
            fields,
            values,
            states: isFieldDisabled(whole, place.name) ? disable(states) : states,
            patches,
            submitted: { ...resolved.values, ...around },
            suggestions: suggestionsOf(whole.suggestions, path),
            uploads: uploadsOf(whole.uploads, path),
            itemKeys: keysOf(whole.itemKeys, path),
            errors:
                unsettled.length === 0
                    ? errors
                    : {
                          ...Object.fromEntries(unsettled.map((name) => [name, tools().t('forms.unsettled')])),
                          ...errors,
                      },
            isEditing: false,
            saveButtons: NO_BUTTONS,
            runningAction: null,
        };
    });
    const getSnapshot = () => snapshotOf(form.getSnapshot());
    const pathOf = (name: string) => `${place.at(form.getSnapshot()).path}.${name}`;

    const setValue = (name: string, value: FormDataConvertible) => {
        const whole = form.getSnapshot();
        const { fields, values, errors } = getSnapshot();
        const field = whole.fields.find((candidate) => candidate.name === place.name);
        const derived = derivedValues(fields, followers(fields, values, whole.operation), name, {
            ...values,
            [name]: value,
        });
        const next: FormValues = { ...values, ...derived, [name]: value };
        const written = field && place.put(field, whole.values, next);
        if (written === undefined) return;
        for (const other of fields) {
            const isCorrected = hasError(errors, other.name) && !sameJson(values[other.name], next[other.name]);
            if (isCorrected) nested.clearErrors(other.name, other);
        }
        changeField(form, field as FormField, written);
    };

    const isFieldLocked = (name: string) => {
        const state = getSnapshot().states.get(name);
        return isFieldDisabled(form.getSnapshot(), place.name) || !!state?.hidden || !!state?.disabled;
    };

    const nested: FormStore = {
        ...form,
        getSnapshot,
        getField: fieldReader(getSnapshot),
        ...nestedForms(() => nested, tools),
        setValue,
        clearErrors: (path, field) => form.clearErrors(pathOf(path), field),
        updateState: (name, wait) => form.updateState(pathOf(name), wait),
        flushState: (name) => form.flushState(pathOf(name)),
        leaveItem: () => {
            const list = form.getSnapshot().fields.find(({ name }) => name === place.name);
            if (list) flushField(form, list);
        },
        moveItems: (name, from, write) => form.moveItems(pathOf(name), from, write),
        holdUpload: (name, file) => form.holdUpload(pathOf(name), file),
        validate: (only, onValid) => form.validate(only.map(pathOf), onValid),
        acceptSuggestion: (name) => form.acceptSuggestion(pathOf(name)),
        dismissSuggestion: (name) => form.dismissSuggestion(pathOf(name)),
        // Its fields validate with the save: a server may match a Precognition request's names to columns alone.
        validateField: () => {},
        // The server runs no action on it.
        actionState: ({ transform }) =>
            transform ? transformState(transform, getSnapshot().operation, isFieldLocked) : undefined,
        runAction: ({ transform }) => {
            if (!transform) return;
            const { fields, values } = getSnapshot();
            const { t, notify } = tools();
            runTransform(transform, {
                fields,
                values,
                isLocked: isFieldLocked,
                setValue,
                copied: (done) => notify(copyNotification(t, done)),
            });
        },
    };
    return nested;
}

const NONE: Component[] = [];
const EMPTY: FormValues = {};
const NO_BUTTONS: SaveButton[] = [];

function itemPlace(list: string, index: number): Place {
    return {
        name: list,
        at: (whole) => itemAt(whole, list, index),
        put: (field, values, next) => {
            const items = values[list];
            if (!Array.isArray(items) || index >= items.length) return undefined;
            const isBlock = field.component === 'Builder';
            return items.map((item, at) =>
                at !== index ? item : isBlock ? { ...(item as FormValues), data: next } : next,
            );
        },
    };
}

function relatedPlace(relationship: string): Place {
    return {
        name: relationship,
        at: ({ fields, values }) => {
            const field = fields.find(({ name }) => name === relationship);
            const record = values[relationship];
            return {
                path: relationship,
                children: field && isRelatedRecord(field) ? field.children : NONE,
                values: isObject(record) ? (record as FormValues) : EMPTY,
                siblings: [],
            };
        },
        put: (_, __, next) => next,
    };
}

// An item that is gone, or isn't what its list holds, such as a block of no declared type, has no fields.
function itemAt({ fields, values }: FormSnapshot, list: string, index: number): Nested {
    const field = fields.find(({ name }) => name === list);
    const items = values[list];
    const all: unknown[] = Array.isArray(items) ? items : [];
    const item = all[index];
    const others = all.filter((other, at): other is FormValues => at !== index && isObject(other));
    const path = `${list}.${index}`;
    if (field && isBuiltin(field) && field.component === 'Builder') {
        const type = isObject(item) ? item.type : undefined;
        return {
            path: `${path}.data`,
            children: field.blocks.find(({ name }) => name === type)?.children ?? NONE,
            values: isObject(item) && isObject(item.data) ? (item.data as FormValues) : EMPTY,
            siblings: others.flatMap(({ type: other, data }) =>
                other === type && isObject(data) ? [data as FormValues] : [],
            ),
        };
    }
    return {
        path,
        children: field && isBuiltin(field) && field.component === 'Repeater' ? field.children : NONE,
        values: isObject(item) ? (item as FormValues) : EMPTY,
        siblings: others,
    };
}

function isFieldDisabled(form: FormSnapshot, name: string): boolean {
    return form.operation === 'view' || isFieldLocked(form, name);
}

// What the form holds by path of an item's fields, by their names in the item.
function entriesUnder<T>(entries: Readonly<Record<string, T>>, path: string): Record<string, T> {
    const prefix = `${path}.`;
    return Object.fromEntries(
        Object.entries(entries).flatMap(([key, entry]) =>
            key.startsWith(prefix) ? [[key.slice(prefix.length), entry]] : [],
        ),
    );
}
