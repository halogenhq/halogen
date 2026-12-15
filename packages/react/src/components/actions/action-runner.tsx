import {
    afterRequests,
    failed,
    isRequesting,
    refusedWriteToasts,
    resourceCacheTag,
    type Action,
    type ActionItem,
    type BulkSelection,
    type Translator,
} from '@halogenhq/core';
import type { FormDataConvertible, OptimisticCallback } from '@inertiajs/core';
import { router } from '@inertiajs/react';
import { lazy, useEffect, useState, type ReactNode } from 'react';
import { Suspense } from '@/components/suspense';
import { actionsOf } from '@/components/actions/action-group-menu';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';

// Loaded when a modal first opens, since it brings the form renderer and its fields, which a list doesn't show.
const ActionModal = lazy(() =>
    import('@/components/actions/action-modal').then((module) => ({ default: module.ActionModal })),
);
const ViewModal = lazy(() =>
    import('@/components/actions/view-modal').then((module) => ({ default: module.ViewModal })),
);

/** Who owns the actions whose modals' file fields upload: a resource, by its slug, or a schema page, by its path. */
export type UploadOwner = { resource: string } | { page: string };

/** How a run goes beyond its action and endpoint. */
export type RunOptions = {
    /** The records of a bulk action, which the run posts beside the modal's input. */
    selection?: BulkSelection;
    /** The route key of the record that a record action runs on, whose modal reads it and uploads for it. */
    key?: string;
    /** The modal's heading, description and submit label where the page words them, such as for a built-in delete. */
    heading?: string;
    description?: string;
    submit?: string;
    /** The title of the record the action runs on, which a modal without a heading of its own names. */
    record?: string;
    /** The record's version as the page showed it, which the run of an action that requires one sends back. */
    version?: number | string;
    /** What the page shows at once as an optimistic action runs, such as the record's row with the action's outcome. */
    optimistic?: OptimisticCallback;
    /** What the run posts beside the modal's input, such as the selected records an action reads. */
    input?: Record<string, FormDataConvertible>;
    /** Runs once the action has run without failing. */
    onSuccess?: () => void;
    /** The page props that the page the run comes back to reloads, such as a relation manager's table alone. */
    only?: string[];
    /**
     * Whether the modal shows only once the page has authorized the action on its record, as it does for a deep link:
     * a refusal shows as a toast, and no modal.
     */
    authorize?: boolean;
    // Where the modal's selects search in place of the runner's `resourceUrl`, as a relation manager's Attach and
    // Associate search the records to link under their own URL.
    optionsUrl?: string;
};

/** Runs the actions of a page's records, and holds the one modal that they open. */
export type ActionRunner = {
    /**
     * Runs `action` at its endpoint `url`, or opens its modal first when it has one (see `opensModal`), from the
     * `trigger` that the focus returns to. An action that shows its page in a modal, such as `ViewAction`, opens
     * the page at `url` there.
     */
    run: (action: Action, url: string, trigger: HTMLElement | null, options?: RunOptions) => void;
    /** The endpoint of the action that is running without a modal, whose trigger spins. */
    running: string | null;
    /** The modal of the action that the user opened, which the page renders once. */
    modal: ReactNode;
};

type Opened = {
    action: Action;
    url: string;
    trigger: HTMLElement | null;
    /** The trigger's row, and its place among the table's rows, which a delete takes away. */
    scope: HTMLElement | null;
    index: number;
    options: RunOptions;
};

type RunnerOptions = {
    /** The resource, or the page, whose actions run, which a run invalidates the cached pages of. */
    slug: string;
    /**
     * The resource's URL, or a relation manager's, under which the modals read their records (`action-modal`) and their
     * relationship selects search.
     */
    resourceUrl: string;
    /** The record actions that the page's address may name. */
    deepLinks?: ActionItem[];
    /** Who owns the actions, for whom their modals' file fields upload; without it they upload nothing. */
    uploads?: UploadOwner;
    /** What each run takes where its own options set nothing, such as a table widget's, whose runs reload its prop. */
    defaults?: RunOptions;
};

/**
 * The runner of the actions of the resource or the page `slug`. A run invalidates its cached pages, and the server's
 * toast tells how it went.
 *
 * A page whose address names one of its record actions `deepLinks` and a record, as `?action=publish&record=12` does,
 * opens that action's modal on the record once the page has authorized it, as a link in a notification asks. An action
 * without a modal never runs from an address. The page's address drops the two, so that the modal opens once.
 *
 * The modal lives with the page rather than with its trigger: the run re-renders the record, which may remount the
 * trigger's cell or take the trigger away. The focus then goes to the first control of the trigger's row, or of the
 * row that took the place of a deleted one, or else to the table's caption.
 */
