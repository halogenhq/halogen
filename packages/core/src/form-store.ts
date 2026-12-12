import type { FormDataConvertible, UseFormSubmitOptions } from '@inertiajs/core';
import {
    isBuiltin,
    isContent,
    isCustomField,
    isCustomLayout,
    isEntry,
    isLayout,
    type AnyComponent,
    type FormField,
} from './components';
import { derive, derivedFrom } from './derive';
import { resolveFields, type FieldState } from './expr';
import type {
    ColorPicker,
    FieldBase,
    FieldFocus,
    FieldPatch,
    FormAction,
    FormStatePatch,
    FormTransform,
    OneTimeCodeInput,
    Operation,
    OptionLabel,
    RecordActionState,
    TextInput,
    Textarea,
} from './contract.gen';

/** The form's values by field name, as the JSON the server receives. */
export type FormStoreValues = Record<string, FormDataConvertible>;

/**
 * A form's state, which the renderer keeps over Inertia's form helper: its fields' values, and what their conditions
 * make of them. Fields write their values through `setValue`, and the form submits them through `submit`.
 */
export type FormStore = {
    components: AnyComponent[];
    operation: Operation;
    /** The values that the form's entries show: the record's, or a repeater item's or a modal's fill. */
    record?: Record<string, unknown>;
    /** The fields the page shows, inside layouts or not: built-ins and the host's. */
    fields: FormField[];
    values: FormStoreValues;
    /**
     * What each field's conditions, and the `patches` of the live fields' `after_state_updated`, make of it. A disabled
     * or read-only field submits nothing either (see `isLocked`).
     */
    states: Map<string, FieldState>;
    /**
     * What the live fields' `after_state_updated` changed in how the page shows each field, by field, or by an item's
     * field's path, as `sections.2.data.title`.
     */
    patches: Record<string, FieldPatch>;
    /**
     * Sends the form's state to the server as the live field `name` changed, at once, or once its value has stopped
     * changing for `wait` milliseconds, or with `Infinity`, once `flushState` sends it. Its `after_state_updated`
     * answers with what it changed: the store merges its `patches`, and the values it set into the fields that the user
     * hasn't edited since, unless a later change or a save overtook it. One change waits at a time, and another field's
     * change sends the waiting one first. A save sends a waiting change and waits for the answers, and a change waits
     * for the save, as the two requests would race for the session. A store without a `live` endpoint has none.
     */
    updateState?: (name: string, wait?: number) => void;
    /** Sends the change of the live field `name` that waits, if one does. */
    flushState?: (name: string) => void;
    /**
     * Tells the store that the items of the list field `list` moved, as a reorder, an insert, a clone or a delete
     * does: the item at each index `i` is the one that was at `from[i]`, or a new one at `-1`. The `patches` under the
     * list's items follow them (see `movedPaths`), and so does what an answer to a request sent before says of them.
     */
    moveItems: (list: string, from: number[]) => void;
    /** The values the form would submit now, which the conditions of a layout or a callout read. */
    submitted: FormStoreValues;
    /** The server's errors, and the error of each field whose conditions never settle. */
    errors: Record<string, string>;
    /**
     * Shows `errors`, by field, in place of the server's, as a save's would show, such as those that the server found
     * in the input that a footer action's modal reads.
     */
    setErrors: (errors: Record<string, string>) => void;
    /** Whether a value differs from the one it started with, or was last saved with. */
    isDirty: boolean;
    processing: boolean;
    /** Whether a file field still uploads a file, which the save waits for: until then, its token isn't in the form. */
    uploading: boolean;
    /**
     * Counts a file upload as pending, until the returned function ends it. The upload itself is a multipart request of
     * its own, and the save stays JSON, as each file reaches it as its upload's token.
     */
    trackUpload: () => () => void;
    /**
     * Writes the value that the user gave a field. The fields that derive their value from it follow, as long as the
     * user hasn't edited them.
     */
    setValue: (name: string, value: FormDataConvertible) => void;
    /** Submits the values, which `wrap` may place in a larger body, such as a bulk action's beside its selection. */
    submit: (
        method: 'post' | 'patch',
        url: string,
        options?: UseFormSubmitOptions,
        wrap?: (values: FormStoreValues) => object,
    ) => void;
    /**
     * Saves the fields named `only` alone, through the store's `endpoint`, as a section's `saveSection` footer action
     * does: the server validates and writes them, under the save's policy and version check, and the edit page stays.
     * The form then starts from the record as saved, and keeps the user's changes to the other fields, unsaved. A
     * store without an `endpoint`, or of a create page, has none.
     */
    saveAlone?: (only: string[]) => void;
    /**
     * Saves the form as its edit page does on its own when its resource autosaves: through the store's `endpoint`, under
     * the save's policy and version check, without a toast, on the edit page and where the page was scrolled. The values
     * that the user changes while it runs stay, unsaved, and `onFinish` learns whether it saved. A store without an
     * `endpoint`, or of a create page, has none.
     */
    autosave?: (onFinish: (saved: boolean) => void) => void;
    /** The fields that both this form and a save that overtook it changed, which wait for the user's choice. */
    conflicts: FieldConflict[];
    /** Takes their values of the conflicting fields that `theirs` names, keeps this form's of the others, and saves. */
    resolveConflicts: (theirs: string[]) => void;
    /** Keeps this form's values of the conflicting fields, without saving. */
    dismissConflicts: () => void;
    /**
     * Merges `record`, the record as a save that another user made while the form was open left it, which the edit page
     * reloaded alone (D55), as `mergeSaved` does from `snapshot`, the values when the reload began: an untouched field
     * takes the saved value, and a field that the user changed keeps their value, as one of `recordConflicts` when
     * the save changed it too. The form takes the record's version once none conflicts, so that a save before the user
     * chooses still meets the version check. A store without an `endpoint`, or of a create page, has none.
     */
    mergeRecord?: (record: Record<string, unknown>, snapshot: FormStoreValues) => void;
    /** The fields that both this form and a save another user made while it was open changed, apart from a save's. */
    recordConflicts: FieldConflict[];
    /**
     * Takes their values of the fields among `recordConflicts` that `theirs` names, keeps this form's of the others, and
     * takes the record's version, without saving: the next save writes the form's values over theirs.
     */
    resolveRecordConflicts: (theirs: string[]) => void;
    /**
     * Validates the fields named `only` on the server, against the rules of the save to the store's `endpoint`, which
     * it authorizes as the save but doesn't make (Precognition, D29). Their errors show as a save's, and `onValid` runs
     * once none of them has one, after the store takes what a wizard step's `after_validation` changed (see
     * `stepPatch`). A store without an `endpoint` has none.
     */
    validate?: (only: string[], onValid: () => void) => void;
    /**
     * Validates the field `name` on the server as the user leaves it, when its value changed since the last time the
     * server saw it, as a field with `liveValidation` does (see `validatesOnBlur`): through a Precognition request that
     * names the fields the user has left so far, and that the store holds back while the user moves from field to field.
     * Their errors show as a save's, and nothing is written. A store without an `endpoint` has none.
     */
    validateField?: (name: string) => void;
    /** Whether `validate` or `validateField` waits for the server. */
    validating: boolean;
    /**
     * What the form's `action` is for the user on the page, or `undefined` when the page doesn't show it. An action
     * that runs on the server shows as the store's `actions` endpoint says, which has the policy's word on it, and one
     * that the browser runs alone always does, but one that sets a field the page leaves read-only.
     */
    actionState: (action: FormAction) => RecordActionState | undefined;
    /**
     * Runs the form's `action`. The browser runs a `transform` alone: it sets a field as if the user typed its value,
     * or copies one to the clipboard. Any other action posts the form's state to the store's `actions` endpoint, and
     * the form shows what it answers as a live field's answer: the values that it set in the fields that the user
     * hasn't edited since, and what it changed of how the page shows the fields. Its toast shows, and its redirect
     * leaves the page.
     */
    runAction: (action: FormAction) => void;
    /** The name of the action that runs on the server, whose trigger spins, and which keeps the others from running. */
    runningAction: string | null;
};

