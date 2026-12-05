import { HttpResponseError, type FormDataConvertible, type UseFormSubmitOptions } from '@inertiajs/core';
import { http, router, useForm } from '@inertiajs/react';
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { derive } from '@/lib/derive';
import { resolveFields, type FieldState } from '@/lib/expr';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';
import { failed, useIsWriting } from '@/lib/writes';
import {
    isBuiltin,
    isContent,
    isCustomField,
    isEntry,
    isLayout,
    type AnyComponent,
    type ColorPicker,
    type Conflict,
    type FieldBase,
    type FieldPatch,
    type FormAction,
    type FormActionResult,
    type FormField,
    type FormStatePatch,
    type FormTransform,
    type Operation,
    type RecordActionState,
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
    /** The fields the page shows, inside layouts or not: built-ins and the host's. */
    fields: FormField[];
    values: FormStoreValues;
    /**
     * What each field's conditions, and the `patches` of the live fields' `after_state_updated`, make of it. A disabled
     * or read-only field submits nothing either (see `isLocked`).
     */
    states: Map<string, FieldState>;
    /** What the live fields' `after_state_updated` changed in how the page shows each field, by field. */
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
    /** The values the form would submit now, which the conditions of a layout or a callout read. */
    submitted: FormStoreValues;
    /** The server's errors, and the error of each field whose conditions never settle. */
    errors: Record<string, string>;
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
     * Validates the fields named `only` on the server, against the rules of the save to the store's `endpoint`, which
     * it authorizes as the save but doesn't make (Precognition, D29). Their errors show as a save's, and `onValid` runs
     * once none of them has one. A store without an `endpoint` has none.
     */
    validate?: (only: string[], onValid: () => void) => void;
    /** Whether `validate` waits for the server. */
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
 * The route that a form's live fields send its state to, with the save that it is authorized as: the create, or the
 * update of the record whose route key is `key`.
 */
export type LiveEndpoint = { url: string; action: 'create' | 'update'; key?: string };

/**
 * The route under which a form's actions run, `{form}/form-actions`, with the save that a run is authorized as, as a
 * live field's, and what each action that runs on the server is for the user on the page, by name.
 */
export type ActionsEndpoint = LiveEndpoint & { states: Record<string, RecordActionState> };

/** A field that both this form and a save that overtook it changed: its value here, and theirs. */
export type FieldConflict = { field: FormField; mine: FormDataConvertible; theirs: FormDataConvertible };

type Submission = {
    method: 'post' | 'patch';
    url: string;
    options?: UseFormSubmitOptions;
    wrap?: (values: FormStoreValues) => object;
    /** The fields that the save sends alone, if it doesn't send them all. */
    only?: string[];
    /** Whether the values that the user changes while the save runs stay, unsaved, over the record as saved. */
    keep?: boolean;
};

/**
 * The form store of `operation`'s page over `components`, starting from `record` or the fields' defaults, whose save
 * goes to `endpoint`, whose live fields send its state to `live`, and whose actions run under `actions`. A `draft`, the
 * unsaved values that the page's history entry kept (`lib/remember`), fills the fields it holds, which then differ from
 * the record's, unsaved.
 *
 * An edit sends back the `version` of the record it started from. When another save changed the record since, the
 * server writes nothing and flashes a `conflict` with the record's current values (D24): the store merges them into
 * the form, saves again when no field conflicts, and otherwise lists the `conflicts` for the user to resolve.
 */
export function useFormStore(
    components: AnyComponent[],
    operation: Operation,
    record?: ResourceRecord,
    endpoint?: FormEndpoint,
    live?: LiveEndpoint,
    actions?: ActionsEndpoint,
    draft?: FormStoreValues,
): FormStore {
    const fields = useMemo(() => shownFields(components, operation), [components, operation]);
    const [initial] = useState(() => initialValues(fields, record));
    // Inertia's `FormDataType` recurses into each value's type, which never ends on a recursive JSON type such as
    // `FormDataConvertible`, so the form's own type stays loose and the store types its values.
    const form = useForm<Record<string, any>>(draft ? { ...initial, ...draft } : initial);
    const precognitive = endpoint && form.withPrecognition(endpoint.method, endpoint.url);
    const { data, errors, isDirty, processing, setData, transform } = form;
    const [patches, setPatches] = useState<Record<string, FieldPatch>>({});
    const {
        states,
        unsettled,
        values: submitted,
    } = useMemo(() => resolveForm(fields, data, operation, patches), [fields, data, operation, patches]);
    const t = useTranslator();
    const writing = useIsWriting();
    // The live field whose change goes to the server once the store shows the value it changed to and no save runs.
    const [changed, setChanged] = useState<{ name: string } | null>(null);
    // The live field whose change waits for the user to stop typing or to leave it.
    const waiting = useRef<{ name: string; timer?: ReturnType<typeof setTimeout> } | null>(null);
    // How many live requests wait for their answers, the latest of them, which the only answer the store takes is
    // to, and the user's edits: how many there were, and the latest of each field.
    const [asking, setAsking] = useState(0);
    const latest = useRef(0);
    const edits = useRef({ count: 0, last: new Map<string, number>() });
    // The form's defaults, which Inertia doesn't expose, and the version of the record they are the values of.
    const base = useRef<FormStoreValues>(initial);
    const version = useRef(record?.version as Conflict['version'] | undefined);
    const [conflicts, setConflicts] = useState<FieldConflict[]>([]);
    // A save that waits: for the save it merged to finish and the form to show the merged values, or for the live
    // changes before it to be answered.
    const [resubmit, setResubmit] = useState<Submission | null>(null);
    const [uploads, setUploads] = useState(0);
    const last = useRef<Submission | null>(null);
    // The values as the user last changed them, which a save that keeps them reads once it lands.
    const current = useRef(data);
    useEffect(() => {
        current.current = data;
    });
    // The fields that still follow the field they derive their value from.
    const following = useRef(followers(fields, data));
    const [runningAction, setRunningAction] = useState<string | null>(null);

    // The record's values stay the defaults under a draft, so that its changes show as unsaved before the first paint.
    useLayoutEffect(() => {
        if (draft) form.setDefaults(initial);
    }, []);

    const startFrom = (values: FormStoreValues, from: FormStoreValues) => {
        base.current = values;
        following.current = followers(fields, from);
        // An answer to a request about the values before is stale.
        latest.current++;
        form.setDefaults(values);
        form.setData(from);
    };

    /** Sends the change that waits, of the field `name` only when it is given, and says whether one did. */
    const flushState = (name?: string) => {
        const next = waiting.current;
        if (!next || (name !== undefined && next.name !== name)) return false;
        clearTimeout(next.timer);
        waiting.current = null;
        setChanged({ name: next.name });
        return true;
    };

    const updateState = (name: string, wait?: number) => {
        if (waiting.current?.name !== name) flushState();
        clearTimeout(waiting.current?.timer);
        waiting.current = null;
        if (wait === undefined) {
            setChanged({ name });
        } else {
            waiting.current = { name, timer: Number.isFinite(wait) ? setTimeout(flushState, wait) : undefined };
        }
    };

    useEffect(() => () => clearTimeout(waiting.current?.timer), []);

    useEffect(() => {
        if (!changed || !live || writing) return;
        setChanged(null);
        const request = ++latest.current;
        const sent = edits.current.count;
        setAsking((count) => count + 1);
        // Inertia's client, which sends the XSRF token and runs the app's request handlers.
        http.getClient()
            .request({
                method: 'post',
                url: live.url,
                data: { action: live.action, key: live.key, field: changed.name, state: data },
                headers: { Accept: 'application/json' },
            })
            .then((response) => {
                // An answer that a later change or a save overtook is stale.
                if (request !== latest.current) return;
                applyPatch(JSON.parse(response.data) as FormStatePatch, sent);
            })
            .catch((failure: unknown) => {
                if (request !== latest.current || !(failure instanceof HttpResponseError)) return;
                void toast({ status: 'danger', title: responseMessage(failure) ?? t('errors.error') });
            })
            .finally(() => setAsking((count) => count - 1));
        // The change, not the values it was sent with, sends the state, once no save runs.
    }, [changed, writing]);

    /**
     * Shows what the server changed in the form, answering a request sent after the user's `sent`th edit: the values
     * it set, but in the fields that the user edited since, and what it changed of how the page shows the fields.
     */
    const applyPatch = (patch: FormStatePatch, sent: number) => {
        const set = Object.entries(patch.state ?? {}).flatMap(([name, value]) => {
            // A field that the user edited after the request was sent keeps the user's value.
            if ((edits.current.last.get(name) ?? 0) > sent) return [];
            const field = fields.find((candidate) => candidate.name === name);
            const shown = field && initialValue(field, value);
            return shown === undefined ? [] : [[name, shown]];
        });
        if (set.length > 0) setData((current: FormStoreValues) => ({ ...current, ...Object.fromEntries(set) }));
        setPatches((current) => mergePatches(current, patch.fields ?? {}));
    };

    const setValue: FormStore['setValue'] = (name, value) => {
        following.current.delete(name);
        const derived = derivedValues(fields, following.current, name, value);
        const edit = ++edits.current.count;
        for (const edited of [name, ...Object.keys(derived)]) edits.current.last.set(edited, edit);
        // The callback form keeps a name such as `a.b` a key, where Inertia's `setData(name, value)` reads a path.
        setData((current: FormStoreValues) => ({ ...current, ...derived, [name]: value }));
    };

    /** Whether the user can't change the field `name` on the page, which an action can't set either. */
    const isFieldLocked = (name: string) => {
        const field = fields.find((candidate) => candidate.name === name);
        const state = states.get(name);
        return !field || isLocked(field, operation) || !!state?.hidden || !!state?.disabled;
    };

    const actionState = (action: FormAction): RecordActionState | undefined => {
        const transform = action.transform;
        if (!transform) return actions?.states[action.name];
        if (transform.type === 'copy') return {};
        return operation === 'view' ? undefined : { disabled: isFieldLocked(transform.field) };
    };

    const runTransform = (transform: FormTransform) => {
        switch (transform.type) {
            case 'set': {
                const field = fields.find((candidate) => candidate.name === transform.field);
                const value = field && initialValue(field, derive(transform.using, data[transform.from]));
                if (value !== undefined && !isFieldLocked(transform.field)) setValue(transform.field, value);
                return;
            }
            case 'copy': {
                const value = data[transform.field];
                void navigator.clipboard
                    .writeText(value == null ? '' : String(value))
                    .then(() => toast({ status: 'success', title: t('forms.actions.copied') }))
                    .catch(() => toast({ status: 'danger', title: t('forms.actions.copy_failed') }));
                return;
            }
            default:
                throw new Error(`Unknown transform ${JSON.stringify(transform satisfies never)}`);
        }
    };

    const runAction = (action: FormAction) => {
        if (action.transform) return runTransform(action.transform);
        // A save that runs would race the action for the session, as a live change would.
        if (!actions || runningAction || writing || processing) return;
        const state = actions.states[action.name];
        if (!state || state.disabled) return;
        const sent = edits.current.count;
        setRunningAction(action.name);
        http.getClient()
            .request({
                method: 'post',
                url: `${actions.url}/${action.name}`,
                data: { action: actions.action, key: actions.key, state: data },
                headers: { Accept: 'application/json' },
            })
            .then((response) => {
                const result = JSON.parse(response.data) as FormActionResult;
                applyPatch(result, sent);
                if (result.notification) void toast(result.notification);
                if (result.redirect) router.visit(result.redirect);
            })
            .catch((failure: unknown) => {
                if (!(failure instanceof HttpResponseError)) return;
                void toast({ status: 'danger', title: responseMessage(failure) ?? t('errors.error') });
            })
            .finally(() => setRunningAction(null));
    };

    const send = (submission: Submission) => {
        const { method, url, options, wrap, only, keep } = submission;
        if (uploads > 0) return;
        // A live change that waits, or one that waits for its answer, goes first, as the two requests would race for
        // the session: the save follows once the form shows the answers.
        if (flushState() || changed || asking > 0) {
            setResubmit(submission);
            return;
        }
        last.current = submission;
        const mine = data;
        transform((values: FormStoreValues) => {
            const all = resolveForm(fields, values, operation, patches).values;
            const resolved = only
                ? Object.fromEntries(Object.entries(all).filter(([name]) => only.includes(name)))
                : all;
            const submitted = version.current === undefined ? resolved : { ...resolved, version: version.current };
            return wrap ? wrap(submitted) : submitted;
        });
        form.submit(method, url, {
            ...options,
            onSuccess: (page) => {
                const conflict = page.flash.conflict;
                if (conflict) {
                    const merge = mergeConflict(fields, base.current, keep ? current.current : mine, conflict.theirs);
                    version.current = conflict.version;
                    startFrom(merge.base, merge.values);
                    if (merge.conflicts.length > 0) {
                        setConflicts(merge.conflicts);
                    } else {
                        setResubmit(last.current);
                    }
                    return;
                }
                // A save that failed, such as one that the expired session refused, keeps the user's values, still
                // unsaved, rather than Inertia's taking them as the form's new defaults.
                if (failed(page)) {
                    form.setDefaults(base.current);
                    return options?.onSuccess?.(page);
                }
                // A save that lands back on this form keeps its state, so the form starts over from the record as
                // saved. Its passwords, which no record carries, start empty again instead of being resent.
                const saved = (page.props as { record?: ResourceRecord }).record;
                if (saved) {
                    const values = initialValues(fields, saved);
                    version.current = saved.version as Conflict['version'] | undefined;
                    startFrom(
                        values,
                        only
                            ? keepEdits(fields, base.current, mine, current.current, saved, values, only)
                            : keep
                              ? keepLater(fields, mine, current.current, values)
                              : values,
                    );
                }
                return options?.onSuccess?.(page);
            },
        });
    };
    const submit: FormStore['submit'] = (method, url, options, wrap) => send({ method, url, options, wrap });

    // A save that waits goes once the save it merged has finished, or the live changes before it were answered, and the
    // form shows the values they left.
    useEffect(() => {
        if (resubmit && !processing && !changed && asking === 0) {
            setResubmit(null);
            send(resubmit);
        }
    });

    return {
        components,
        operation,
        record,
        fields,
        values: data,
        states,
        patches,
        updateState: live && updateState,
        flushState: live && ((name) => void flushState(name)),
        submitted,
        // A field whose conditions never settle is left out, as the server rejects it.
        errors: { ...Object.fromEntries(unsettled.map((name) => [name, t('forms.unsettled')])), ...errors },
        isDirty,
        processing,
        uploading: uploads > 0,
        trackUpload: () => {
            setUploads((count) => count + 1);
            let ended = false;
            return () => {
                if (ended) return;
                ended = true;
                setUploads((count) => count - 1);
            };
        },
        setValue,
        submit,
        saveAlone:
            endpoint && operation === 'edit'
                ? (only) =>
                      send({ method: 'patch', url: `${endpoint.url}?_section=1`, options: endpoint.options, only })
                : undefined,
        autosave:
            endpoint && operation === 'edit'
                ? (onFinish) =>
                      send({
                          method: 'patch',
                          url: `${endpoint.url}?_autosave=1`,
                          keep: true,
                          options: {
                              ...endpoint.options,
                              preserveScroll: true,
                              onSuccess: (page) => onFinish(!failed(page)),
                              onError: () => onFinish(false),
                              onNetworkError: () => {
                                  onFinish(false);
                                  return false;
                              },
                          },
                      })
                : undefined,
        conflicts,
        resolveConflicts: (theirs) => {
            const taken = conflicts.filter(({ field }) => theirs.includes(field.name));
            setData((current: FormStoreValues) => ({
                ...current,
                ...Object.fromEntries(taken.map(({ field, theirs }) => [field.name, theirs])),
            }));
            setConflicts([]);
            setResubmit(last.current);
        },
        dismissConflicts: () => setConflicts([]),
        validate:
            precognitive &&
            ((only, onValid) => {
                transform((values: FormStoreValues) => {
                    const resolved = resolveForm(fields, values, operation, patches).values;
                    return endpoint?.wrap?.(resolved) ?? resolved;
                });
                precognitive.validate({
                    only,
                    onPrecognitionSuccess: () => onValid(),
                    onForbidden: (response) =>
                        void toast({ status: 'danger', title: (response.data as { message: string }).message }),
                });
            }),
        validating: precognitive?.validating ?? false,
        actionState,
        runAction,
        runningAction,
    };
}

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
 * ignores it. A patch adds to what the conditions make of a field: it hides, requires or disables it on top of them.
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
    const resolved = resolveFields(fields, (excluded) => {
        const submitted = { ...values };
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

/** The fields' patches after `next`, the patches of a later answer: each field's keys that it sets replace them. */
export function mergePatches(
    current: Record<string, FieldPatch>,
    next: Record<string, FieldPatch>,
): Record<string, FieldPatch> {
    const merged = { ...current };
    for (const [name, patch] of Object.entries(next)) merged[name] = { ...merged[name], ...patch };
    return merged;
}

/** The message of a JSON error answer, such as a policy's denial. */
function responseMessage(failure: HttpResponseError): string | undefined {
    try {
        return (JSON.parse(failure.response.data) as { message?: string }).message || undefined;
    } catch {
        return undefined;
    }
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
                        initialValue(field, derive(field.deriveFrom.using, values[field.deriveFrom.field])),
                        values[field.name],
                    ),
            )
            .map(({ name }) => name),
    );
}

