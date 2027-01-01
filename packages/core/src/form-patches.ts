import type { FormDataConvertible } from '@inertiajs/core';
import { isBuiltin, isRelatedRecord, shownFields, type FormField } from './components';
import { inLocale, resolveFields } from './expr';
import { translatableNames } from './form-locales';
import { givenValue, initialValues, isLocked, type FormValues } from './form-values';
import { keepIconNodes } from './icon-nodes';
import { isObject } from './json';
import type { Component, FieldPatch, FormStatePatch, Operation } from './contract.gen';

// A field that is locked on the page, or that conditions or the live fields' `patches` hide or disable, submits
// nothing, as the server ignores it, and neither does an item's field that a patch hides or disables by its path, as
// `speakers.1.role`. A patch hides, requires or disables a field on top of what its conditions make of it.
// `firstLocale` is the form's first content locale, whose value of a translatable field the expressions read.
// `around` is what an item's read of the forms around it, by those names, as `../title`.
export function resolveForm(
    fields: FormField[],
    values: FormValues,
    operation: Operation,
    patches: Record<string, FieldPatch> = {},
    firstLocale = '',
    around: FormValues = {},
) {
    const locked = fields
        .filter((field) => isLocked(field, operation) || patches[field.name]?.hidden || patches[field.name]?.disabled)
        .map(({ name }) => name);
    const shown = withoutPatchedItemFields(fields, values, operation, patches);
    const translatable = translatableNames(fields);
    const resolved = resolveFields(
        fields,
        (excluded) => {
            const submitted = { ...shown };
            for (const name of [...locked, ...excluded]) delete submitted[name];
            return submitted;
        },
        (submitted) => ({ ...inLocale(submitted, translatable, firstLocale), ...around }),
    );
    for (const [name, patch] of Object.entries(patches)) {
        const state = resolved.states.get(name);
        if (!state) continue;
        resolved.states.set(name, {
            hidden: state.hidden || patch.hidden === true,
            required: state.required || patch.required === true,
            disabled: state.disabled || patch.disabled === true,
        });
    }
    return resolved;
}

// The field takes the value as it would its default, and a path that names no field gives `undefined`.
export function withStateValue(
    fields: FormField[],
    values: FormValues,
    path: string,
    value: unknown,
): FormValues | undefined {
    return withValueAt(fields, values, path, (field) => givenValue(field, value));
}

// The list at `path` in the order that `from` gives by the items' places before, where `null` adds an item that starts
// at its fields' defaults. A path that names no list, or a place that the list doesn't have, gives `undefined`.
export function withItemsFrom(
    fields: FormField[],
    values: FormValues,
    path: string,
    from: (number | null)[],
    operation: Operation,
): { values: FormValues; label: string } | undefined {
    let label = '';
    const next = withValueAt(fields, values, path, (field, list) => {
        if (!isBuiltin(field) || field.component !== 'Repeater' || !Array.isArray(list)) return undefined;
        if (from.some((place) => place !== null && place >= list.length)) return undefined;
        label = field.label;
        return from.map((place) =>
            place === null ? initialValues(shownFields(field.children, operation)) : list[place],
        );
    });
    return next && { values: next, label };
}

// `path` is a field's name, or the path of a field of a list's item, as `speakers.1.role` or a block's
// `sections.2.data.title`, deeper for a list in the items, or of a related record's, as `customer.email`.
function withValueAt(
    fields: FormField[],
    values: FormValues,
    path: string,
    change: (field: FormField, value: FormDataConvertible | undefined) => FormDataConvertible | undefined,
): FormValues | undefined {
    const [name, ...rest] = path.split('.');
    const field = fields.find((candidate) => candidate.name === name);
    if (!field) return undefined;
    if (rest.length === 0) {
        const shown = change(field, values[name]);
        return shown === undefined ? undefined : { ...values, [name]: shown };
    }
    if (isRelatedRecord(field)) {
        const record = values[name];
        const own = isObject(record) ? record : {};
        const next = withValueAt(shownFields(field.children), own, rest.join('.'), change);
        return next && { ...values, [name]: next };
    }
    const [index, ...within] = rest;
    const list = values[name];
    const position = Number(index);
    const item = Array.isArray(list) && Number.isInteger(position) ? list[position] : undefined;
    if (!isBuiltin(field) || !isObject(item)) return undefined;
    let next: FormDataConvertible | undefined;
    if (field.component === 'Repeater') {
        next = withValueAt(shownFields(field.children), item, within.join('.'), change);
    } else if (field.component === 'Builder' && within[0] === 'data') {
        const block = field.blocks.find(({ name }) => name === item.type);
        const data = isObject(item.data) ? item.data : {};
        const set = block && withValueAt(shownFields(block.children), data, within.slice(1).join('.'), change);
        next = set && { ...item, data: set };
    }
    if (next === undefined || !Array.isArray(list)) return undefined;
    return { ...values, [name]: list.map((current, at) => (at === position ? next : current)) };
}

