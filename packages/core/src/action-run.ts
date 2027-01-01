/** @module @internal */

// `@halogenhq/core/action-run`: how the actions of a page run, which a renderer's triggers and modals bind to.
import { router, type FormDataConvertible, type OptimisticCallback } from '@inertiajs/core';
import { finalFocus, NOWHERE, originOf, restoreFocus } from './action-focus';
import type { ActionLink } from './action-link';
import { resourceCacheTag } from './cache-tags';
import { shownFields } from './components';
import type {
    Action,
    ActionItem,
    ActionModal,
    BulkSelection,
    Component,
    Notification,
    OptionLabels,
    RecordActionState,
    RecordVersion,
    ActionGroup,
} from './contract.gen';
import { errorToasts, keepPageOnRefusal } from './errors';
import type { FormStore } from './form-store';
import type { Translator } from './i18n';
import { resetFailedParts } from './part-load-error';
import { confirmFirst, type ConfirmedAction } from './password-confirmation';
import { afterVisits, failed, ifMatch, isVisiting } from './writes';

export { type ActionModalOptions, type LoadedModal, createActionModal } from './action-modal';

// How a run goes beyond its action and endpoint.
export type RunOptions = {
    // The records of a bulk action, which the run posts beside the modal's input.
    selection?: BulkSelection;
    // The route key of the record that a record action runs on, whose modal reads it and uploads for it.
    key?: string;
    // The modal's heading, description and submit label where the page words them, such as for a built-in delete.
    heading?: string;
    description?: string;
    submit?: string;
    // The records that the confirmation asks the user to count before it runs, as a permanent delete of every matching
    // record does.
    countToType?: number;
    // The title of the record the action runs on, which a modal without a heading of its own names.
    record?: string;
    // The record's version as the page showed it, which the run sends back where the action's state has one.
    version?: RecordVersion;
    // What the page shows at once as an optimistic action runs, such as the record's row with the action's outcome.
    optimistic?: OptimisticCallback;
    // What the run posts beside the modal's input, such as the selected records an action reads.
    input?: Record<string, FormDataConvertible>;
    // Runs once the action has run without failing.
    onSuccess?: () => void;
    // The page props that the page the run comes back to reloads, such as a relation manager's table alone.
    only?: string[];
    // The page's form, on whose state a form action runs with the modal's input, rather than at the modal's URL.
    form?: FormStore;
    // Whether the modal shows only once the page has authorized the action on its record, as it does for a deep link: a
    // refusal shows as a toast, and no modal.
    authorize?: boolean;
};

// What every run of a page shares.
type Runs = {
    // The resource, or the page, whose actions run, which a run invalidates the cached pages of.
    slug: string;
    t: Translator;
    // Shows the refusal of an optimistic run, whose page stays, and the errors of a run without a form. The server's own
    // toasts come with the page.
    notify: (notification: Notification) => void;
};

export type ActionRunOptions = Runs & {
    // The resource's URL, or a relation manager's, which a record's action runs under.
    resourceUrl: string;
    // The record actions that the page's address may name.
    deepLinks?: ActionItem[];
    // What each run takes where its own options set nothing, such as a table widget's, whose runs reload its prop.
    defaults?: RunOptions;
    // As the modal of `action` opens, so that its code loads beside it.
    onOpen?: (action: Action) => void;
};

type OpenedAction = { action: Action; url: string; options: RunOptions };

type ActionRunSnapshot = {
    // The action whose modal the user opened, which stays as the modal closes.
    opened: OpenedAction | null;
    // Which opening it is. A renderer draws each modal anew, so that nothing of the last one stays, such as the failure
    // of its code to load.
    opening: number;
    open: boolean;
    // The endpoint of the action that is running without a modal, whose trigger spins.
    running: string | null;
};