/**
 * The route that a form store's save goes to, which `validate` asks too, with the values in the body that `wrap` places
 * them in, such as a bulk action's beside its selection, and the options of the visit that `saveAlone` makes.
 */
export type FormEndpoint = {
    method: 'post' | 'patch';
    url: string;
    options?: UseFormSubmitOptions;
    wrap?: (values: FormStoreValues) => object;
};

/**
 * The route that a form's live fields send its state to, with the save that it is authorized as, where the route serves
 * more than one: the create, or the update of the record whose route key is `key`. A schema page's and an action's
 * modal's are authorized as their one submit.
 */
export type LiveEndpoint = { url: string; action?: 'create' | 'update'; key?: string };

/**
 * The route under which a form's actions run, `{form}/form-actions`, with the save that a run is authorized as, as a
 * live field's, and what each action that runs on the server is for the user on the page, by name.
 */
export type ActionsEndpoint = LiveEndpoint & { states: Record<string, RecordActionState> };

/** A field that both this form and a save that overtook it changed: its value here, and theirs. */
export type FieldConflict = {
    field: FormField;
    mine: FormDataConvertible;
    theirs: FormDataConvertible;
};

/**
 * The three-way merge of a form whose save another save overtook: `base` holds the values the form started from,
 * `mine` the form's values, and `theirs` the record as the other save left it. A field that only they changed takes
 * their value, and one that only this form changed keeps its own. A field that both changed to different values is a
 * conflict, which keeps this form's value until the user chooses. Their values become the form's new `base`. A field
 * that their record doesn't carry, such as a password, keeps this form's value.
 */