export function useActionRunner({ slug, resourceUrl, deepLinks, uploads, defaults }: RunnerOptions): ActionRunner {
    const t = useTranslator();
    const [opened, setOpened] = useState<Opened | null>(null);
    const [open, setOpen] = useState(false);
    const [running, setRunning] = useState<string | null>(null);

    useEffect(() => {
        if (!deepLinks) return;
        const url = new URL(window.location.href);
        const [name, key] = [url.searchParams.get('action'), url.searchParams.get('record')];
        if (name === null || key === null) return;
        url.searchParams.delete('action');
        url.searchParams.delete('record');
        router.replace({ url: url.pathname + url.search + url.hash, preserveState: true, preserveScroll: true });
        const action = actionsOf(deepLinks).find((action) => action.name === name);
        if (!action || action.inModal || !opensModal(action)) return;
        const endpoint = `${resourceUrl}/${encodeURIComponent(key)}/actions/${encodeURIComponent(action.name)}`;
        setOpened({ action, url: endpoint, trigger: null, scope: null, index: -1, options: { authorize: true, key } });
        setOpen(true);
    }, []);

    // The props of either modal: the URL it opens or runs, and where the focus goes once it closes.
    const shared = (opened: Opened) => ({
        url: opened.url,
        open,
        onOpenChange: setOpen,
        // A menu item that opened the modal is gone by then, so the focus returns to the menu's trigger.
        finalFocus: () => (opened.trigger?.isConnected ? opened.trigger : nearest(opened)),
        onClosed: () => {
            const target = nearest(opened);
            if (target && document.activeElement === document.body) target.focus();
        },
    });

    const run: ActionRunner['run'] = (action, url, trigger, given = {}) => {
        const options = { ...defaults, ...given };
        if (opensModal(action)) {
            const scope = trigger?.closest<HTMLElement>('tr[data-record-row]') ?? null;
            const rows = scope?.closest('table')?.querySelectorAll('tr[data-record-row]');
            const index = rows ? Array.prototype.indexOf.call(rows, scope) : -1;
            setOpened({ action, url, trigger, scope, index, options });
            setOpen(true);
            return;
        }
        if (options.optimistic) return runOptimistic(url, slug, options, t);
        void runAction(url, slug, options, (processing) => setRunning(processing ? url : null));
    };

    const modal = opened && (
        <Suspense>
            {opened.action.inModal ? (
                <ViewModal {...shared(opened)} resourceUrl={resourceUrl} recordKey={opened.options.key ?? ''} />
            ) : (
                <ActionModal
                    action={opened.action}
                    name={opened.action.name}
                    resourceUrl={resourceUrl}
                    slug={slug}
                    uploads={uploads}
                    options={opened.options}
                    {...shared(opened)}
                />
            )}
        </Suspense>
    );
    return { run, running, modal };
}

/**
 * Whether `action` opens a modal before it runs: it asks for confirmation, or its modal has fields, content, footer
 * actions or anything else that it shows of the record. An action that shows its page in a modal opens that instead.
 */
function opensModal(action: Action) {
    return Boolean(
        action.inModal ||
        action.requiresConfirmation ||
        action.schema?.length ||
        action.modalContent ||
        action.extraFooterActions?.length ||
        action.recordModal,
    );
}

/** A direct or confirmed action waits for outstanding requests so they cannot take the redirect's toast. */
export async function runAction(
    url: string,
    slug: string,
    options: RunOptions,
    setProcessing: (busy: boolean) => void,
) {
    setProcessing(true);
    if (isRequesting()) await afterRequests();
    router.post(runUrl(url, options.version), body(options.selection, options.input ?? {}), {
        ...(options.only && { only: options.only }),
        preserveScroll: true,
        invalidateCacheTags: resourceCacheTag(slug),
        onFinish: () => setProcessing(false),
        onSuccess: (page) => !failed(page) && options.onSuccess?.(),
    });
}

/**
 * Runs an optimistic action at `url`, whose outcome the page shows at once (`options.optimistic`), so that nothing waits
 * for it: no spinner, and a modal that closed as the run started. The run waits for the requests in flight, as every
 * write does (see `isRequesting`). A run that the server refuses, such as one that the policy denies since the page
 * loaded, leaves the page where it is rather than showing the error page: Inertia puts the row back as it restores an
 * optimistic visit, and the refusal shows as a toast. One that goes through lands with the record as saved.
 */
export function runOptimistic(url: string, slug: string, options: RunOptions, t: Translator) {
    void afterRequests().then(() =>
        router.post(runUrl(url, options.version), body(options.selection, options.input ?? {}), {
            ...(options.only && { only: options.only }),
            preserveScroll: true,
            invalidateCacheTags: resourceCacheTag(slug),
            optimistic: options.optimistic,
            onHttpException: (response) => {
                refusedWriteToasts(response, t).forEach((notification) => void toast(notification));
                return false;
            },
            onSuccess: (page) => !failed(page) && options.onSuccess?.(),
        }),
    );
}

/**
 * The endpoint that a run posts to: `url`, with the record's `version` as the page showed it for an action that requires
 * one, which the server compares with the record's before the action runs.
 */
export function runUrl(url: string, version: number | string | undefined) {
    if (version === undefined) return url;
    return `${url}${url.includes('?') ? '&' : '?'}${new URLSearchParams({ version: String(version) })}`;
}

/** The JSON that a run posts: a record action's input, or a bulk action's selection with its input (`BulkActionRun`). */
export function body<T>(selection: BulkSelection | undefined, input: T) {
    return selection ? { ...selection, input } : input;
}

/**
 * Where the focus goes once a modal closes when its trigger is gone: the first control of the trigger's row, or of
 * the row now at its place, which followed a deleted row, or else the last row, or else the table's caption.
 */
function nearest({ scope, index }: Opened): HTMLElement | null {
    if (scope?.isConnected) return firstControl(scope) ?? scope.closest('table')?.caption ?? null;
    const table = document.querySelector<HTMLTableElement>('table:has(> caption)');
    if (!table) return null;
    const rows = table.querySelectorAll<HTMLElement>('tr[data-record-row]');
    const row = index >= 0 ? rows[Math.min(index, rows.length - 1)] : undefined;
    return (row && firstControl(row)) ?? table.caption ?? null;
}

/** The row itself when the keyboard moves along the rows, or else its link to its record, or else its first control. */
function firstControl(row: HTMLElement) {
    if (row.hasAttribute('tabindex')) return row;
    return (
        row.querySelector<HTMLElement>('a[href]:not([tabindex="-1"])') ??
        row.querySelector<HTMLElement>('button:not([disabled]), [tabindex="0"]')
    );
}
