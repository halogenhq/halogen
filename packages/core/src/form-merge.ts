import type { FormDataConvertible } from '@inertiajs/core';
import { isRelatedRecord, type FormField } from './components';
import { initialValue, isAnotherRecord, type FormValues } from './form-values';
import { isObject, sameJson } from './json';
import { withSavedItems, type ItemMove } from './saved-items';

// A field that both this form and a save that overtook it changed: its value here, and theirs.
export type FieldConflict = {
    field: FormField;
    mine: FormDataConvertible;
    theirs: FormDataConvertible;
};

// The three-way merge of a form whose save another save overtook: `base` holds the values the form started from,
// `mine` the form's values, and `theirs` the record as the other save left it. A field that both changed to different
// values is a conflict, which keeps this form's value until the user chooses. Their values become the new `base`. A
// field that their record doesn't carry, such as a password, keeps this form's value. A related record's layout takes
// theirs once the record relates another, since what the user entered was the last one's.
export function mergeConflict({
    fields,
    base,
    mine,
    theirs,
}: {
    fields: FormField[];
    base: FormValues;
    mine: FormValues;
    theirs: Record<string, unknown>;
}): { base: FormValues; values: FormValues; conflicts: FieldConflict[] } {
    const merged = { base: { ...base }, values: { ...mine }, conflicts: [] as FieldConflict[] };
    for (const field of fields) {
        if (!(field.name in theirs)) continue;
        const their = initialValue(field, theirs[field.name]);
        if (their === undefined) continue;
        merged.base[field.name] = their;
        const [was, own] = [base[field.name], mine[field.name]];
        if (sameJson(their, was) || sameJson(their, own)) continue;
        if (sameJson(own, was) || relatesAnother(field, was, their)) {
            merged.values[field.name] = their;
        } else {
            merged.conflicts.push({ field, mine: own, theirs: their });
        }
    }
    return merged;
}

// The merge of a form whose record another user saved while it was open (D55): `snapshot` holds the form's values when
// the page began to reload the record and `latest` its values now. A field that the user changed, before the reload or
// while it ran, keeps their value and is a conflict unless it is the saved value. A conflict keeps the field's old
// `base`, so that the user's change still shows and a save over the old version still conflicts.
export function mergeSaved({
    fields,
    base,
    snapshot,
    latest,
    theirs,
}: {
    fields: FormField[];
    base: FormValues;
    snapshot: FormValues;
    latest: FormValues;
    theirs: Record<string, unknown>;
}): { base: FormValues; values: FormValues; conflicts: FieldConflict[] } {
    const merged = { base: { ...base }, values: { ...latest }, conflicts: [] as FieldConflict[] };
    for (const field of fields) {
        if (!(field.name in theirs)) continue;
        const their = initialValue(field, theirs[field.name]);
        if (their === undefined) continue;
        const [was, then, now] = [base[field.name], snapshot[field.name], latest[field.name]];
        if (sameJson(their, was)) continue;
        if ((sameJson(then, was) && sameJson(now, then)) || relatesAnother(field, was, their)) {
            merged.base[field.name] = their;
            merged.values[field.name] = their;
        } else if (sameJson(now, their)) {
            merged.base[field.name] = their;
        } else {
            merged.conflicts.push({ field, mine: now, theirs: their });
        }
    }
    return merged;
}

function relatesAnother(field: FormField, was: unknown, their: unknown): boolean {
    return isRelatedRecord(field) && isAnotherRecord(field, was, their);
}

// The values a form starts from once its save of the fields `only` alone, sent as `mine`, lands as `saved`, whose
// values are `values`: the saved fields as saved, a password's blank again, and the others merged as a save that
// overtook the form would be, so that the user's changes to them stay, as does what they typed (`latest`) while the
// save ran, with the saved keys and files of its items (`moves`).
export function keepEdits({
    fields,
    base,
    mine,
    latest,
    saved,
    values,
    only,
    moves,
}: {
    fields: FormField[];
    base: FormValues;
    mine: FormValues;
    latest: FormValues;
    saved: Record<string, unknown>;
    values: FormValues;
    only: string[];
    moves: ItemMove[];
}): FormValues {
    const merged = mergeConflict({ fields, base, mine: latest, theirs: saved }).values;
    const changed = [];
    for (const name of only) {
        if (!(name in values)) continue;
        if (sameJson(latest[name], mine[name])) {
            merged[name] = values[name];
        } else {
            merged[name] = latest[name];
            changed.push(name);
        }
    }
    return withSavedItems({ fields, names: changed, sent: mine, saved: values, kept: merged, moves });
}

// The record as saved, but for the fields whose value the user changed from `mine` while the save ran, which keep
// their `latest` values, unsaved, with the saved keys and files of their items (`moves`).
export function keepLater({
    fields,
    mine,
    latest,
    saved,
    moves,
}: {
    fields: FormField[];
    mine: FormValues;
    latest: FormValues;
    saved: FormValues;
    moves: ItemMove[];
}): FormValues {
    const kept = { ...saved };
    const changed = fields
        .map(({ name }) => name)
        .filter((name) => name in latest && !sameJson(latest[name], mine[name]));
    for (const name of changed) kept[name] = latest[name];
    return withSavedItems({ fields, names: changed, sent: mine, saved, kept, moves });
}

// The value at `path` in `values`: a field's, or an item's field's under its list and index, as `chapters.2.title`.
export function valueAt(values: FormValues, path: string): unknown {
    return path
        .split('.')
        .reduce<unknown>(
            (at, step) => (Array.isArray(at) ? at[Number(step)] : isObject(at) ? at[step] : undefined),
            values,
        );
}

// The suggestions that Accept all writes, by path: those of the fields that the user left as they were when each came
// (`over`). A field that the user edited since keeps the edit, as a save that overtook the form keeps it.
export function takenSuggestions({ over, latest }: { over: Record<string, unknown>; latest: FormValues }): string[] {
    return Object.keys(over).filter((path) => sameJson(valueAt(latest, path), over[path]));
}
