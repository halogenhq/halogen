import {
    HttpResponseError,
    router,
    type FormDataConvertible,
    type Page,
    type RequestPayload,
    type UseFormSubmitOptions,
    type VisitOptions,
} from '@inertiajs/core';
import { createValidator, toSimpleValidationErrors, type ValidationConfig, type Validator } from 'laravel-precognition';
import { shownFields, type FormField } from './components';
import type { FieldState } from './expr';
import { keepEdits, keepLater, mergeConflict, mergeSaved, type FieldConflict } from './form-merge';
import { mergePatches, movedPaths, resolveForm, stepPatch, withStateValue } from './form-patches';
import {
    copyNotification,
    derivedValues,
    followers,
    initialValues,
    isLocked,
    runTransform,
    type FormValues,
} from './form-values';
import type { Translator } from './i18n';
import { sameJson } from './json';
import { rememberDraft, restoreDraft } from './remember';
import { endSession } from './session-ended';
import {
    errorMessage,
    failed,
    isUnauthenticated,
    isVisiting,
    isWriting,
    requestJson,
    subscribeToVisits,
} from './writes';
import type {
    Component,
    Conflict,
    FieldPatch,
    Flash,
    FormAction,
    FormActionResult,
    FormStatePatch,
    Notification,
    Operation,
    RecordActionState,
    ResourceRecord,
} from './contract.gen';

// How long after the last change the draft is remembered, since each write clones and encrypts the whole page.
export const DRAFT_PAUSE = 500;

// A failed save leaves the form's changes unsaved.
export type AutosaveStatus = 'saving' | 'saved' | 'failed';

// A form's state as its fields read it, which a renderer binds to its own framework from the session's snapshot.
export type FormStore = {
    components: Component[];
    operation: Operation;
    // What the form's entries show: the record's values, or a repeater item's or a modal's fill.
    record?: Record<string, unknown>;
    // The fields the page shows, inside layouts or not: built-ins and the host's.
    fields: FormField[];
    values: FormValues;
    // What each field's conditions and the live fields' `patches` make of it.
    states: Map<string, FieldState>;
    // What the live fields' state hooks changed of how the page shows each field, by field, or by an item's
    // field's path, as `sections.2.data.title`.
    patches: Record<string, FieldPatch>;
    // Sends the form's state for the live field `name`'s state hook, at once, once its value has stopped
    // changing for `wait` milliseconds, or with `Infinity`, once `flushState` sends it. Only the answer to the latest
    // request applies, and never to a field the user edited since. A save sends the waiting change first and waits for
    // the answers, and a change waits for a save, whose record replaces the values that it would send.
    updateState?: (name: string, wait?: number) => void;
    flushState?: (name: string) => void;
    // The item at each index `i` of the list field `list` is the one that was at `from[i]`, or a new one at `-1`, as a
    // reorder, an insert, a clone or a delete leaves it. The patches under the items follow them, and so does what an
    // answer to a request sent before says of them.
    moveItems: (list: string, from: number[]) => void;
    // The values the form would submit now, which the conditions of a layout or a callout read.
    submitted: FormValues;
    // The server's errors, and the error of each field whose conditions never settle.
    errors: Record<string, string>;
    // Shows these errors in place of the server's, as a save's would show.
    setErrors: (errors: Record<string, string>) => void;
    isDirty: boolean;
    processing: boolean;
    // A save waits for every upload, whose token isn't in the form until it ends.
    uploading: boolean;
    // Counts an upload as pending until the returned function ends it.
    trackUpload: () => () => void;
    // Writes the value the user gave a field, and the fields that still follow it derive theirs.
    setValue: (name: string, value: FormDataConvertible) => void;
    // `wrap` places the values in a larger body, such as a bulk action's beside its selection.
    submit: (
        method: 'post' | 'patch',
        url: string,
        options?: UseFormSubmitOptions,
        wrap?: (values: FormValues) => object,
    ) => void;
    // Saves the fields `only` alone through the endpoint, as a section's `saveSection` does, and keeps the user's
    // changes to the others, unsaved. Only an edit page with an endpoint has it.
    saveAlone?: (only: string[]) => void;
    // Where the last autosave is, until the user saves the form.
    autosave: AutosaveStatus | null;
    // The fields that both this form and a save that overtook it changed, which wait for the user's choice.
    conflicts: FieldConflict[];
    // Takes their values of the conflicting fields `theirs` names, keeps this form's of the others, and saves.
    resolveConflicts: (theirs: string[]) => void;
    dismissConflicts: () => void;
    // Merges the record as another user's save left it, which the edit page reloaded alone (D55), from `snapshot`, the
    // values when the reload began. The form takes the record's version once no field conflicts, so that a save before
    // the user chooses still meets the version check. Only an edit page with an endpoint has it.
    mergeRecord?: (record: Record<string, unknown>, snapshot: FormValues) => void;
    recordConflicts: FieldConflict[];
    // Takes their values of the `recordConflicts` that `theirs` names and the record's version, without saving.
    resolveRecordConflicts: (theirs: string[]) => void;
    // Validates the fields `only` against the save's rules through Precognition (D29), and runs `onValid` once none has
    // an error, after taking what a wizard step's validation hook changed.
    validate?: (only: string[], onValid: () => void) => void;
    // Validates the field `name` as the user leaves it, when its value changed since the server last saw it. An
    // action's modal wraps its input under other names than its fields', so its fields wait for the run.
    validateField?: (name: string) => void;
    validating: boolean;
    // `undefined` when the page doesn't show the action. One that the browser runs alone always shows, but one that
    // sets a field the page leaves read-only.
    actionState: (action: FormAction) => RecordActionState | undefined;
    // The browser runs a `transform` alone. Any other action posts the form's state to the `actions` endpoint, and the
    // form takes its answer as a live field's, shows its toast and follows its redirect.
    runAction: (action: FormAction) => void;
    // The action that runs on the server, which keeps the others from running.
    runningAction: string | null;
};

