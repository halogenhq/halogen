import {
    HttpResponseError,
    router,
    type FormDataConvertible,
    type Page,
    type RequestPayload,
    type UseFormSubmitOptions,
    type VisitOptions,
} from '@inertiajs/core';
import { announce } from '@ui-sdk/core';
import { createValidator, toSimpleValidationErrors, type ValidationConfig, type Validator } from 'laravel-precognition';
import { entriesAsText, entriesBesideFields, shownFields, type FormField, isBuiltin } from './components';
import { inLocale as valuesInLocale, type FieldState } from './expr';
import { errorsAfterChange, hasError, validatesOnBlur } from './field-text';
import { nestedForms } from './form-item';
import {
    keepEdits,
    keepLater,
    mergeConflict,
    mergeSaved,
    takenSuggestions,
    valueAt,
    type FieldConflict,
} from './form-merge';
import { mergePatches, movedPaths, resolveForm, stepPatch, withItemsFrom, withStateValue } from './form-patches';
import { inLocaleOf, isTranslatable, startingLocale, translatableNames, withLocaleValue } from './form-locales';
import {
    changeFieldAt,
    fieldReader,
    type AutosaveStatus,
    type FieldSuggestion,
    type FormActionModal,
    type FormSnapshot,
    type FormStore,
    type HeldUpload,
    type SaveFailure,
} from './form-store';
import {
    copyNotification,
    derivedValues,
    followers,
    initialValues,
    isLocked,
    runTransform,
    transformState,
    type FormValues,
} from './form-values';
import type { Translator } from './i18n';
import { isObject, sameItems, sameJson, sameValues } from './json';
import { keepLast } from './keep-last';
import { itemKeys as keysOf } from './list-fields';
import { confirmFirst, type ConfirmedAction } from './password-confirmation';
import { withParameter } from './record-navigation';
import { recordKey } from './record';
import { formDraftKey, passDraft, rememberDraft, restoreDraft } from './remember';
import { offeredButtons, withButtonValues } from './save-buttons';
import { endSession } from './session-ended';
import type { PendingUpload } from './upload';
import {
    errorMessage,
    failed,
    fieldErrors,
    ifMatch,
    isConfirmationRequired,
    isUnauthenticated,
    isVisiting,
    isWriting,
    requestJson,
    subscribeToVisits,
    visitConfirmation,
} from './writes';
import type {
    Component,
    EditSuggestion,
    FieldPatch,
    Flash,
    FormAction,
    FormActionResult,
    FormLocales,
    FormStatePatch,
    Notification,
    Operation,
    RecordActionState,
    RecordVersion,
    Resource,
    ResourceRecord,
    SaveButton,
} from './contract.gen';

// How long after the last change the draft is remembered, since each write clones and encrypts the whole page.
/** @internal */
export const DRAFT_PAUSE = 500;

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
    record?: ResourceRecord;
    // The page for which the server rendered the entries' states that `record` holds. The entries of a form without one
    // show Markdown and HTML as text.
    entryStatesOn?: Operation;
    // Those that the page came with, until the form's own.
    errors?: Record<string, string>;
    endpoint?: FormEndpoint;
    live?: LiveEndpoint;
    actions?: ActionsEndpoint;
    // The unsaved values that the page's history entry kept (`restoreDraft`), which differ from the record's, unsaved.
    draft?: FormValues;
    // What the page's history entry keeps the unsaved values under (`formDraftKey`). A form without it keeps none.
    draftKey?: string;
    // Saves the edit page `delay` milliseconds after the last change, but one to the fields `except`.
    autosave?: { delay: number; except?: ReadonlySet<string> };
    // The form's `saveButtons`.
    saveButtons?: SaveButton[];
    // The action that the form's save runs, which may ask the user to confirm it's them first.
    runs?: ConfirmedAction;
    // Of the modal that holds the form (`LoadedModal`), which gives up the question as it closes.
    signal?: AbortSignal;
    // The content locales of a form with translatable fields, the form's `locales`, and the page's address, whose
    // `?locale=` names the one that the form opens in. The page's, so that the server draws the locale that the browser
    // takes over.
    locales?: FormLocales;
    address?: string;
    t: Translator;
    notify: (notification: Notification) => void;
};

const NO_BUTTONS: SaveButton[] = [];

export type FormSession = FormStore & {
    // The methods read the latest when they run, and the listeners hear only of one that changes what the form shows.
    setOptions: (options: FormSessionOptions) => void;
};

type Submission = {
    method: 'post' | 'patch';
    url: string;
    options?: UseFormSubmitOptions;
    wrap?: (values: FormValues) => object;
    only?: string[];
    button?: SaveButton;
    isAutosave?: boolean;
    // Whether `runs` has asked the user to confirm it's them.
    confirmed?: boolean;
};