export function mergeConflict(
    fields: FormField[],
    base: FormStoreValues,
    mine: FormStoreValues,
    theirs: Record<string, unknown>,
): { base: FormStoreValues; values: FormStoreValues; conflicts: FieldConflict[] } {
    const merged = { base: { ...base }, values: { ...mine }, conflicts: [] as FieldConflict[] };
    for (const field of fields) {
        if (!(field.name in theirs)) continue;
        const their = initialValue(field, theirs[field.name]);
        if (their === undefined) continue;
        merged.base[field.name] = their;
        const [was, own] = [base[field.name], mine[field.name]];
        if (same(their, was) || same(their, own)) continue;
        if (same(own, was)) {
            merged.values[field.name] = their;
        } else {
            merged.conflicts.push({ field, mine: own, theirs: their });
        }
    }
    return merged;
}

/**
 * The merge of a form whose record another user saved while it was open (D55): `base` holds the values the form
 * started from, `snapshot` the form's values when the page began to reload the record, `latest` its values now, and
 * `theirs` the record as the other save left it. A field that the save left as it was stays as it is. One that the
 * user hadn't changed, neither before the reload nor while it ran, takes the saved value, which becomes its `base`. One
 * that the user changed keeps their value, and is a conflict unless it is the saved value, which keeps the field's old
 * `base` so that the user's change still shows, and so that a save over the old version still conflicts. A field that
 * their record doesn't carry, such as a password, keeps this form's value.
 */
export function mergeSaved(
    fields: FormField[],
    base: FormStoreValues,
    snapshot: FormStoreValues,
    latest: FormStoreValues,
    theirs: Record<string, unknown>,
): { base: FormStoreValues; values: FormStoreValues; conflicts: FieldConflict[] } {
    const merged = { base: { ...base }, values: { ...latest }, conflicts: [] as FieldConflict[] };
    for (const field of fields) {
        if (!(field.name in theirs)) continue;
        const their = initialValue(field, theirs[field.name]);
        if (their === undefined) continue;
        const [was, then, now] = [base[field.name], snapshot[field.name], latest[field.name]];
        if (same(their, was)) continue;
        if (same(then, was) && same(now, then)) {
            merged.base[field.name] = their;
            merged.values[field.name] = their;
        } else if (same(now, their)) {
            merged.base[field.name] = their;
        } else {
            merged.conflicts.push({ field, mine: now, theirs: their });
        }
    }
    return merged;
}