/** The values that the fields among `following` derive from the field `name`, whose value becomes `value`. */
export function derivedValues(
    fields: FormField[],
    following: Set<string>,
    name: string,
    value: FormDataConvertible,
): FormStoreValues {
    return Object.fromEntries(
        fields.flatMap((field) =>
            field.deriveFrom?.field === name && following.has(field.name)
                ? [[field.name, initialValue(field, derive(field.deriveFrom.using, value))]]
                : [],
        ),
    );
}

/** The values the fields start with: the record's, or on the create page, the fields' defaults. */
export function initialValues(fields: FormField[], record?: ResourceRecord): FormStoreValues {
    return Object.fromEntries(
        fields.flatMap((component) => {
            const value = initialValue(component, record ? record[component.name] : component.default);
            return value === undefined ? [] : [[component.name, value]];
        }),
    );
}

/**
 * The value a field starts with, as it submits it: a switch is a boolean, a number input a number, a multiple select
 * a list, and no value `null`. A password starts empty, and a `Hidden` field without a value submits nothing. A host's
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
            return typeof value === 'string' && value !== '' ? value : component.nullable ? null : '';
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
export function textValue(component: TextInput | Textarea | ColorPicker, text: string) {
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
        if (!isBuiltin(component) || isEntry(component) || isContent(component)) return [];
        return isLayout(component) ? shownFields(component.children, operation) : [component];
    });
}