type ActionRun = {
    subscribe: (listener: () => void) => () => void;
    // The same object until something changes.
    getSnapshot: () => ActionRunSnapshot;
    // A renderer sets them after each of its renders.
    setOptions: (options: ActionRunOptions) => void;
    // Runs `action` at its endpoint `url`, or opens its modal first when it has one (see `opensModal`), from the
    // `trigger` that the focus returns to. An action that shows its page in a modal, such as `ViewAction`, opens the
    // page at `url` there.
    run: (action: Action, url: string, trigger: HTMLElement | null, options?: RunOptions) => void;
    // Opens the modal of the record action that the page's address names, as a link in a notification asks, once the
    // page has authorized it. Answers whether the action is one of `deepLinks`.
    openLink: (link: ActionLink) => boolean;
    setOpen: (open: boolean) => void;
    // Where the focus goes as the modal closes: its trigger, or the first control of the trigger's row or card, or of
    // the one that took its place, once the run has taken the trigger away, or else the list's caption.
    finalFocus: () => HTMLElement | null;
    // Once the modal has closed, takes back the focus that the page dropped as the run took the trigger away.
    restoreFocus: () => void;
};

// Runs the actions of a page's records and holds the one modal that they open, which lives with the page rather than
// with its trigger: the run renders the record again, which may take the trigger away.
export function createActionRun(initial: ActionRunOptions): ActionRun {
    const listeners = new Set<() => void>();
    let options = initial;
    let snapshot: ActionRunSnapshot = { opened: null, opening: 0, open: false, running: null };
    let origin = NOWHERE;

    const show = (changes: Partial<ActionRunSnapshot>) => {
        snapshot = { ...snapshot, ...changes };
        listeners.forEach((listener) => listener());
    };
    const openModal = (opened: OpenedAction) => {
        resetFailedParts();
        options.onOpen?.(opened.action);
        show({ opened, opening: snapshot.opening + 1, open: true });
    };

    return {
        subscribe: (listener) => {
            listeners.add(listener);
            return () => listeners.delete(listener);
        },
        getSnapshot: () => snapshot,
        setOptions: (next) => {
            options = next;
        },
        run: (action, url, trigger, given) => {
            const all = { ...options.defaults, ...given };
            if (opensModal(action)) {
                origin = originOf(trigger);
                return openModal({ action, url, options: all });
            }
            postRun(action, url, options, all, {
                onProcessing: (running) => show({ running: running ? url : null }),
                onLocation: all.onSuccess,
            });
        },
        openLink: ({ action: name, record: key, version }) => {
            const linked = actionsOf(options.deepLinks ?? []).find((action) => action.name === name);
            if (!linked || key === null || linked.resourceAction || opensPage(linked)) return false;
            const url = `${options.resourceUrl}/${encodeURIComponent(key)}/actions/${encodeURIComponent(name)}`;
            origin = NOWHERE;
            openModal({ action: linkedAction(linked), url, options: { authorize: true, key, version } });
            return true;
        },
        setOpen: (open) => show({ open }),
        finalFocus: () => finalFocus(origin),
        restoreFocus: () => restoreFocus(origin),
    };
}

type RunCallbacks = {
    // An optimistic run only waits for the user to confirm it's them.
    onProcessing?: (processing: boolean) => void;
    // As the run goes out, which is when the modal of an optimistic one closes.
    onSend?: () => void;
    // As the run sends the browser to another address, such as a download's file, which it saves while the page stays.
    // A modal listens for that itself.
    onLocation?: () => void;
    // The modal's that runs it (`LoadedModal`).
    signal?: AbortSignal;
};