// Where a save goes, which Precognition asks too, with `wrap` placing the values in a larger body.
export type FormEndpoint = {
    method: 'post' | 'patch';
    url: string;
    options?: UseFormSubmitOptions;
    wrap?: (values: FormValues) => object;
};

// Where the live fields send the form's state, with the save it is authorized as where the route serves more than one.
export type LiveEndpoint = { url: string; action?: 'create' | 'update'; key?: string };

// The route under which a form's actions run, `{form}/form-actions`, and what each is for the user, by name.
export type ActionsEndpoint = LiveEndpoint & { states: Record<string, RecordActionState> };

export type FormSessionOptions = {
    components: Component[];
    operation: Operation;
    record?: Record<string, unknown>;
    endpoint?: FormEndpoint;
    live?: LiveEndpoint;
    actions?: ActionsEndpoint;
    // The unsaved values that the page's history entry kept (`restoreDraft`), which differ from the record's, unsaved.
    draft?: FormValues;
    // What the page's history entry keeps the unsaved values under (`formDraftKey`). A form without it keeps none.
    draftKey?: string;
    // Saves the edit page `delay` milliseconds after the last change, but one to the fields `except`.
    autosave?: { delay: number; except?: ReadonlySet<string> };
    t: Translator;
    notify: (notification: Notification) => void;
};

export type FormSession = {
    subscribe: (listener: () => void) => () => void;
    getSnapshot: () => FormStore;
    // Takes the latest options without telling the listeners, as a render does; the methods read them when they run.
    setOptions: (options: FormSessionOptions) => void;
};

type Submission = {
    method: 'post' | 'patch';
    url: string;
    options?: UseFormSubmitOptions;
    wrap?: (values: FormValues) => object;
    only?: string[];
    // Whether what the user changes while the save runs stays, unsaved, over the record as saved.
    keep?: boolean;
};

