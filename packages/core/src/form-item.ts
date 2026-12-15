import type { FormDataConvertible } from '@inertiajs/core';
import { isBuiltin, shownFields } from './components';
import type { FieldState } from './expr';
import { itemPatches, resolveForm } from './form-patches';
import { changeField, fieldReader, type FormSnapshot, type FormStore } from './form-store';
import {
    copyNotification,
    derivedValues,
    followers,
    isLocked,
    runTransform,
    transformState,
    type FormValues,
} from './form-values';
import type { Translator } from './i18n';
import { isObject } from './json';
import { keepLast } from './keep-last';
import type { Component, Notification } from './contract.gen';

type Tools = { t: Translator; notify: (notification: Notification) => void };

export function itemReader(form: () => FormStore, tools: () => Tools): FormStore['item'] {
    const items = new Map<string, FormStore>();
    return (list, index) => {
        const path = `${list}.${index}`;
        let item = items.get(path);
        if (!item) {
            item = createItem(form(), list, index, tools);
            items.set(path, item);
        }
        return item;
    };
}

// A list field's item as a form of its own, whose names are the item's. What it writes goes through the list, as what
// the user gave the list itself, and what it asks of the server names its fields by their paths.
function createItem(form: FormStore, list: string, index: number, tools: () => Tools): FormStore {
    const fieldsOf = keepLast(shownFields);
    const patchesOf = keepLast(itemPatches);
    const errorsOf = keepLast(errorsUnder);
    const resolve = keepLast(resolveForm);
    const disable = keepLast(
        (states: ReadonlyMap<string, FieldState>) =>
            new Map([...states].map(([name, state]): [string, FieldState] => [name, { ...state, disabled: true }])),
    );

    const snapshotOf = keepLast((whole: FormSnapshot): FormSnapshot => {
        const { path, children, values, siblings } = itemAt(whole, list, index);
        const fields = fieldsOf(children, whole.operation);
        const patches = patchesOf(whole.patches, path);
        const { states, unsettled, values: submitted } = resolve(fields, values, whole.operation, patches);
        const errors = errorsOf(whole.errors, path);
        return {
            ...whole,
            components: children,
            record: values,
            siblings,
            fields,
            values,
            states: isListDisabled(whole, list) ? disable(states) : states,
            patches,
            submitted,
            errors:
                unsettled.length === 0
                    ? errors
                    : {
                          ...Object.fromEntries(unsettled.map((name) => [name, tools().t('forms.unsettled')])),
                          ...errors,
                      },
            isEditing: false,
            runningAction: null,
        };
    });
    const getSnapshot = () => snapshotOf(form.getSnapshot());
    const pathOf = (name: string) => `${itemAt(form.getSnapshot(), list, index).path}.${name}`;

    const setValue = (name: string, value: FormDataConvertible) => {
        const whole = form.getSnapshot();
        const { fields, values } = getSnapshot();
        const field = whole.fields.find((candidate) => candidate.name === list);
        const items = whole.values[list];
        if (!field || !Array.isArray(items) || index >= items.length) return;
        const next: FormValues = {
            ...values,
            ...derivedValues(fields, followers(fields, values), name, { ...values, [name]: value }),
            [name]: value,
        };
        const isBlock = field.component === 'Builder';
        changeField(
            form,
            field,
            items.map((item, at) => (at !== index ? item : isBlock ? { ...(item as FormValues), data: next } : next)),
        );
    };

    const isFieldLocked = (name: string) => {
        const state = getSnapshot().states.get(name);
        return isListDisabled(form.getSnapshot(), list) || !!state?.hidden || !!state?.disabled;
    };

    const item: FormStore = {
        ...form,
        getSnapshot,
        getField: fieldReader(getSnapshot),
        item: itemReader(() => item, tools),
        setValue,
        updateState: (name, wait) => form.updateState(pathOf(name), wait),
        flushState: (name) => form.flushState(pathOf(name)),
        moveItems: (name, from) => form.moveItems(pathOf(name), from),
        validate: (only, onValid) => form.validate(only.map(pathOf), onValid),
        // An item's fields validate with the save: a server may match a Precognition request's names to columns alone.
        validateField: () => {},
        // The server runs no action on an item.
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
    return item;
}

type ItemAt = { path: string; children: Component[]; values: FormValues; siblings: FormValues[] };

const NONE: Component[] = [];
const EMPTY: FormValues = {};

// An item that is gone, or isn't what its list holds, such as a block of no declared type, has no fields.
function itemAt({ fields, values }: FormSnapshot, list: string, index: number): ItemAt {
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

function isListDisabled({ operation, fields, states }: FormSnapshot, list: string): boolean {
    const field = fields.find(({ name }) => name === list);
    const state = states.get(list);
    return !field || operation === 'view' || isLocked(field, operation) || !!state?.hidden || !!state?.disabled;
}

function errorsUnder(errors: Record<string, string>, path: string): Record<string, string> {
    const prefix = `${path}.`;
    return Object.fromEntries(
        Object.entries(errors).flatMap(([key, message]) =>
            key.startsWith(prefix) ? [[key.slice(prefix.length), message]] : [],
        ),
    );
}