/**
 * What a form tells the others on its record's presence channel as its user enters the field `name` among `fields`,
 * or leaves the field they were in (`null`): the field's path, never its value. A field that a policy shows to some
 * users alone (`visibleTo`), or that a condition shows or hides (`visibleWhen`, `hiddenWhen`), tells nothing, since
 * the others may not see it, and neither does a name that isn't one of the form's fields.
 */
export function fieldFocus(fields: FormField[], name: string | null): FieldFocus | undefined {
    if (name === null) return { path: null };
    const field = fields.find((candidate) => candidate.name === name);
    if (!field || field.visibleTo || field.visibleWhen || field.hiddenWhen) return undefined;
    return { path: field.name };
}

/**
 * The values that a form starts from once its save of the fields `only` alone, sent as `mine`, lands as `saved`: theirs
 * as `saved` holds them, a password's blank again, and the other fields merged as a save that overtook the form would
 * be, so that the user's changes to them stay. A change the user made to any field while the save ran, the `latest`
 * values, stays too, unsaved.
 */
export function keepEdits(
    fields: FormField[],
    base: FormStoreValues,
    mine: FormStoreValues,
    latest: FormStoreValues,
    saved: Record<string, unknown>,
    values: FormStoreValues,
    only: string[],
): FormStoreValues {
    const merged = mergeConflict(fields, base, latest, saved).values;
    for (const name of only) {
        if (name in values && same(latest[name], mine[name])) merged[name] = values[name];
    }
    return merged;
}

/**
 * The values that a form shows once its save of `mine` lands as `saved`: the record as saved, but for the fields whose
 * value the user changed from `mine` while the save ran, which keep their `latest` values, unsaved.
 */
export function keepLater(
    fields: FormField[],
    mine: FormStoreValues,
    latest: FormStoreValues,
    saved: FormStoreValues,
): FormStoreValues {
    const kept = { ...saved };
    for (const { name } of fields) {
        if (name in latest && !same(latest[name], mine[name])) kept[name] = latest[name];
    }
    return kept;
}

/** Whether two values are the same JSON. */
function same(a: unknown, b: unknown) {
    return JSON.stringify(a) === JSON.stringify(b);
}

/**
 * The fields' states over `values` on `operation`'s page, and the values the form submits with them: a field that is
 * locked there, or that conditions or the live fields' `patches` hide or disable, submits nothing, as the server
 * ignores it, and neither does a field of a list's item that a patch hides or disables by its path, as
 * `speakers.1.role`. A patch adds to what the conditions make of a field: it hides, requires or disables it on top of
 * them.
 */
