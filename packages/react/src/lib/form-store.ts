import {
    derivedValues,
    failed,
    followers,
    initialValues,
    isLocked,
    isRequesting,
    keepEdits,
    keepLater,
    mergeConflict,
    mergePatches,
    mergeSaved,
    movedPaths,
    resolveForm,
    runTransform,
    shownFields,
    stepPatch,
    withStateValue,
    type ActionsEndpoint,
    type AnyComponent,
    type Conflict,
    type FieldConflict,
    type FieldPatch,
    type FormAction,
    type FormActionResult,
    type FormEndpoint,
    type FormField,
    type FormStatePatch,
    type FormStore,
    type FormStoreValues,
    type LiveEndpoint,
    type Operation,
    type RecordActionState,
    type ResourceRecord,
    type Translator,
} from '@halogenhq/core';
import { HttpResponseError, type UseFormSubmitOptions } from '@inertiajs/core';
import { http, router, useForm } from '@inertiajs/react';
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';
import { useIsRequesting, useIsWriting } from '@/lib/writes';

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
 * The values that `draft` gives a form that starts from `initial`, as if the user had typed them: a field that follows
 * the one it derives from takes its derived value, unless the draft holds a value of its own.
 */
function drafted(fields: FormField[], initial: FormStoreValues, draft: FormStoreValues): FormStoreValues {
    const following = followers(fields, initial);
    return Object.keys(draft).reduce(
        (values, name) => ({ ...values, ...derivedValues(fields, following, name, values), ...draft }),
        { ...initial, ...draft },
    );
}

/**
 * The form store of `operation`'s page over `components`, starting from `record` or the fields' defaults, whose save
 * goes to `endpoint`, whose live fields send its state to `live`, and whose actions run under `actions`. A `draft`, the
 * unsaved values that the page's history entry kept (`restoreDraft`), fills the fields it holds, which then differ from
 * the record's, unsaved.
 *
 * An edit sends back the `version` of the record it started from. When another save changed the record since, the
 * server writes nothing and flashes a `conflict` with the record's current values (D24): the store merges them into
 * the form, saves again when no field conflicts, and otherwise lists the `conflicts` for the user to resolve.
 */