// A form over Inertia's core router and `http`, as Inertia's adapters build their form helpers: an edit sends back the
// version of the record it started from, and when another save changed the record since, the server writes nothing and
// flashes a `conflict` (D24), which the form merges, saving again when no field conflicts.
export function createFormSession(initial: FormSessionOptions): FormSession {
    let options = initial;
    let shown = {
        components: options.components,
        operation: options.operation,
        fields: shownFields(options.components, options.operation),
    };
    const fieldsOf = () => {
        if (shown.components !== options.components || shown.operation !== options.operation) {
            shown = {
                components: options.components,
                operation: options.operation,
                fields: shownFields(options.components, options.operation),
            };
        }
        return shown.fields;
    };

    const start = initialValues(shown.fields, options.record);
    let values = options.draft ? drafted(shown.fields, start, options.draft) : start;
    // Inertia's form keeps `defaults` for `isDirty`, and the form its own `base` to merge from, which a save that lands
    // on another page leaves behind.
    let defaults = start;
    let base = start;
    let errors: Record<string, string> = {};
    let patches: Record<string, FieldPatch> = {};
    let processing = false;
    let uploads = 0;
    let validating = false;
    let runningAction: string | null = null;
    let conflicts: FieldConflict[] = [];
    let recordConflicts: FieldConflict[] = [];
    let version = options.record?.version as Conflict['version'] | undefined;
    // The version of another user's save, which the form takes once the user has chosen.
    let savedVersion: Conflict['version'] | undefined;
    // The live field whose change goes once no write runs, and the one whose change waits for the user to stop typing
    // or to leave it.
    let changed: string | null = null;
    let waiting: { name: string; timer?: ReturnType<typeof setTimeout> } | null = null;
    // The live requests in flight, and the latest, the only one whose answer applies.
    let asking = 0;
    let latest = 0;
    const edits = { count: 0, last: new Map<string, number>() };
    // The moves of lists' items since the oldest request in flight, each after the edit it counts as: an answer to a
    // request sent before names the items by where they were.
    let moves: { edit: number; list: string; from: number[] }[] = [];
    let following = followers(shown.fields, values);
    // A save that waits for the save it merged, or for the live changes, validations, actions and visits before it.
    let resubmit: Submission | null = null;
    let last: Submission | null = null;
    let defaultsSet = false;
    let validator: Validator | undefined;
    let autosaved: AutosaveStatus | null = null;
    // The values that the draft's and the autosave's timers follow, so that what the form opens with starts neither.
    let followed = values;
    let draftTimer: ReturnType<typeof setTimeout> | undefined;
    let autosaveTimer: ReturnType<typeof setTimeout> | undefined;

    const listeners = new Set<() => void>();
    let stopFollowing: (() => void) | undefined;
    let revision = 0;

    const emit = () => {
        revision++;
        for (const listener of listeners) listener();
        pump();
    };

    // A session nobody follows sends nothing, as a form that left the page.
    const pump = () => {
        if (listeners.size === 0) return;
        followEdits();
        if (changed !== null && !isWriting()) sendChange();
        if (
            resubmit &&
            !processing &&
            changed === null &&
            asking === 0 &&
            !validating &&
            runningAction === null &&
            !isVisiting()
        ) {
            const submission = resubmit;
            resubmit = null;
            send(submission);
        }
    };

    const followEdits = () => {
        if (values === followed) return;
        const before = followed;
        followed = values;
        if (options.draftKey !== undefined) {
            clearTimeout(draftTimer);
            draftTimer = setTimeout(keepDraft, DRAFT_PAUSE);
        }
        const { autosave } = options;
        if (!autosave) return;
        const names = Object.keys({ ...before, ...values });
        if (names.some((name) => !autosave.except?.has(name) && before[name] !== values[name])) waitForAutosave();
    };

    // A running save forgets the draft, and one that fails, which leaves the form dirty, remembers it again. A form
    // that left the page writes nothing, as the history's entry is another page's.
    const keepDraft = () => {
        clearTimeout(draftTimer);
        draftTimer = undefined;
        const { draftKey, record } = options;
        if (draftKey === undefined || listeners.size === 0) return;
        const unsaved = !processing && !sameJson(values, defaults);
        if (!unsaved && !restoreDraft(draftKey, record?.version)) return;
        rememberDraft(draftKey, fieldsOf(), unsaved ? values : null, record?.version);
    };

    const flushDraft = () => {
        if (draftTimer !== undefined) keepDraft();
    };

    // A page that lands carries the remembered state that Inertia read before it, which may hold a draft since changed,
    // saved or discarded, so the draft is kept or forgotten again.
    const followPage = () => {
        const stops = [
            router.on('before', flushDraft),
            router.on('success', keepDraft),
            router.on('error', keepDraft),
            router.on('clientVisit', keepDraft),
        ];
        const onVisibilityChange = () => {
            if (document.visibilityState === 'hidden') flushDraft();
        };
        // Back and forward fire after the browser moved to the other page's entry, which the draft would overwrite. A
        // link to a place on this page brings no state.
        const onPopState = (event: PopStateEvent) => {
            if (event.state === null) return;
            clearTimeout(draftTimer);
            draftTimer = undefined;
        };
        document.addEventListener('visibilitychange', onVisibilityChange);
        window.addEventListener('popstate', onPopState);
        return () => {
            for (const stop of stops) stop();
            document.removeEventListener('visibilitychange', onVisibilityChange);
            window.removeEventListener('popstate', onPopState);
        };
    };

    const waitForAutosave = () => {
        clearTimeout(autosaveTimer);
        autosaveTimer = setTimeout(saveOnItsOwn, options.autosave?.delay);
    };

    let memo: {
        fields: FormField[];
        values: FormValues;
        operation: Operation;
        patches: Record<string, FieldPatch>;
        resolved: ReturnType<typeof resolveForm>;
    } | null = null;
    const resolved = () => {
        const fields = fieldsOf();
        const { operation } = options;
        if (
            !memo ||
            memo.fields !== fields ||
            memo.values !== values ||
            memo.operation !== operation ||
            memo.patches !== patches
        ) {
            memo = { fields, values, operation, patches, resolved: resolveForm(fields, values, operation, patches) };
        }
        return memo.resolved;
    };

    const replaceErrors = (next: Record<string, string>) => {
        errors = next;
        validator?.setErrors(next);
        emit();
    };

    // Inertia's `setDefaults` merges into the defaults.
    const setDefaults = (next: FormValues) => {
        defaults = { ...defaults, ...next };
        defaultsSet = true;
        validator?.defaults(defaults);
    };

    const startFrom = (start: FormValues, kept: FormValues) => {
        base = start;
        following = followers(fieldsOf(), kept);
        // An answer to a request about the values before is stale.
        latest++;
        setDefaults(start);
        values = kept;
    };

    // The values the server set, by field or by an item's field's path, apply but to the fields the user edited after
    // the `sent`th edit, as does a list whose items they edited, which an item's field writes.
    const applyPatch = (patch: FormStatePatch, sent: number) => {
        const since = moves.filter(({ edit }) => edit > sent);
        const follow = <T>(entries: Record<string, T>) =>
            since.reduce((moved, { list, from }) => movedPaths(moved, list, from), entries);
        const set = Object.entries(follow(patch.state ?? {})).filter(
            ([path]) => (edits.last.get(path.split('.')[0]) ?? 0) <= sent,
        );
        const fields = fieldsOf();
        if (set.length > 0) {
            values = set.reduce(
                (current, [path, value]) => withStateValue(fields, current, path, value) ?? current,
                values,
            );
        }
        patches = mergePatches(patches, follow(patch.fields ?? {}));
        emit();
    };

    const tellRefusal = (refusal: unknown) =>
        options.notify({ status: 'danger', title: errorMessage(refusal) ?? options.t('errors.error') });

    // The renderer tells of the network's failures itself.
    const tellFailure = (failure: unknown) => {
        if (isUnauthenticated(failure)) endSession();
        else if (failure instanceof HttpResponseError) tellRefusal(failure);
    };

    const sendChange = () => {
        const { live } = options;
        const name = changed;
        changed = null;
        if (!live || name === null) return;
        const request = ++latest;
        const sent = edits.count;
        asking++;
        requestJson<FormStatePatch>({
            method: 'post',
            url: live.url,
            data: { action: live.action, key: live.key, field: name, state: values },
        })
            .then((patch) => {
                if (request === latest) applyPatch(patch, sent);
            })
            .catch((failure: unknown) => {
                if (request === latest) tellFailure(failure);
            })
            .finally(() => {
                asking--;
                pump();
            });
    };

    const flush = (name?: string) => {
        const next = waiting;
        if (!next || (name !== undefined && next.name !== name)) return false;
        clearTimeout(next.timer);
        waiting = null;
        changed = next.name;
        pump();
        return true;
    };

    const updateState = (name: string, wait?: number) => {
        const other = waiting && waiting.name !== name ? waiting.name : null;
        clearTimeout(waiting?.timer);
        waiting = null;
        if (wait === undefined) {
            // The state it sends carries the waiting field's value too.
            changed = name;
        } else {
            if (other !== null) changed = other;
            waiting = { name, timer: Number.isFinite(wait) ? setTimeout(() => flush(), wait) : undefined };
        }
        pump();
    };

    const flushState = (name: string) => void flush(name);

    const moveItems = (list: string, from: number[]) => {
        patches = movedPaths(patches, list, from);
        // With no request in flight, no answer reads the moves before this one.
        const idle = changed === null && asking === 0 && !runningAction && !validating;
        moves = [...(idle ? [] : moves), { edit: ++edits.count, list, from }];
        emit();
    };

    const setValue = (name: string, value: FormDataConvertible) => {
        following.delete(name);
        const derived = derivedValues(fieldsOf(), following, name, { ...values, [name]: value });
        const edit = ++edits.count;
        for (const edited of [name, ...Object.keys(derived)]) edits.last.set(edited, edit);
        values = { ...values, ...derived, [name]: value };
        emit();
    };

    const isFieldLocked = (name: string) => {
        const field = fieldsOf().find((candidate) => candidate.name === name);
        const state = resolved().states.get(name);
        return !field || isLocked(field, options.operation) || !!state?.hidden || !!state?.disabled;
    };

    const actionState = (action: FormAction): RecordActionState | undefined => {
        const transform = action.transform;
        if (!transform) return options.actions?.states[action.name];
        if (transform.type === 'copy') return {};
        return options.operation === 'view' ? undefined : { disabled: isFieldLocked(transform.field) };
    };

    const runAction = (action: FormAction) => {
        const { actions, notify, t } = options;
        if (action.transform) {
            runTransform(action.transform, {
                fields: fieldsOf(),
                values,
                isLocked: isFieldLocked,
                setValue,
                copied: (done) => notify(copyNotification(t, done)),
            });
            return;
        }
        // The record that a running save lands with would replace the values that the action sets.
        if (!actions || runningAction || isWriting() || processing) return;
        const state = actions.states[action.name];
        if (!state || state.disabled) return;
        const sent = edits.count;
        runningAction = action.name;
        emit();
        requestJson<FormActionResult>({
            method: 'post',
            url: `${actions.url}/${action.name}`,
            data: { action: actions.action, key: actions.key, state: values },
        })
            .then((result) => {
                applyPatch(result, sent);
                if (result.notification) options.notify(result.notification);
                if (result.redirect) router.visit(result.redirect);
            })
            .catch(tellFailure)
            .finally(() => {
                // The patch has applied, so a save that waited for the action sends the values it set.
                runningAction = null;
                emit();
            });
    };

    // Whether the save's own `onSuccess` follows: a conflict saves again, or waits for the user, instead.
    const settle = (page: Page, submission: Submission, mine: FormValues): boolean => {
        const fields = fieldsOf();
        const conflict = (page.flash as Flash | undefined)?.conflict;
        if (conflict) {
            const merge = mergeConflict({
                fields,
                base,
                mine: submission.keep ? values : mine,
                theirs: conflict.theirs,
            });
            version = conflict.version;
            recordConflicts = [];
            startFrom(merge.base, merge.values);
            if (merge.conflicts.length > 0) {
                conflicts = merge.conflicts;
            } else {
                resubmit = last;
            }
            emit();
            return false;
        }
        // A save that failed, such as one that the expired session refused, keeps the user's values, still unsaved.
        if (failed(page)) {
            setDefaults(base);
            emit();
            return true;
        }
        // A save that lands back on this form starts it over from the record as saved, whose passwords start empty.
        const landed = (page.props as { record?: ResourceRecord }).record;
        if (landed) {
            const saved = initialValues(fields, landed);
            const { only, keep } = submission;
            const kept = only
                ? keepEdits({ fields, base, mine, latest: values, saved: landed, values: saved, only })
                : keep
                  ? keepLater({ fields, mine, latest: values, saved })
                  : saved;
            version = landed.version as Conflict['version'] | undefined;
            recordConflicts = [];
            startFrom(saved, kept);
            emit();
        }
        return true;
    };

    const send = (submission: Submission) => {
        const { method, url, options: visit, wrap, only } = submission;
        if (uploads > 0) return;
        // A live change that waits or waits for its answer goes first, as the save sends the values it sets, and so do a
        // validation, whose errors would land over the save's, a form action, and a visit in flight (`isVisiting`).
        if (flush() || changed !== null || asking > 0 || validating || runningAction !== null || isVisiting()) {
            resubmit = submission;
            return;
        }
        last = submission;
        const mine = values;
        const all = resolved().values;
        const chosen = only ? Object.fromEntries(Object.entries(all).filter(([name]) => only.includes(name))) : all;
        const submitted = version === undefined ? chosen : { ...chosen, version };
        defaultsSet = false;
        const callbacks: VisitOptions = {
            ...visit,
            onStart: (pending) => {
                processing = true;
                keepDraft();
                emit();
                return visit?.onStart?.(pending);
            },
            onSuccess: async (page, details) => {
                replaceErrors({});
                const result = settle(page, submission, mine) ? await visit?.onSuccess?.(page, details) : undefined;
                if (!defaultsSet) {
                    defaults = values;
                    emit();
                }
                return result;
            },
            onError: (failure, details) => {
                replaceErrors(failure);
                return visit?.onError?.(failure, details);
            },
            onFinish: (active) => {
                processing = false;
                keepDraft();
                emit();
                return visit?.onFinish?.(active);
            },
        };
        router[method](url, (wrap ? wrap(submitted) : submitted) as RequestPayload, callbacks);
    };

    const precognition = (): Validator => {
        if (validator) return validator;
        // Precognition validates the values that the save would send.
        const created = createValidator((client) => {
            const { endpoint } = options;
            if (!endpoint) return Promise.resolve(null);
            const submitted = resolved().values;
            const body = (endpoint.wrap?.(submitted) ?? submitted) as Record<string, unknown>;
            return client[endpoint.method](endpoint.url, body);
        }, defaults);
        created.setErrors(errors);
        created
            .on('validatingChanged', () => {
                validating = created.validating();
                emit();
            })
            .on('errorsChanged', () => {
                errors = toSimpleValidationErrors(created.errors());
                emit();
            });
        validator = created;
        return created;
    };

    // A validation that the server refuses rather than answers, such as a policy's denial or a locked record's 409,
    // shows its message, where Precognition would otherwise throw it.
    const refusals = (): ValidationConfig => {
        const refused = (response: { data: unknown }) => tellRefusal(response.data);
        return {
            onUnauthorized: () => endSession(),
            onForbidden: refused,
            onNotFound: refused,
            onConflict: refused,
            onLocked: refused,
        };
    };

    const validate = (only: string[], onValid: () => void) => {
        const sent = edits.count;
        precognition().validate({
            only,
            onPrecognitionSuccess: (response) => {
                const patch = stepPatch(response.headers);
                if (patch) applyPatch(patch, sent);
                onValid();
            },
            ...refusals(),
        });
    };

    // Precognition holds its requests back as the user moves on, and sends a value only once it changed since the
    // server last saw it.
    const validateField = (name: string) => {
        precognition().validate(name, resolved().values[name], refusals());
    };

    const submit: FormStore['submit'] = (method, url, visit, wrap) => {
        if (autosaved) {
            autosaved = null;
            emit();
        }
        send({ method, url, options: visit, wrap });
    };

    const saveAlone = (only: string[]) => {
        const { endpoint } = options;
        if (endpoint) send({ method: 'patch', url: `${endpoint.url}?_section=1`, options: endpoint.options, only });
    };

    // Without a toast and where the page was scrolled, keeping what the user types meanwhile, unsaved. A failed one waits
    // for the user's next change, and the edits made while a save runs wait for another delay.
    const saveOnItsOwn = () => {
        const { autosave, endpoint, operation } = options;
        if (!autosave || !endpoint || operation !== 'edit') return;
        if (processing) {
            waitForAutosave();
            return;
        }
        if (uploads > 0 || conflicts.length > 0 || sameJson(values, defaults)) return;
        const finish = (status: AutosaveStatus) => {
            autosaved = status;
            emit();
        };
        finish('saving');
        send({
            method: 'patch',
            url: `${endpoint.url}?_autosave=1`,
            keep: true,
            options: {
                ...endpoint.options,
                preserveScroll: true,
                onSuccess: (page) => finish(failed(page) ? 'failed' : 'saved'),
                onError: () => finish('failed'),
                onHttpException: () => finish('failed'),
                onNetworkError: () => {
                    finish('failed');
                    return false;
                },
            },
        });
    };

    const trackUpload = () => {
        uploads++;
        emit();
        let ended = false;
        return () => {
            if (ended) return;
            ended = true;
            uploads--;
            emit();
        };
    };

    const resolveConflicts = (theirs: string[]) => {
        const taken = conflicts.filter(({ field }) => theirs.includes(field.name));
        values = { ...values, ...Object.fromEntries(taken.map(({ field, theirs }) => [field.name, theirs])) };
        conflicts = [];
        resubmit = last;
        emit();
    };

    const dismissConflicts = () => {
        conflicts = [];
        emit();
    };

    const mergeRecord = (record: Record<string, unknown>, snapshot: FormValues) => {
        const merge = mergeSaved({ fields: fieldsOf(), base, snapshot, latest: values, theirs: record });
        const next = record.version as Conflict['version'] | undefined;
        if (merge.conflicts.length === 0) {
            version = next;
        } else {
            savedVersion = next;
        }
        recordConflicts = merge.conflicts;
        startFrom(merge.base, merge.values);
        emit();
    };

    // Every conflicting field's base becomes their value, so that the fields that keep this form's value show as
    // changed from the record as saved.
    const resolveRecordConflicts = (theirs: string[]) => {
        const saved = Object.fromEntries(recordConflicts.map(({ field, theirs }) => [field.name, theirs]));
        const taken = Object.fromEntries(Object.entries(saved).filter(([name]) => theirs.includes(name)));
        base = { ...base, ...saved };
        setDefaults(base);
        values = { ...values, ...taken };
        version = savedVersion;
        recordConflicts = [];
        emit();
    };

    let snapshot: FormStore | undefined;
    let snapshotKey: unknown[] = [];
    const getSnapshot = (): FormStore => {
        const { components, operation, record, endpoint, live, actions, t } = options;
        const key = [revision, components, operation, record, actions?.states, !!endpoint, !!live, !!endpoint?.wrap, t];
        if (snapshot && key.every((part, index) => Object.is(part, snapshotKey[index]))) return snapshot;
        snapshotKey = key;
        const { states, unsettled, values: submitted } = resolved();
        const editing = !!endpoint && operation === 'edit';
        snapshot = {
            components,
            operation,
            record,
            fields: fieldsOf(),
            values,
            states,
            patches,
            updateState: live ? updateState : undefined,
            flushState: live ? flushState : undefined,
            moveItems,
            submitted,
            // A field whose conditions never settle is left out, as the server rejects it.
            errors: { ...Object.fromEntries(unsettled.map((name) => [name, t('forms.unsettled')])), ...errors },
            setErrors: replaceErrors,
            isDirty: !sameJson(values, defaults),
            processing,
            uploading: uploads > 0,
            trackUpload,
            setValue,
            submit,
            saveAlone: editing ? saveAlone : undefined,
            autosave: autosaved,
            conflicts,
            resolveConflicts,
            dismissConflicts,
            mergeRecord: editing ? mergeRecord : undefined,
            recordConflicts,
            resolveRecordConflicts,
            validate: endpoint ? validate : undefined,
            validateField: endpoint && !endpoint.wrap ? validateField : undefined,
            validating,
            actionState,
            runAction,
            runningAction,
        };
        return snapshot;
    };

    const subscribe = (listener: () => void) => {
        listeners.add(listener);
        if (listeners.size === 1) {
            const stops = [subscribeToVisits(pump)];
            if (options.draftKey !== undefined) stops.push(followPage());
            stopFollowing = () => {
                for (const stop of stops) stop();
            };
            pump();
        }
        return () => {
            if (!listeners.delete(listener) || listeners.size > 0) return;
            stopFollowing?.();
            stopFollowing = undefined;
            clearTimeout(waiting?.timer);
            waiting = null;
            clearTimeout(draftTimer);
            draftTimer = undefined;
            clearTimeout(autosaveTimer);
        };
    };

    const setOptions = (next: FormSessionOptions) => {
        options = next;
    };

    return { subscribe, getSnapshot, setOptions };
}

// The draft's values, as if the user had typed them: a field that follows the one it derives from takes its derived
// value, unless the draft holds a value of its own.
function drafted(fields: FormField[], initial: FormValues, draft: FormValues): FormValues {
    const following = followers(fields, initial);
    return Object.keys(draft).reduce(
        (values, name) => ({ ...values, ...derivedValues(fields, following, name, values), ...draft }),
        { ...initial, ...draft },
    );
}