export function resolveForm(
    fields: FormField[],
    values: FormStoreValues,
    operation: Operation,
    patches: Record<string, FieldPatch> = {},
) {
    const locked = fields
        .filter((field) => isLocked(field, operation) || patches[field.name]?.hidden || patches[field.name]?.disabled)
        .map(({ name }) => name);
    const shown = withoutPatchedItemFields(fields, values, operation, patches);
    const resolved = resolveFields(fields, (excluded) => {
        const submitted = { ...shown };
        for (const name of [...locked, ...excluded]) delete submitted[name];
        return submitted;
    });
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

/**
 * `values` with `value`, which a live field's `after_state_updated` set, at `path`: a field's name, or the path of a
 * field of an item of one of the lists among `fields`, as `speakers.1.role` or a block's `sections.2.data.title`, deeper
 * for a list in the items. The field takes the value as it would start with it. `undefined` when `path` names no field.
 */
export function withStateValue(
    fields: FormField[],
    values: FormStoreValues,
    path: string,
    value: unknown,
): FormStoreValues | undefined {
    const [name, ...rest] = path.split('.');
    const field = fields.find((candidate) => candidate.name === name);
    if (!field) return undefined;
    if (rest.length === 0) {
        const shown = initialValue(field, value);
        return shown === undefined ? undefined : { ...values, [name]: shown };
    }
    const [index, ...within] = rest;
    const list = values[name];
    const position = Number(index);
    const item = Array.isArray(list) && Number.isInteger(position) ? list[position] : undefined;
    if (!isBuiltin(field) || !isObject(item)) return undefined;
    let next: FormDataConvertible | undefined;
    if (field.component === 'Repeater') {
        next = withStateValue(shownFields(field.children), item, within.join('.'), value);
    } else if (field.component === 'Builder' && within[0] === 'data') {
        const block = field.blocks.find(({ name }) => name === item.type);
        const data = isObject(item.data) ? item.data : {};
        const set = block && withStateValue(shownFields(block.children), data, within.slice(1).join('.'), value);
        next = set && { ...item, data: set };
    }
    if (next === undefined || !Array.isArray(list)) return undefined;
    return { ...values, [name]: list.map((current, at) => (at === position ? next : current)) };
}

/**
 * The patches among `patches`, keyed by their paths in the form, of the fields of the item whose values are at `path`,
 * as `speakers.1` or `sections.2.data`, keyed by the fields' names within the item.
 */
export function itemPatches(patches: Record<string, FieldPatch>, path: string): Record<string, FieldPatch> {
    const prefix = `${path}.`;
    return Object.fromEntries(
        Object.entries(patches).flatMap(([key, patch]) =>
            key.startsWith(prefix) ? [[key.slice(prefix.length), patch]] : [],
        ),
    );
}

/**
 * `values` without the fields of its lists' items that `patches` hide or disable by their paths, as `speakers.1.role`
 * or a block's `sections.2.data.title`, deeper for a list in the items.
 */
function withoutPatchedItemFields(
    fields: FormField[],
    values: FormStoreValues,
    operation: Operation,
    patches: Record<string, FieldPatch>,
): FormStoreValues {
    if (!Object.keys(patches).some((path) => path.includes('.'))) return values;
    const shown = { ...values };
    for (const field of fields) {
        const list = values[field.name];
        if (!isBuiltin(field) || !Array.isArray(list)) continue;
        const without = (children: AnyComponent[], item: FormStoreValues, path: string) => {
            const own = itemPatches(patches, path);
            const kept = withoutPatchedItemFields(shownFields(children, operation), item, operation, own);
            return Object.fromEntries(
                Object.entries(kept).filter(([name]) => !own[name]?.hidden && !own[name]?.disabled),
            ) as FormStoreValues;
        };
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

/**
 * `entries`, keyed by paths in the form, after the items of the list at `list`, as `speakers` or
 * `sections.2.data.speakers`, moved: the item at each index `i` is the one that was at `from[i]`, or a new one at `-1`.
 * The entries under an item follow it to its new index, and those of an item that the list no longer holds go.
 */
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

/**
 * What a wizard step's `after_validation` changed of the form's state, from the headers of the Precognition `204` that
 * found the step's fields valid, by their lowercase names. A `204` has no body, so the patch comes percent-encoded in
 * `Halogen-Form-State`; `undefined` when the step has no `after_validation`.
 */
export function stepPatch(headers: Record<string, string>): FormStatePatch | undefined {
    const header = headers['halogen-form-state'];
    return header ? (JSON.parse(decodeURIComponent(header)) as FormStatePatch) : undefined;
}

/** The fields' patches after `next`, the patches of a later answer: each field's keys that it sets replace them. */
export function mergePatches(
    current: Record<string, FieldPatch>,
    next: Record<string, FieldPatch>,
): Record<string, FieldPatch> {
    const merged = { ...current };
    for (const [name, patch] of Object.entries(next)) merged[name] = { ...merged[name], ...patch };
    return merged;
}

/** Whether `operation`'s page shows the field disabled, through `disabled` or `disabledOn`. */
export function isDisabled(field: FieldBase, operation: Operation) {
    return field.disabled === true || (field.disabledOn ?? []).includes(operation);
}

/**
 * Whether the user can't change the field on `operation`'s page: it is disabled there, or read-only, which a policy
 * method also makes it for some users. It submits nothing.
 */
export function isLocked(field: FieldBase, operation: Operation) {
    return isDisabled(field, operation) || field.readOnly === true;
}

/**
 * The fields that follow the field they derive their value from over `values`: those whose value is the one they
 * would derive, as a blank create form's are. Any other, such as a slug edited before, starts edited.
 */
export function followers(fields: FormField[], values: FormStoreValues): Set<string> {
    return new Set(
        fields
            .filter(
                (field) =>
                    field.deriveFrom &&
                    same(
                        initialValue(field, derive(field.deriveFrom.using, values[field.deriveFrom.field], values)),
                        values[field.name],
                    ),
            )
            .map(({ name }) => name),
    );
}

/**
 * The values that the fields among `following` derive from the field `name`, once the form's values are `values`,
 * which hold its changed value.
 */
export function derivedValues(
    fields: FormField[],
    following: Set<string>,
    name: string,
    values: FormStoreValues,
): FormStoreValues {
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

/**
 * The values the fields start with: the record's, a repeater item's or a block's, or on the create page, the fields'
 * defaults. Without a record, a repeater starts with its `defaultItems`, or its `minItems` when that is more, each of
 * its fields' defaults.
 */
export function initialValues(fields: FormField[], record?: Record<string, unknown>): FormStoreValues {
    return Object.fromEntries(
        fields.flatMap((component) => {
            const value = record ? initialValue(component, record[component.name]) : startValue(component);
            return value === undefined ? [] : [[component.name, value]];
        }),
    );
}

/** The value a field starts with in a form without a record. */
function startValue(component: FormField): FormDataConvertible | undefined {
    if (isBuiltin(component) && component.component === 'Repeater') {
        const count = Math.max(component.defaultItems ?? 0, component.minItems ?? 0);
        if (count > 0) return Array.from({ length: count }, () => initialValues(shownFields(component.children)));
    }
    // A password never starts from a record's value, but it does from a default that the form's code gives it.
    if (isBuiltin(component) && component.component === 'TextInput' && component.type === 'password') {
        return textValue(component, typeof component.default === 'string' ? component.default : '');
    }
    return initialValue(component, component.default);
}

/**
 * Runs a form action's `transform` over a form's `values` and `fields`, as the browser does alone: `set` writes the
 * value that the field derives from another through `setValue`, unless `isLocked` says the user can't change the
 * field, and `copy` puts a field's value on the clipboard and tells `copied` whether it did.
 */
export function runTransform(
    transform: FormTransform,
    form: {
        fields: FormField[];
        values: Record<string, FormDataConvertible>;
        isLocked: (name: string) => boolean;
        setValue: (name: string, value: FormDataConvertible) => void;
        copied: (done: boolean) => void;
    },
): void {
    switch (transform.type) {
        case 'set': {
            const field = form.fields.find((candidate) => candidate.name === transform.field);
            const value =
                field && initialValue(field, derive(transform.using, form.values[transform.from], form.values));
            if (value !== undefined && !form.isLocked(transform.field)) form.setValue(transform.field, value);
            return;
        }
        case 'copy': {
            const value = form.values[transform.field];
            void navigator.clipboard.writeText(value == null ? '' : String(value)).then(
                () => form.copied(true),
                () => form.copied(false),
            );
            return;
        }
        default:
            throw new Error(`Unknown transform ${JSON.stringify(transform satisfies never)}`);
    }
}

/**
 * The value a field starts with, as it submits it: a switch is a boolean, a number input a number, a multiple select
 * a list, and no value `null`. A password starts empty, whatever the record holds, and a `Hidden` field without a value submits nothing. A host's
 * field starts from its JSON as it is, which its component reads.
 */
export function initialValue(component: FormField, value: unknown): FormDataConvertible | undefined {
    const json = value as FormDataConvertible | undefined;
    if (isCustomField(component)) return json ?? null;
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
            return typeof value === 'string' && value !== '' ? value : null;
        case 'ColorPicker':
        case 'OneTimeCodeInput':
            return textValue(component, value == null ? '' : String(value));
        case 'TagsInput':
        case 'CheckboxList':
            return Array.isArray(json) ? json : [];
        case 'FileUpload':
            if (component.multiple) return Array.isArray(json) ? json : [];
            return typeof json === 'string' && json !== '' ? json : null;
        case 'KeyValue':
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
        case 'Hidden':
            return json;
        default:
            throw new Error(`Unhandled field ${JSON.stringify(component satisfies never)}`);
    }
}

function isObject(value: unknown): value is Record<string, FormDataConvertible> {
    return typeof value === 'object' && value !== null && !Array.isArray(value);
}

/** The value of a text: `null` for an empty text of a nullable column, so that clearing it stores no value. */
export function textValue(component: TextInput | Textarea | ColorPicker | OneTimeCodeInput, text: string) {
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

/**
 * What a relationship field shows as its choice before any search, from `label`, the page's option label of its path:
 * the label itself, or in a list's items (`inItems`), where a select's label lists the options that every item chose,
 * the label of the option that `value`, the item's own choice, names.
 */
export function chosenOptionLabel(
    label: OptionLabel | undefined,
    value: unknown,
    inItems: boolean,
): OptionLabel | undefined {
    if (!inItems || !Array.isArray(label) || Array.isArray(value)) return label;
    const key = optionKey(value);
    return label.find((option) => option.value === key)?.label;
}

/**
 * The options that the other items of a list chose in a field, from `values`, each item's value of it, which may be a
 * list: every one that isn't blank, but those of `own`, the item's own value.
 */
export function siblingChoices(values: unknown[], own: unknown): string[] {
    const keys = (value: unknown) =>
        (Array.isArray(value) ? value : [value]).map(optionKey).filter((key) => key !== '');
    const mine = new Set(keys(own));
    return [...new Set(values.flatMap(keys))].filter((key) => !mine.has(key));
}

/** An option's value as the browser keys it: text, a number or a boolean as text, and anything else as blank. */
function optionKey(value: unknown): string {
    return typeof value === 'string' || typeof value === 'number' || typeof value === 'boolean' ? String(value) : '';
}

/** Whether the field `name` has an error, or one of its items does, as a repeater's `name.0.title`. */
export function hasError(errors: Record<string, string>, name: string) {
    return !!errors[name] || Object.keys(errors).some((key) => key.startsWith(`${name}.`));
}

/** The id of the helper text of the field whose control is `id`. */
export function descriptionId(id: string) {
    return `${id}-description`;
}

/** The id of the hint of the field whose control is `id`. */
export function hintId(id: string) {
    return `${id}-hint`;
}

/** The id of the error of the field whose control is `id`. */
export function errorId(id: string) {
    return `${id}-error`;
}

/** The components that `operation`'s page shows, or without one, every page. */
export function shownComponents(components: AnyComponent[], operation?: Operation) {
    return components.filter(
        (component) =>
            !(
                operation &&
                'hiddenOn' in component &&
                Array.isArray(component.hiddenOn) &&
                component.hiddenOn.includes(operation)
            ),
    );
}

/**
 * The fields that `operation`'s page, or without one, every page, shows, inside layouts or not: built-ins and the
 * host's. Entries write nothing, so they aren't. A repeater's item fields are its own, not the form's.
 */
export function shownFields(components: AnyComponent[], operation?: Operation): FormField[] {
    return shownComponents(components, operation).flatMap((component) => {
        if (isCustomField(component)) return [component];
        if (isCustomLayout(component)) return shownFields(component.children, operation);
        if (!isBuiltin(component) || isEntry(component) || isContent(component)) return [];
        return isLayout(component) ? shownFields(component.children, operation) : [component];
    });
}
