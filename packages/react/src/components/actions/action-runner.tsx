import type { Action, ActionItem } from '@halogenhq/core';
import { afterWrites } from '@halogenhq/core';
import { createActionRun, opensModal, type RunOptions } from '@halogenhq/core/action-run';
import { useLayoutEffect, useState, type ReactNode } from 'react';
import { startAction } from '@/components/actions/action-chunks';
import { ActionModal } from '@/components/actions/action-modal';
import { ViewModal } from '@/components/actions/view-modal';
import { useActionLink } from '@/hooks/use-action-link';
import { useSnapshot } from '@/hooks/use-snapshot';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';

// Who owns the actions whose modals' file fields upload: a resource, by its slug, or a schema page, by its path.
export type UploadOwner = { resource: string } | { page: string };

// Runs the actions of a page's records, and holds the one modal that they open.
export type ActionRunner = {
    // Runs `action` at its endpoint `url`, or opens its modal first when it has one (see `opensModal`), from the
    // `trigger` that the focus returns to. An action that shows its page in a modal, such as `ViewAction`, opens the
    // page at `url` there.
    run: (action: Action, url: string, trigger: HTMLElement | null, options?: RunOptions) => void;
    // The endpoint of the action that is running without a modal, whose trigger spins.
    running: string | null;
    // The modal of the action that the user opened, which the page renders once.
    modal: ReactNode;
};

// Where the user opened a modal from: its trigger, with the trigger's row or card, the list that holds it and its place
// among the list's records, which a run may take away.
type Origin = { trigger: HTMLElement | null; scope: HTMLElement | null; list: HTMLElement | null; index: number };

const NOWHERE: Origin = { trigger: null, scope: null, list: null, index: -1 };

type RunnerOptions = {
    // The resource, or the page, whose actions run, which a run invalidates the cached pages of.
    slug: string;
    // The resource's URL, or a relation manager's, under which the modals read their records (`action-modal`) and their
    // relationship selects search.
    resourceUrl: string;
    // The record actions that the page's address may name.
    deepLinks?: ActionItem[];
    // Who owns the actions, for whom their modals' file fields upload; without it they upload nothing.
    uploads?: UploadOwner;
    // What each run takes where its own options set nothing, such as a table widget's, whose runs reload its prop.
    defaults?: RunOptions;
};

// The runner of the actions of the resource or the page `slug`. A run invalidates its cached pages, and the server's
// toast tells how it went.
//
// A page whose address names one of its record actions `deepLinks` and a record, as `?action=publish&record=12` does,
// opens that action's modal on the record once the page has authorized it, as a link in a notification asks.
//
// The modal lives with the page rather than with its trigger: the run re-renders the record, which may remount the
// trigger's cell or take the trigger away, as a delete does, or an approval that takes a comment out of the pending tab
// once its visit comes back. The focus then goes to the first control of the trigger's row or card, or of the one that
// took its place, or else to the table's caption.
export function useActionRunner({ slug, resourceUrl, deepLinks, uploads, defaults }: RunnerOptions): ActionRunner {
    const t = useTranslator();
    const options = { slug, resourceUrl, deepLinks, defaults, t, notify: toast, onOpen: startAction };
    const [session] = useState(() => createActionRun(options));
    useLayoutEffect(() => session.setOptions(options));
    const { opened, open, running } = useSnapshot(session, (snapshot) => snapshot);
    const [origin, setOrigin] = useState(NOWHERE);
    useActionLink(session.openLink);

    const run: ActionRunner['run'] = (action, url, trigger, given) => {
        if (opensModal(action)) setOrigin(originOf(trigger));
        session.run(action, url, given);
    };

    // The props of either modal: the URL it opens or runs, and where the focus goes once it closes.
    const shared = opened && {
        url: opened.url,
        open,
        onOpenChange: session.setOpen,
        // A menu item that opened the modal is gone by then, so the focus returns to the menu's trigger.
        finalFocus: () => (origin.trigger?.isConnected ? origin.trigger : nearest(origin)),
        onClosed: () => {
            refocus(origin);
            if (origin.scope) void afterWrites().then(() => requestAnimationFrame(() => refocus(origin)));
        },
    };
    const modal =
        shared &&
        (opened.action.inModal ? (
            <ViewModal {...shared} resourceUrl={resourceUrl} recordKey={opened.options.key ?? ''} />
        ) : (
            <ActionModal
                action={opened.action}
                name={opened.action.name}
                resourceUrl={resourceUrl}
                slug={slug}
                uploads={uploads}
                options={opened.options}
                {...shared}
            />
        ));
    return { run, running, modal };
}

function originOf(trigger: HTMLElement | null): Origin {
    const scope = trigger?.closest<HTMLElement>('[data-record-row]') ?? null;
    const list = scope?.closest<HTMLElement>('[data-halogen-table]') ?? null;
    const rows = list?.querySelectorAll('[data-record-row]');
    return { trigger, scope, list, index: rows ? Array.prototype.indexOf.call(rows, scope) : -1 };
}

// Takes back the focus that the page dropped as the trigger went, unless the user has moved it, or the list has gone.
function refocus(origin: Origin) {
    if (document.activeElement !== document.body || origin.list?.isConnected === false) return;
    nearest(origin)?.focus();
}

// Where the focus goes once a modal closes when its trigger is gone: the first control of the trigger's row or card, or
// of the one now at its place, which followed the one that went, or else the last, or else the table's caption.
function nearest({ scope, list, index }: Origin): HTMLElement | null {
    const caption = (within: Element | null) => within?.querySelector<HTMLElement>('caption') ?? null;
    if (scope?.isConnected) return firstControl(scope) ?? caption(list);
    const records = list ?? document.querySelector<HTMLElement>('[data-halogen-table]:has(caption)');
    if (!records) return null;
    const rows = records.querySelectorAll<HTMLElement>('[data-record-row]');
    const row = index >= 0 ? rows[Math.min(index, rows.length - 1)] : undefined;
    return (row && firstControl(row)) ?? caption(records);
}

// The row itself when the keyboard moves along the rows, or else its link to its record, or else its first control.
function firstControl(row: HTMLElement) {
    if (row.hasAttribute('tabindex')) return row;
    return (
        row.querySelector<HTMLElement>('a[href]:not([tabindex="-1"])') ??
        row.querySelector<HTMLElement>('button:not([disabled]), [tabindex="0"]')
    );
}