// A form over Inertia's core router and `http`, as Inertia's adapters build their form helpers: an edit sends back the
// version of the record it started from, and when another save changed the record since, the server writes nothing and
// flashes a `conflict`, which the form merges, saving again when no field conflicts.
/** @internal */
export function createFormSession(initial: FormSessionOptions): FormSession {
    let options = initial;
    const shown = keepLast(shownFields);
    const drawn = keepLast((components: Component[], page?: Operation, ...rendered: string[]) =>
        page ? entriesBesideFields(components, page, rendered) : entriesAsText(components),
    );
    const fieldsOf = () => shown(options.components, options.operation);

    const start = initialValues(fieldsOf(), options.record);
    let values = options.draft ? drafted(fieldsOf(), start, options.draft, options.operation) : start;
    // Inertia's form keeps `defaults` for `isDirty`, and the form its own `base` to merge from, which a save that lands
    // on another page leaves behind.
    let defaults = start;
    let base = start;
    let errors: Record<string, string> = {};
    // What is left of `options.errors`.
    let pageErrors = options.errors;
    let patches: Record<string, FieldPatch> = {};
    let processing = false;
    // What rich text and a host's fields upload, whose own code writes the token.
    let tracked = 0;
    // A file field's, by path.
    let uploads: Record<string, PendingUpload[]> = {};
    let uploadKeys = 0;
    // The keys of the lists whose items came, went or moved, by path.
    let itemKeys: Record<string, string[]> = {};
    let addedItems = 0;
    let validating = false;
    let runningAction: string | null = null;
    let conflicts: FieldConflict[] = [];
    let recordConflicts: FieldConflict[] = [];
    // The assistant's suggestions by path, and each field's value as its suggestion came, which says whether the user
    // edited the field since.
    let suggestions: Record<string, FieldSuggestion> = {};
    let suggestedOver: Record<string, unknown> = {};
    let version = options.record?.$version;
    // The version of another user's save, which the form takes once the user has chosen.
    let savedVersion: RecordVersion | undefined;
    // The live fields whose changes go once no write runs, and the one whose change waits for the user to stop typing
    // or to leave it.
    let changed: string[] = [];
    // Those whose change failed, which the next save asks for again before it goes.
    let unanswered: string[] = [];
    let waiting: { name: string; timer?: ReturnType<typeof setTimeout> } | null = null;
    // The live requests in flight, all of one field, and the latest, the only one whose answer applies. Another field's
    // change goes after them, with the state that they set.
    let asking = 0;
    let asked: string | null = null;
    let latest = 0;
    const edits = { count: 0, last: new Map<string, number>() };
    // The edits when the save in flight was sent, which the moves of its items since follow.
    let saving: number | null = null;
    // The moves of lists' items since the oldest request in flight, a save among them, each after the edit it counts as:
    // an answer to a request sent before names the items by where they were.
    let moves: { edit: number; list: string; from: number[] }[] = [];
    let following = followers(fieldsOf(), values, options.operation);
    // A save that waits for the save it merged, or for the live changes, validations, actions and visits before it.
    let resubmit: Submission | null = null;
    // The run of a modal that its user submitted while the page was saving, until the save lands.
    let heldRun: (() => void) | null = null;
    let last: Submission | null = null;
    let defaultsSet = false;
    let validator: Validator | undefined;
    let autosaved: AutosaveStatus | null = null;
    let failedSave: SaveFailure | null = null;
    // The button whose save the server found invalid, until the next answer: the form shows what that save asks for.
    let pressed: SaveButton | null = null;
    // The values that the draft's and the autosave's timers follow, so that what the form opens with starts neither.
    let followed = values;
    let draftTimer: ReturnType<typeof setTimeout> | undefined;
    let autosaveTimer: ReturnType<typeof setTimeout> | undefined;
    // The content locale that the translatable fields show, which a switch changes without a request.
    let locale = startingLocale(options.locales, options.address ?? '');
    // The one beside it, which the user asked for.
    let secondLocale: string | null = null;

    const listeners = new Set<() => void>();
    let stopFollowing: (() => void) | undefined;
    let leaving = new AbortController();
    let revision = 0;
    // While an edit of a list writes it, so that nobody hears of its items before their list has them.
    let isMoving = false;

    const publish = () => {
        revision++;
        if (isMoving) return;
        for (const listener of listeners) listener();
    };

    const emit = () => {
        publish();
        pump();
    };

    // A session nobody follows sends nothing, as a form that left the page.
    const pump = () => {
        if (listeners.size === 0 || isMoving) return;
        followEdits();
        if (!isWriting()) sendChange();
        if (
            resubmit &&
            !processing &&
            changed.length === 0 &&
            asking === 0 &&
            !validating &&
            runningAction === null &&
            !isVisiting()
        ) {
            const submission = resubmit;
            resubmit = null;
            send(submission);
        } else if (heldRun && !resubmit && !processing && runningAction === null && !isWriting()) {
            const run = heldRun;
            heldRun = null;
            run();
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
        const unsaved = !processing && !sameValues(values, defaults);
        if (!unsaved && !restoreDraft(draftKey, record?.$version)) return;
        rememberDraft(draftKey, fieldsOf(), unsaved ? values : null, record?.$version);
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

    const firstLocale = () => options.locales?.available[0]?.code ?? '';
    const resolve = keepLast(resolveForm);
    const resolved = () => resolve(fieldsOf(), values, options.operation, patches, firstLocale());

    // The form as the button would save it. A field that is open stays open whatever the button sets.
    const placed = keepLast(withButtonValues);
    const resolvePressed = keepLast(resolveForm);
    const overlaid = keepLast((own: ReturnType<typeof resolveForm>, whole: ReturnType<typeof resolveForm>) => {
        const states = [...whole.states].map(([name, state]): [string, FieldState] => [
            name,
            Object.hasOwn(own.values, name) ? { ...state, disabled: false } : state,
        ]);
        return { ...whole, states: new Map(states) };
    });
    const resolvedWith = (button: SaveButton) => {
        const set = placed(fieldsOf(), values, button);
        return overlaid(resolved(), resolvePressed(fieldsOf(), set, options.operation, patches, firstLocale()));
    };
    const displayed = () => (pressed ? resolvedWith(pressed) : resolved());

    // The fields that the button's values show or enable go too. The server puts the values themselves in place.
    const savedWith = (button: SaveButton): FormValues => {
        const opened = Object.entries(resolvedWith(button).values).filter(
            ([name]) => !Object.hasOwn(button.values, name),
        );
        return { ...Object.fromEntries(opened), ...resolved().values };
    };

    const offer = keepLast(offeredButtons);
    const offered = () => {
        const { saveButtons = NO_BUTTONS, operation } = options;
        if (saveButtons.length === 0) return saveButtons;
        return offer(saveButtons, fieldsOf(), values, resolved().values, operation, patches, firstLocale());
    };

    const replaceErrors = (next: Record<string, string>) => {
        errors = next;
        validator?.setErrors(next);
        emit();
    };

    const changeErrors = (change: (errors: Record<string, string>) => Record<string, string>) => {
        pageErrors = pageErrors && change(pageErrors);
        errors = change(errors);
        validator?.setErrors(errors);
    };

    const clearErrors: FormStore['clearErrors'] = (path, field) => {
        changeErrors((all) => errorsAfterChange(all, field, path));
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
        following = followers(fieldsOf(), kept, options.operation);
        // An answer to a request about the values before is stale.
        latest++;
        setDefaults(start);
        values = kept;
    };

    // The values the server set, by field or by an item's field's path, apply but to the fields the user edited after
    // the `sent`th edit, as does a list whose items they edited, which an item's field writes. Such a list keeps its items
    // too, and takes nothing of what the patch says by their new places.
    const applyPatch = (patch: FormStatePatch, sent: number) => {
        const since = moves.filter(({ edit }) => edit > sent);
        const isEdited = (field: string) => (edits.last.get(field) ?? 0) > sent;
        const kept = placeItems(patch.items ?? {}, isEdited);
        const follow = <T>(entries: Record<string, T> = {}) => {
            const applied = Object.entries(entries).filter(([path]) => !kept.has(path.split('.')[0]));
            return since.reduce((moved, { list, from }) => movedPaths(moved, list, from), Object.fromEntries(applied));
        };
        const fields = fieldsOf();
        for (const [path, value] of Object.entries(follow(patch.state))) {
            if (!isEdited(path.split('.')[0])) values = withStateValue(fields, values, path, value) ?? values;
        }
        patches = mergePatches(patches, follow(patch.fields));
        emit();
    };

    // Puts the items of each list where the server says, the outer lists first, whose paths name the others. Answers the
    // fields whose lists the user edited since.
    const placeItems = (items: NonNullable<FormStatePatch['items']>, isEdited: (field: string) => boolean) => {
        const { operation, t } = options;
        const kept = new Set<string>();
        const said: string[] = [];
        const depth = (path: string) => path.split('.').length;
        for (const list of Object.keys(items).sort((a, b) => depth(a) - depth(b))) {
            const field = list.split('.')[0];
            const from = items[list];
            const placed = isEdited(field) ? undefined : withItemsFrom(fieldsOf(), values, list, from, operation);
            if (!placed) {
                kept.add(field);
                continue;
            }
            const added = from.filter((place) => place === null).length;
            const removed = itemsAt(list) + added - from.length;
            followItems(
                list,
                from.map((place) => place ?? -1),
            );
            values = placed.values;
            if (added > 0) said.push(t('forms.fields.repeater.items_added', { count: added, label: placed.label }));
            if (removed > 0) {
                said.push(t('forms.fields.repeater.items_removed', { count: removed, label: placed.label }));
            }
        }
        // The focus stays where the user works, so a screen reader hears of the items (WCAG 2.2 SC 4.1.3).
        announce(said.join('. '));
        return kept;
    };

    const itemsAt = (list: string) => {
        const items = valueAt(values, list);
        return Array.isArray(items) ? items.length : 0;
    };

    const tellRefusal = (refusal: unknown) =>
        options.notify({ status: 'danger', title: errorMessage(refusal) ?? options.t('errors.error') });

    // The renderer tells of the network's failures itself.
    const tellFailure = (failure: unknown) => {
        if (isUnauthenticated(failure)) endSession(failure);
        else if (failure instanceof HttpResponseError) tellRefusal(failure);
    };

    const sendChange = () => {
        const { live } = options;
        if (!live) changed = [];
        const name = changed.find((field) => asking === 0 || field === asked);
        if (!live || name === undefined) return;
        changed = changed.filter((field) => field !== name);
        asked = name;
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
                if (request !== latest) return;
                tellFailure(failure);
                unanswered = [...unanswered, name];
                if (!resubmit) return;
                // The save that waited would send the values that the answer replaces.
                last = resubmit;
                resubmit = null;
                autosaved = null;
                failedSave = navigator.onLine ? 'refused' : 'offline';
                publish();
            })
            .finally(() => {
                asking--;
                pump();
            });
    };

    const queueChange = (name: string) => {
        unanswered = unanswered.filter((field) => field !== name);
        changed = [...changed.filter((field) => field !== name), name];
    };

    const flush = (name?: string) => {
        const next = waiting;
        if (!next || (name !== undefined && next.name !== name)) return false;
        clearTimeout(next.timer);
        waiting = null;
        queueChange(next.name);
        pump();
        return true;
    };

    const updateState = (name: string, wait?: number) => {
        if (!options.live) return;
        const isWaiting = waiting?.name === name;
        if (isWaiting || wait !== undefined) clearTimeout(waiting?.timer);
        if (wait === undefined) {
            if (isWaiting) waiting = null;
            queueChange(name);
        } else {
            if (waiting && !isWaiting) queueChange(waiting.name);
            waiting = { name, timer: Number.isFinite(wait) ? setTimeout(() => flush(), wait) : undefined };
        }
        pump();
    };

    const flushState = (name: string) => void flush(name);

    const moveItems: FormStore['moveItems'] = (list, from, write) => {
        followItems(list, from);
        isMoving = true;
        try {
            write();
        } finally {
            isMoving = false;
        }
        emit();
    };

    // What the form holds by an item's path goes where the item does, or goes with it.
    const followItems = (list: string, from: number[]) => {
        const follow = <T>(entries: Record<string, T>) => movedPaths(entries, list, from);
        const followNames = (names: string[]) =>
            Object.keys(follow(Object.fromEntries(names.map((name) => [name, 0]))));
        const keys = keysOf({ values: { [list]: valueAt(values, list) as FormDataConvertible }, itemKeys }, list);
        itemKeys = { ...follow(itemKeys), [list]: from.map((place) => keys[place] ?? `item-${++addedItems}`) };
        patches = follow(patches);
        suggestions = follow(suggestions);
        suggestedOver = follow(suggestedOver);
        changed = followNames(changed);
        unanswered = followNames(unanswered);
        if (waiting) {
            const [name] = followNames([waiting.name]);
            if (name === undefined) clearTimeout(waiting.timer);
            waiting = name === undefined ? null : { ...waiting, name };
        }
        // With no request in flight, no answer reads the moves before this one.
        const idle = changed.length === 0 && asking === 0 && !runningAction && !validating && saving === null;
        moves = [...(idle ? [] : moves), { edit: ++edits.count, list, from }];
        changeErrors(follow);
        const before = Object.values(uploads).flat();
        uploads = follow(uploads);
        const kept = new Set(Object.values(uploads).flat());
        for (const upload of before) if (!kept.has(upload)) upload.controller.abort();
    };

    const setValue = (name: string, given: FormDataConvertible) => writeValue(name, given, locale);

    const writeValue = (name: string, given: FormDataConvertible, shown: string | null) => {
        const fields = fieldsOf();
        const field = fields.find((candidate) => candidate.name === name);
        // A translatable field takes a text in the locale that it shows, and a map of locales, as a suggestion's, whole.
        const written = field && isTranslatable(field) && !isObject(given) ? shown : null;
        const value = written === null ? given : withLocaleValue(values[name], written, given);
        following.delete(name);
        const derived = derivedValues(fields, following, name, { ...values, [name]: value });
        const edit = ++edits.count;
        for (const edited of [name, ...Object.keys(derived)]) edits.last.set(edited, edit);
        const before = values;
        values = { ...values, ...derived, [name]: value };
        // Precognition asks again only about a value that differs from the last it sent, so a field that it validates as
        // the user leaves it keeps its error until the answer.
        const isAsked = !!field && validatesOnBlur(field, options.operation) && validatesFields();
        const isCorrected = (other: FormField) =>
            !(other === field && isAsked) && !sameJson(before[other.name], values[other.name]);
        changeErrors((all) =>
            fields.reduce(
                (kept, other) =>
                    hasError(kept, other.name) && isCorrected(other)
                        ? errorsAfterChange(kept, other, other.name, other === field ? written : null)
                        : kept,
                all,
            ),
        );
        emit();
    };

    const setLocale = (next: string) => {
        if (next === locale || !options.locales?.available.some(({ code }) => code === next)) return;
        if (next === secondLocale) secondLocale = locale;
        locale = next;
        emit();
    };

    const setSecondLocale = (next: string | null) => {
        const others = options.locales?.available.filter(({ code }) => code !== locale) ?? [];
        const chosen = next === null ? undefined : (others.find(({ code }) => code === next) ?? others[0]);
        if (secondLocale === (chosen?.code ?? null)) return;
        secondLocale = chosen?.code ?? null;
        emit();
    };

    const localized = new Map<string, FormStore>();
    const inLocale = (code: string): FormStore => {
        let shown = localized.get(code);
        if (!shown) {
            const at = keepLast((form: FormSnapshot): FormSnapshot => ({ ...form, locale: code }));
            const getAt = () => at(getSnapshot());
            shown = {
                ...store,
                getSnapshot: getAt,
                getField: fieldReader(getAt),
                setValue: (name, value) => writeValue(name, value, code),
                validateField: (name) => validateIn(name, code),
                runAction: (action, modal) => runActionIn(action, code, modal),
                acceptSuggestion: (name) => acceptAt(pathIn(name, code)),
                dismissSuggestion: (name) => dismissAt(pathIn(name, code)),
            };
            localized.set(code, shown);
        }
        return shown;
    };

    // Where a translatable field's error and suggestion are, as `title.vi`.
    const pathIn = (name: string, shown: string | null) => {
        const field = fieldsOf().find((candidate) => candidate.name === name);
        return shown !== null && field && isTranslatable(field) ? `${name}.${shown}` : name;
    };

    const isFieldLocked = (name: string) => {
        const field = fieldsOf().find((candidate) => candidate.name === name);
        const state = displayed().states.get(name);
        return !field || isLocked(field, options.operation) || !!state?.hidden || !!state?.disabled;
    };

    const actionState = (action: FormAction): RecordActionState | undefined => {
        return action.transform
            ? transformState(action.transform, options.operation, isFieldLocked)
            : options.actions?.states[action.name];
    };

    const runAction: FormStore['runAction'] = (action, modal) => runActionIn(action, locale, modal);

    const runActionIn = (action: FormAction, shown: string | null, modal?: FormActionModal) => {
        const { actions, notify, t } = options;
        if (action.transform) {
            const fields = fieldsOf();
            // It reads and writes a translatable field in the locale that shows the action.
            runTransform(action.transform, {
                fields: fields.map((field) =>
                    isTranslatable(field) ? ({ ...field, translatable: false } as FormField) : field,
                ),
                values: shown === null ? values : valuesInLocale(values, translatableNames(fields), shown),
                isLocked: isFieldLocked,
                setValue: (name, value) => writeValue(name, value, shown),
                copied: (done) => notify(copyNotification(t, done)),
            });
            return;
        }
        if (!actions || runningAction) return;
        // The record that a running save lands with would replace the values that the action sets.
        if (isWriting() || processing) {
            if (!modal) return;
            heldRun = () => {
                modal.form.setProcessing(false);
                if (!modal.signal.aborted) runActionIn(action, shown, modal);
            };
            modal.form.setProcessing(true);
            return;
        }
        const state = actions.states[action.name];
        if (!state || state.disabled) return;
        // It runs until its answer has applied, so that a save meanwhile waits for the values it sets.
        const onWaiting = (waiting: boolean) => {
            runningAction = waiting ? action.name : null;
            modal?.form.setProcessing(waiting);
            emit();
        };
        confirmFirst(action, () => sendAction(action, actions, modal), {
            onWaiting,
            signal: modal?.signal ?? askSignal(),
        });
    };

    const sendAction = (action: FormAction, actions: ActionsEndpoint, modal?: FormActionModal) => {
        const sent = edits.count;
        const collected = modal?.form.getSnapshot();
        runningAction = action.name;
        modal?.form.setProcessing(true);
        emit();
        const url = `${actions.url}/${action.name}`;
        const data = {
            action: actions.action,
            key: actions.key,
            state: values,
            ...(collected && { input: collected.submitted }),
        };
        requestJson<FormActionResult>({ method: 'post', url, data })
            .then((result) => {
                applyPatch(result, sent);
                modal?.onDone();
                if (result.notification) options.notify(result.notification);
                if (result.redirect) router.visit(result.redirect);
            })
            .catch((failure: unknown) => {
                if (isConfirmationRequired(failure)) return visitConfirmation(url, data);
                const isOfModal = ([path]: [string, string]) =>
                    collected?.fields.some(({ name }) => path === name || path.startsWith(`${name}.`));
                const errors = Object.entries(fieldErrors(failure) ?? {});
                const own = errors.filter(isOfModal);
                if (!modal || modal.signal.aborted || own.length === 0) return tellFailure(failure);
                modal.form.setErrors(Object.fromEntries(own));
                // The modal has no field for the errors of the page's own.
                const others = errors.filter((error) => !isOfModal(error)).map(([, message]) => message);
                if (others.length > 0) options.notify({ status: 'danger', title: others.join(' ') });
            })
            .finally(() => {
                // The patch has applied, so a save that waited for the action sends the values it set.
                runningAction = null;
                modal?.form.setProcessing(false);
                emit();
            });
    };

    // Whether the save's own `onSuccess` follows: a conflict saves again, or waits for the user, instead.
    const settle = (page: Page, submission: Submission, mine: FormValues, sent: number): boolean => {
        const fields = fieldsOf();
        const conflict = (page.flash as Flash | undefined)?.conflict;
        if (conflict) {
            const merge = mergeConflict({
                fields,
                base,
                mine: values,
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
        // A save that lands back on this form starts it over from the record as saved, whose passwords start empty. What
        // the user changed while the save ran stays, unsaved.
        const landed = (page.props as { record?: ResourceRecord }).record;
        if (landed) {
            const saved = initialValues(fields, landed);
            const { only } = submission;
            const since = moves.filter(({ edit }) => edit > sent);
            const kept = only
                ? keepEdits({ fields, base, mine, latest: values, saved: landed, values: saved, only, moves: since })
                : keepLater({ fields, mine, latest: values, saved, moves: since });
            version = landed.$version;
            recordConflicts = [];
            startFrom(saved, kept);
            emit();
        }
        return true;
    };

    // What the user typed after a create was sent goes on, unsaved, in the edit page that the create opens, as the draft
    // that its form starts from, but for the fields that the page locks.
    const passLater = ({ component, props }: Page, mine: FormValues, sent: number) => {
        const { resource, record } = props as { resource?: Resource; record?: ResourceRecord };
        if (component !== 'Halogen/Resources/Edit' || !resource || !record) return undefined;
        if (options.operation !== 'create' || options.draftKey !== formDraftKey(resource.slug)) return undefined;
        const fields = shownFields(resource.form.components, 'edit');
        const saved = initialValues(fields, record);
        const since = moves.filter(({ edit }) => edit > sent);
        const open = resource.form.locked ? [] : fields.filter((field) => !isLocked(field, 'edit'));
        const later = keepLater({ fields: open, mine, latest: values, saved, moves: since });
        if (sameValues(later, saved)) return undefined;
        return passDraft(formDraftKey(resource.slug, recordKey(resource, record)), fields, later, record.$version);
    };

    // A form in no modal gives up the question as it leaves the page.
    const askSignal = () => options.signal ?? leaving.signal;

    const setProcessing = (next: boolean) => {
        processing = next;
        emit();
    };

    const send = (submission: Submission) => {
        const { method, url, options: visit, wrap, only, button } = submission;
        if (isUploading()) return;
        for (const name of unanswered) queueChange(name);
        // A live change that waits or waits for its answer goes first, as the save sends the values it sets, and so do a
        // validation, whose errors would land over the save's, a form action, and a visit in flight (`isVisiting`).
        if (flush() || changed.length > 0 || asking > 0 || validating || runningAction !== null || isVisiting()) {
            resubmit = submission;
            failedSave = null;
            emit();
            return;
        }
        if (options.runs && !submission.confirmed) {
            const run = () => {
                processing = false;
                send({ ...submission, confirmed: true });
                emit();
            };
            return confirmFirst(options.runs, run, { onWaiting: setProcessing, signal: askSignal() });
        }
        // The save takes every change so far. A later one sets off a delay of its own.
        if (!only) clearTimeout(autosaveTimer);
        last = submission;
        failedSave = null;
        const leaves = navigator.onLine;
        autosaved = submission.isAutosave ? 'saving' : null;
        const mine = values;
        const sent = edits.count;
        saving = sent;
        const all = button ? savedWith(button) : resolved().values;
        const chosen = only ? Object.fromEntries(Object.entries(all).filter(([name]) => only.includes(name))) : all;
        defaultsSet = false;
        let endPass: ((hasShown: boolean) => void) | undefined;
        const callbacks: VisitOptions = {
            ...visit,
            headers: { ...visit?.headers, ...ifMatch(version) },
            onBeforeUpdate: (page) => {
                endPass = passLater(page, mine, sent);
                return visit?.onBeforeUpdate?.(page);
            },
            onStart: (pending) => {
                processing = true;
                keepDraft();
                emit();
                return visit?.onStart?.(pending);
            },
            onSuccess: async (page, details) => {
                endPass?.(true);
                endPass = undefined;
                pressed = null;
                replaceErrors({});
                const settled = settle(page, submission, mine, sent);
                if (settled && failed(page)) failedSave = 'refused';
                autosaved = settled && submission.isAutosave && failedSave === null ? 'saved' : null;
                const result = settled ? await visit?.onSuccess?.(page, details) : undefined;
                if (!defaultsSet) {
                    defaults = mine;
                    emit();
                }
                return result;
            },
            onError: (failure, details) => {
                autosaved = null;
                pressed = button ?? null;
                replaceErrors(failure);
                return visit?.onError?.(failure, details);
            },
            onHttpException: (response) => {
                autosaved = null;
                failedSave = 'refused';
                return visit?.onHttpException?.(response);
            },
            onNetworkError: (error) => {
                autosaved = null;
                failedSave = leaves ? 'unreachable' : 'offline';
                return visit?.onNetworkError?.(error);
            },
            onFinish: (active) => {
                endPass?.(false);
                processing = false;
                saving = null;
                keepDraft();
                emit();
                return visit?.onFinish?.(active);
            },
        };
        router[method](url, (wrap ? wrap(chosen) : chosen) as RequestPayload, callbacks);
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
            onUnauthorized: ({ data }) => endSession(data),
            onForbidden: refused,
            onNotFound: refused,
            onConflict: refused,
            onLocked: refused,
        };
    };

    const validate = (only: string[], onValid: () => void) => {
        if (!options.endpoint) return onValid();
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

    // An action's modal wraps its input under other names than its fields', so its fields wait for the run.
    const validatesFields = () => !!options.endpoint && !options.endpoint.wrap;

    // Precognition holds its requests back as the user moves on, and sends a value only once it changed since the
    // server last saw it.
    const validateField = (name: string) => validateIn(name, locale);

    const validateIn = (name: string, shown: string | null) => {
        if (!validatesFields()) return;
        const value = resolved().values[name];
        // A translatable field asks about the locale that the user types in alone, whose errors the save names
        // `summary.vi`, so that a locale that they haven't reached yet shows none.
        const path = pathIn(name, shown);
        precognition().validate(path, path === name ? value : inLocaleOf(value, shown!), refusals());
    };

    const submit: FormStore['submit'] = (method, url, visit, wrap) => {
        if (autosaved) {
            autosaved = null;
            emit();
        }
        send({ method, url, options: visit, wrap });
    };

    const saveWith: FormStore['saveWith'] = (button, visit) => {
        const { endpoint } = options;
        if (!endpoint) return;
        autosaved = null;
        send({
            method: endpoint.method,
            url: withParameter(endpoint.url, `_button=${encodeURIComponent(button.name)}`),
            options: visit ?? endpoint.options,
            wrap: endpoint.wrap,
            button,
        });
    };

    const retry = () => {
        if (failedSave !== null && last) send(last);
    };

    // The server may have run a save whose answer was lost, and only an edit's version tells it from its repeat.
    const resume = () => {
        const isRepeatable = options.operation === 'edit' && version !== undefined;
        if (failedSave === 'offline' || (failedSave === 'unreachable' && isRepeatable)) retry();
    };

    const saveAlone = (only: string[]) => {
        const { endpoint, operation } = options;
        if (!endpoint || operation !== 'edit') return;
        send({ method: 'patch', url: withParameter(endpoint.url, '_section=1'), options: endpoint.options, only });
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
        // An excepted field's change goes with another's, and never on its own, whatever set the delay off.
        const isUnsaved = Object.keys(values).some(
            (name) => !autosave.except?.has(name) && !sameJson(values[name], defaults[name]),
        );
        if (isUploading() || conflicts.length > 0 || !isUnsaved) return;
        send({
            method: 'patch',
            url: withParameter(endpoint.url, '_autosave=1'),
            isAutosave: true,
            options: { ...endpoint.options, preserveScroll: true, onNetworkError: () => false },
        });
    };

    const isUploading = () => tracked > 0 || Object.values(uploads).some((files) => files.some(({ error }) => !error));

    const placeOf = (key: number) =>
        Object.keys(uploads).find((path) => uploads[path].some((file) => file.key === key));

    const holdUpload = (path: string, { name, controller }: Pick<PendingUpload, 'name' | 'controller'>): HeldUpload => {
        const key = ++uploadKeys;
        uploads = { ...uploads, [path]: [...(uploads[path] ?? []), { key, name, progress: 0, controller }] };
        emit();
        return {
            update: (change) => {
                const at = placeOf(key);
                if (at === undefined) return;
                const files = uploads[at].map((file) => (file.key === key ? { ...file, ...change } : file));
                uploads = { ...uploads, [at]: files };
                emit();
            },
            finish: (change) => {
                const at = placeOf(key);
                if (at === undefined) return;
                removeUpload(at, key);
                changeFieldAt(store, at, change(valueAt(values, at)));
                emit();
            },
        };
    };

    const removeUpload = (path: string, key: number) => {
        uploads = { ...uploads, [path]: uploads[path].filter((file) => file.key !== key) };
    };

    const dropUpload = (key: number) => {
        const at = placeOf(key);
        if (at === undefined) return;
        uploads[at].find((file) => file.key === key)?.controller.abort();
        removeUpload(at, key);
        emit();
    };

    const trackUpload = () => {
        tracked++;
        emit();
        let ended = false;
        return () => {
            if (ended) return;
            ended = true;
            tracked--;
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

    const mergeRecord = (record: ResourceRecord, snapshot: FormValues) => {
        if (!options.endpoint || options.operation !== 'edit') return;
        const merge = mergeSaved({
            fields: fieldsOf(),
            base,
            snapshot,
            latest: values,
            theirs: record,
        });
        const next = record.$version;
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

    // Only a field that the user may fill now takes a suggestion: the server checked it, and the form may have changed.
    const suggest = (offered: EditSuggestion[]) => {
        const shown = new Map(fieldsOf().map((field) => [field.name, field]));
        const next = { ...suggestions };
        const over = { ...suggestedOver };
        for (const { field, label, value } of offered) {
            const name = field.split('.')[0];
            const component = shown.get(name);
            if (!component || isFieldLocked(name)) continue;
            // A translatable field's suggestion is for the locale that the form shows as it comes.
            const path = field === name ? pathIn(name, locale) : field;
            next[path] = { value: value as FormDataConvertible, label };
            over[path] = valueAt(values, path);
        }
        suggestions = next;
        suggestedOver = over;
        emit();
    };

    const forgetSuggestions = (paths: string[]) => {
        const kept = (all: Record<string, unknown>) =>
            Object.fromEntries(Object.entries(all).filter(([path]) => !paths.includes(path)));
        suggestions = kept(suggestions) as Record<string, FieldSuggestion>;
        suggestedOver = kept(suggestedOver);
    };

    const acceptSuggestion = (name: string) => acceptAt(pathIn(name, locale));

    const acceptAt = (path: string) => {
        const suggestion = suggestions[path];
        if (!suggestion) return;
        forgetSuggestions([path]);
        changeFieldAt(store, path, suggestion.value);
        emit();
    };

    const dismissSuggestion = (name: string) => dismissAt(pathIn(name, locale));

    const dismissAt = (path: string) => {
        forgetSuggestions([path]);
        emit();
    };

    const acceptSuggestions = () => {
        const taken = takenSuggestions({ over: suggestedOver, latest: values });
        const all = suggestions;
        forgetSuggestions(Object.keys(all));
        for (const path of taken) changeFieldAt(store, path, all[path].value);
        emit();
    };

    const dismissSuggestions = () => {
        forgetSuggestions(Object.keys(suggestions));
        emit();
    };

    const readSnapshot = (): FormSnapshot => {
        const { components, operation, record, entryStatesOn, endpoint, t } = options;
        const { states, unsettled, values: submitted } = displayed();
        return {
            components: drawn(components, entryStatesOn, ...Object.keys(record?.$html ?? {})),
            operation,
            record,
            siblings: [],
            around: null,
            fields: fieldsOf(),
            values,
            states,
            patches,
            submitted,
            // A field whose conditions never settle is left out of what the form submits, as the server rejects it.
            errors:
                unsettled.length === 0 && !pageErrors
                    ? errors
                    : {
                          ...Object.fromEntries(unsettled.map((name) => [name, t('forms.unsettled')])),
                          ...pageErrors,
                          ...errors,
                      },
            isDirty: !sameValues(values, defaults),
            isEditing: !!endpoint && operation === 'edit',
            processing,
            uploads,
            itemKeys,
            uploading: isUploading(),
            validating,
            autosave: autosaved,
            failure: failedSave,
            saveButtons: offered(),
            conflicts,
            recordConflicts,
            suggestions,
            runningAction,
            locales: options.locales,
            locale,
            secondLocale,
        };
    };

    let snapshot: { revision: number; form: FormSnapshot } | undefined;
    const getSnapshot = () => {
        if (snapshot?.revision !== revision) snapshot = { revision, form: readSnapshot() };
        return snapshot.form;
    };

    const subscribe = (listener: () => void) => {
        listeners.add(listener);
        if (listeners.size === 1) {
            if (leaving.signal.aborted) leaving = new AbortController();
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
            leaving.abort();
            clearTimeout(waiting?.timer);
            waiting = null;
            heldRun = null;
            clearTimeout(draftTimer);
            draftTimer = undefined;
            clearTimeout(autosaveTimer);
        };
    };

    const setOptions = (next: FormSessionOptions) => {
        const shows = ({
            components,
            operation,
            record,
            entryStatesOn,
            errors,
            endpoint,
            actions,
            saveButtons,
            locales,
            t,
        }: FormSessionOptions) => [
            components,
            operation,
            record,
            entryStatesOn,
            errors,
            !!endpoint,
            actions?.states,
            saveButtons,
            locales,
            t,
        ];
        const isShown = !sameItems(shows(options), shows(next));
        if (!sameJson(options.errors, next.errors)) pageErrors = next.errors;
        options = next;
        // A reload that no longer offers the locale shown starts again from the one that the page opens in.
        if (locale === null || !next.locales?.available.some(({ code }) => code === locale)) {
            locale = startingLocale(next.locales, next.address ?? '');
        }
        if (secondLocale === locale || !next.locales?.available.some(({ code }) => code === secondLocale)) {
            secondLocale = null;
        }
        if (isShown) publish();
    };

    const store: FormStore = {
        subscribe,
        getSnapshot,
        getField: fieldReader(getSnapshot),
        ...nestedForms(
            () => store,
            () => options,
        ),
        setValue,
        setLocale,
        setSecondLocale,
        inLocale,
        setErrors: replaceErrors,
        clearErrors,
        submit,
        saveWith,
        retry,
        resume,
        saveAlone,
        updateState,
        flushState,
        moveItems,
        validate,
        validateField,
        holdUpload,
        dropUpload,
        trackUpload,
        actionState,
        runAction,
        setProcessing,
        resolveConflicts,
        dismissConflicts,
        mergeRecord,
        resolveRecordConflicts,
        suggest,
        acceptSuggestion,
        dismissSuggestion,
        acceptSuggestions,
        dismissSuggestions,
    };
    return { ...store, setOptions };
}

// The draft's values, as if the user had typed them: a field that follows the one it derives from takes its derived
// value, unless the draft holds a value of its own.
function drafted(fields: FormField[], initial: FormValues, draft: FormValues, operation: Operation): FormValues {
    const following = followers(fields, initial, operation);
    return Object.keys(draft).reduce(
        (values, name) => ({ ...values, ...derivedValues(fields, following, name, values), ...draft }),
        { ...initial, ...draft },
    );
}

export function collaborativeFields(components: Component[]): string[] {
    return shownFields(components, 'edit').flatMap((field) =>
        isBuiltin(field) && field.component === 'RichEditor' && field.collaborative ? [field.name] : [],
    );
}