// Posts a run of the `action` at `url`, after the write or the visit in flight, which it would interrupt.
//
// The page shows the outcome of an optimistic run at once (`options.optimistic`), so that nothing waits for it: no
// spinner, and a modal that closed as the run started. One that the server refuses, such as a run that the policy
// denies since the page loaded, leaves the page where it is rather than showing the error page: Inertia puts the row
// back as it restores an optimistic visit, and the refusal shows as a toast.
//
// An action that requires it asks the user to confirm it's them first (`confirmFirst`).
export function postRun(
    action: ConfirmedAction,
    url: string,
    { slug, t, notify }: Runs,
    options: RunOptions,
    { onProcessing = () => {}, onSend, onLocation, signal }: RunCallbacks = {},
) {
    const { selection, version, input = {}, only, optimistic, onSuccess } = options;
    const post = () => {
        const stop = router.on('location', ({ detail }) => {
            if (!detail.versionChange) onLocation?.();
        });
        router.post(url, runBody(selection, input), {
            headers: ifMatch(version),
            ...(only && { only }),
            ...(optimistic && { optimistic, onHttpException: keepPageOnRefusal(t, notify) }),
            onFinish: () => {
                stop();
                if (!optimistic) onProcessing(false);
            },
            preserveScroll: true,
            invalidateCacheTags: resourceCacheTag(slug),
            onSuccess: (page) => !failed(page) && onSuccess?.(),
            onError: (errors) => {
                for (const notification of errorToasts(errors, t)) notify(notification);
            },
        });
    };
    let waited = false;
    const onWaiting = (waiting: boolean) => {
        waited = waiting;
        onProcessing(waiting);
    };
    const send = () => {
        onSend?.();
        if (!optimistic) onProcessing(true);
        else if (waited) onProcessing(false);
        if (optimistic || isVisiting()) void afterVisits().then(post);
        else post();
    };
    confirmFirst(action, send, { onWaiting, signal });
}

// The JSON that a run posts: a record action's input, or a bulk action's selection with its input (`BulkActionRun`).
export function runBody<T>(selection: BulkSelection | undefined, input: T) {
    return selection ? { ...selection, input } : input;
}

// An action that shows its page in a modal opens the page's URL; any other runs at its endpoint, the record's or, for
// one that runs on no record, the resource's.
export function actionUrl(
    action: Action,
    states: Record<string, RecordActionState>,
    recordUrl: string,
    resourceUrl?: string,
): string {
    return (
        (action.inModal && states[action.name]?.url) ||
        `${action.resourceAction && resourceUrl ? resourceUrl : recordUrl}/actions/${encodeURIComponent(action.name)}`
    );
}

// Those of `items`, with the groups' own.
export function actionsOf(items: ActionItem[]): Action[] {
    return items.flatMap((item) => ('group' in item ? actionsOf(item.group) : [item]));
}

// Whether the modal of `action` has a form or content, rather than a question alone.
export function hasForm(action: Action): boolean {
    return Boolean(action.schema?.length || action.modalContent || action.extraFooterActions?.length);
}

// Whether `action` opens a modal before it runs: it asks for confirmation, or its modal has fields, content, footer
// actions or anything else that it shows of the record. An action that shows its page in a modal opens that instead.
export function opensModal(action: Action): boolean {
    return Boolean(action.inModal || action.requiresConfirmation || hasForm(action) || action.recordModal);
}

// `action` as an address names it: a link runs nothing, so an action without a modal asks for confirmation.
export function linkedAction(action: Action): Action {
    return opensModal(action) ? action : { ...action, requiresConfirmation: true };
}

// The built-in Edit and View lead to the record's pages, and an action may show one in a modal.
function opensPage(action: Action): boolean {
    return action.inModal === true || action.name === 'edit' || action.name === 'view';
}

// From the actions it holds, which keep their names wherever the section moves.
export function sectionKey(section: ActionGroup) {
    return actionsOf(section.group)
        .map((action) => action.name)
        .join(' ');
}

// What a modal's form starts with: the values of `fill`, and each other field's default.
export function filledValues(components: Component[], fill: Record<string, unknown>): Record<string, unknown> {
    return Object.fromEntries(
        shownFields(components, 'create').map((field) => [
            field.name,
            field.name in fill ? fill[field.name] : field.default,
        ]),
    );
}

// The labels of the choices among those values: the modal's for what its `fill` holds, and the action's for a default.
export function startingLabels(action: Action, modal?: ActionModal): OptionLabels {
    const filled = modal?.fill ?? {};
    const defaults = Object.entries(action.optionLabels ?? {}).filter(([path]) => !(path.split('.', 1)[0] in filled));
    return { ...Object.fromEntries(defaults), ...modal?.optionLabels };
}