// The patches under the item at `path`, as `speakers.1` or `sections.2.data`, or under a related record, as `customer`,
// by the fields' names within it.
export function itemPatches(patches: Record<string, FieldPatch>, path: string): Record<string, FieldPatch> {
    const prefix = `${path}.`;
    return Object.fromEntries(
        Object.entries(patches).flatMap(([key, patch]) =>
            key.startsWith(prefix) ? [[key.slice(prefix.length), patch]] : [],
        ),
    );
}

function withoutPatchedItemFields(
    fields: FormField[],
    values: FormValues,
    operation: Operation,
    patches: Record<string, FieldPatch>,
): FormValues {
    if (!Object.keys(patches).some((path) => path.includes('.'))) return values;
    const shown = { ...values };
    for (const field of fields) {
        const list = values[field.name];
        const without = (children: Component[], item: FormValues, path: string) => {
            const own = itemPatches(patches, path);
            const kept = withoutPatchedItemFields(shownFields(children, operation), item, operation, own);
            return Object.fromEntries(
                Object.entries(kept).filter(([name]) => !own[name]?.hidden && !own[name]?.disabled),
            ) as FormValues;
        };
        if (isRelatedRecord(field)) {
            if (isObject(list)) shown[field.name] = without(field.children, list, field.name);
            continue;
        }
        if (!isBuiltin(field) || !Array.isArray(list)) continue;
        if (field.component === 'Repeater') {
            shown[field.name] = list.map((item, index) =>
                isObject(item) ? without(field.children, item, `${field.name}.${index}`) : item,
            );
        } else if (field.component === 'Builder') {
            shown[field.name] = list.map((item, index) => {
                if (!isObject(item) || !isObject(item.data)) return item;
                const block = field.blocks.find(({ name }) => name === item.type);
                return block
                    ? { ...item, data: without(block.children, item.data, `${field.name}.${index}.data`) }
                    : item;
            });
        }
    }
    return shown;
}

// The item at each index `i` of the list at `list`, as `speakers` or `sections.2.data.speakers`, is the one that was
// at `from[i]`, or a new one at `-1`. The entries under an item follow it, and those of an item that is gone go.
export function movedPaths<T>(entries: Record<string, T>, list: string, from: number[]): Record<string, T> {
    const prefix = `${list}.`;
    const to = new Map(from.flatMap((old, index) => (old < 0 ? [] : [[old, index] as const])));
    return Object.fromEntries(
        Object.entries(entries).flatMap(([path, entry]): [string, T][] => {
            if (!path.startsWith(prefix)) return [[path, entry]];
            const [index, ...rest] = path.slice(prefix.length).split('.');
            const moved = to.get(Number(index));
            return moved === undefined ? [] : [[[`${list}.${moved}`, ...rest].join('.'), entry]];
        }),
    );
}

// A Precognition `204` has no body, so what a wizard step's validation hook changed comes percent-encoded in
// `Halogen-Form-State`.
export function stepPatch(headers: Record<string, string>): FormStatePatch | undefined {
    const header = headers['halogen-form-state'];
    if (!header) return undefined;
    const patch = JSON.parse(decodeURIComponent(header)) as FormStatePatch;
    keepIconNodes(patch);
    return patch;
}

// Each field's keys that a later answer sets replace its earlier ones.
export function mergePatches(
    current: Record<string, FieldPatch>,
    next: Record<string, FieldPatch>,
): Record<string, FieldPatch> {
    const merged = { ...current };
    for (const [name, patch] of Object.entries(next)) merged[name] = { ...merged[name], ...patch };
    return merged;
}