export function useFormStore(
    components: AnyComponent[],
    operation: Operation,
    record?: Record<string, unknown>,
    endpoint?: FormEndpoint,
    live?: LiveEndpoint,
    actions?: ActionsEndpoint,
    draft?: FormStoreValues,
): FormStore {
    const fields = useMemo(() => shownFields(components, operation), [components, operation]);
    const [initial] = useState(() => initialValues(fields, record));
    // Inertia's `FormDataType` recurses into each value's type, which never ends on a recursive JSON type such as
    // `FormDataConvertible`, so the form's own type stays loose and the store types its values.
    const form = useForm<Record<string, any>>(draft ? drafted(fields, initial, draft) : initial);
    const precognitive = endpoint && form.withPrecognition(endpoint.method, endpoint.url);
    const validating = precognitive?.validating ?? false;
    const { data, errors, isDirty, processing, setData, transform } = form;
    const [patches, setPatches] = useState<Record<string, FieldPatch>>({});
    const {
        states,
        unsettled,
        values: submitted,
    } = useMemo(() => resolveForm(fields, data, operation, patches), [fields, data, operation, patches]);
    const t = useTranslator();
    const writing = useIsWriting();
    const requesting = useIsRequesting();
    // The live field whose change goes to the server once the store shows the value it changed to and no save runs.
    const [changed, setChanged] = useState<{ name: string } | null>(null);
    // The live field whose change waits for the user to stop typing or to leave it.
    const waiting = useRef<{ name: string; timer?: ReturnType<typeof setTimeout> } | null>(null);
    // How many live requests wait for their answers, the latest of them, which the only answer the store takes is
    // to, and the user's edits: how many there were, and the latest of each field.
    const [asking, setAsking] = useState(0);
    const latest = useRef(0);
    const edits = useRef({ count: 0, last: new Map<string, number>() });
    // The moves of lists' items since the oldest request in flight, each after the edit it counts as, which an answer
    // to a request sent before follows, as it names the items by where they were.
    const moves = useRef<{ edit: number; list: string; from: number[] }[]>([]);
    // The form's defaults, which Inertia doesn't expose, and the version of the record they are the values of.
    const base = useRef<FormStoreValues>(initial);
    const version = useRef(record?.version as Conflict['version'] | undefined);
    const [conflicts, setConflicts] = useState<FieldConflict[]>([]);
    // The conflicts with a save that another user made while the form was open, and that save's version, which the
    // form takes once the user has chosen.
    const [recordConflicts, setRecordConflicts] = useState<FieldConflict[]>([]);
    const savedVersion = useRef<Conflict['version'] | undefined>(undefined);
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
     * it set, by field or by an item's field's path, but in the fields that the user edited since, and what it changed
     * of how the page shows the fields.
     */
    const applyPatch = (patch: FormStatePatch, sent: number) => {
        const since = moves.current.filter(({ edit }) => edit > sent);
        const follow = <T>(entries: Record<string, T>) =>
            since.reduce((moved, { list, from }) => movedPaths(moved, list, from), entries);
        // A field that the user edited after the request was sent keeps the user's value, as does a list whose items
        // they edited, which an item's field writes.
        const set = Object.entries(follow(patch.state ?? {})).filter(
            ([path]) => (edits.current.last.get(path.split('.')[0]) ?? 0) <= sent,
        );
        if (set.length > 0) {
            setData((current: FormStoreValues) =>
                set.reduce((values, [path, value]) => withStateValue(fields, values, path, value) ?? values, current),
            );
        }
        setPatches((current) => mergePatches(current, follow(patch.fields ?? {})));
    };

    const moveItems = (list: string, from: number[]) => {
        setPatches((current) => movedPaths(current, list, from));
        // With no request in flight, no answer reads the moves before this one.
        const idle = !changed && asking === 0 && !runningAction && !validating;
        moves.current = [...(idle ? [] : moves.current), { edit: ++edits.current.count, list, from }];
    };

    const setValue: FormStore['setValue'] = (name, value) => {
        following.current.delete(name);
        const derived = derivedValues(fields, following.current, name, { ...data, [name]: value });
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

    const runAction = (action: FormAction) => {
        if (action.transform) {
            return runTransform(action.transform, {
                fields,
                values: data,
                isLocked: isFieldLocked,
                setValue,
                copied: (done) => copied(t, done),
            });
        }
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
        // A live change that waits, or one that waits for its answer, goes first, and so does a field's validation as
        // the user left it and any other request in flight, such as the badges that the page reloads as a save lands
        // back on it, as the two requests would race for the session (see `isRequesting`): the save follows once the
        // form shows the answers and the requests have finished.
        if (flushState() || changed || asking > 0 || validating || isRequesting()) {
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
                    setRecordConflicts([]);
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
                const landed = (page.props as { record?: ResourceRecord }).record;
                if (landed) {
                    const values = initialValues(fields, landed);
                    version.current = landed.version as Conflict['version'] | undefined;
                    setRecordConflicts([]);
                    startFrom(
                        values,
                        only
                            ? keepEdits(fields, base.current, mine, current.current, landed, values, only)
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

    // A save that waits goes once the save it merged has finished, or the live changes, validations and other requests
    // before it were answered, and the form shows the values they left.
    useEffect(() => {
        if (resubmit && !processing && !changed && asking === 0 && !validating && !requesting) {
            setResubmit(null);
            send(resubmit);
        }
    });

    // A validation that the server refuses rather than answers, such as a policy's denial or a locked record's 409,
    // shows its message, where Precognition would otherwise throw it.
    const refused = (response: { data: unknown }) =>
        void toast({ status: 'danger', title: answerMessage(response.data) ?? t('errors.error') });
    const refusals = {
        onUnauthorized: refused,
        onForbidden: refused,
        onNotFound: refused,
        onConflict: refused,
        onLocked: refused,
    };

    // A Precognition request validates the values that the save would send.
    const sendAsSaved = () =>
        transform((values: FormStoreValues) => {
            const resolved = resolveForm(fields, values, operation, patches).values;
            return endpoint?.wrap?.(resolved) ?? resolved;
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
        moveItems,
        submitted,
        // A field whose conditions never settle is left out, as the server rejects it.
        errors: { ...Object.fromEntries(unsettled.map((name) => [name, t('forms.unsettled')])), ...errors },
        setErrors: (shown) => {
            form.clearErrors();
            form.setError(shown);
        },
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
        mergeRecord:
            endpoint && operation === 'edit'
                ? (record, snapshot) => {
                      const merge = mergeSaved(fields, base.current, snapshot, current.current, record);
                      const next = record.version as Conflict['version'] | undefined;
                      if (merge.conflicts.length === 0) {
                          version.current = next;
                      } else {
                          savedVersion.current = next;
                      }
                      setRecordConflicts(merge.conflicts);
                      startFrom(merge.base, merge.values);
                  }
                : undefined,
        recordConflicts,
        resolveRecordConflicts: (theirs) => {
            // Every conflicting field's base becomes their value, so that the fields that keep this form's value show as
            // changed from the record as saved.
            const saved = Object.fromEntries(recordConflicts.map(({ field, theirs }) => [field.name, theirs]));
            const taken = Object.fromEntries(Object.entries(saved).filter(([name]) => theirs.includes(name)));
            base.current = { ...base.current, ...saved };
            form.setDefaults(base.current);
            setData((current: FormStoreValues) => ({ ...current, ...taken }));
            version.current = savedVersion.current;
            setRecordConflicts([]);
        },
        validate:
            precognitive &&
            ((only, onValid) => {
                sendAsSaved();
                const sent = edits.current.count;
                precognitive.validate({
                    only,
                    onPrecognitionSuccess: (response) => {
                        const patch = stepPatch(response.headers);
                        if (patch) applyPatch(patch, sent);
                        onValid();
                    },
                    ...refusals,
                });
            }),
        // Inertia's validator holds its requests back as the user moves on, and sends only a value that changed since the
        // server last saw it. An action's modal wraps its input beside the records it runs on, under other names than
        // its fields', so its fields wait for the run.
        validateField:
            precognitive && !endpoint?.wrap
                ? (name) => {
                      sendAsSaved();
                      precognitive.validate(name, refusals);
                  }
                : undefined,
        validating,
        actionState,
        runAction,
        runningAction,
    };
}

/** The message of a JSON error answer, such as a policy's denial. */
function responseMessage(failure: HttpResponseError): string | undefined {
    return answerMessage(failure.response.data);
}

/** The `message` of an error answer's JSON body, as text or as Precognition parsed it. */
function answerMessage(data: unknown): string | undefined {
    try {
        const body = (typeof data === 'string' ? JSON.parse(data) : data) as { message?: unknown } | null;
        return (typeof body?.message === 'string' && body.message) || undefined;
    } catch {
        return undefined;
    }
}

/** Tells the user whether a form action copied a field's value. */
export function copied(t: Translator, done: boolean) {
    toast(
        done
            ? { status: 'success', title: t('forms.actions.copied') }
            : { status: 'danger', title: t('forms.actions.copy_failed') },
    );
}
