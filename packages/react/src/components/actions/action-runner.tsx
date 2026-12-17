import type { Action, ActionItem } from '@halogenhq/core';
import { createActionRun, opensModal, type RunOptions } from '@halogenhq/core/action-run';
import { useLayoutEffect, useRef, useState, type ReactNode } from 'react';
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

// Where the user opened a modal from: its trigger, with the trigger's row and its place among the table's rows, which a
// delete takes away.
type Origin = { trigger: HTMLElement | null; scope: HTMLElement | null; index: number };

const NOWHERE: Origin = { trigger: null, scope: null, index: -1 };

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
// trigger's cell or take the trigger away. The focus then goes to the first control of the trigger's row, or of the row
// that took the place of a deleted one, or else to the table's caption.
export function useActionRunner({ slug, resourceUrl, deepLinks, uploads, defaults }: RunnerOptions): ActionRunner {
    const t = useTranslator();
    const options = { slug, resourceUrl, deepLinks, defaults, t, notify: toast, onOpen: startAction };
    const [session] = useState(() => createActionRun(options));
    useLayoutEffect(() => session.setOptions(options));
    const { opened, open, running } = useSnapshot(session, (snapshot) => snapshot);
    const origin = useRef(NOWHERE);
    useActionLink(session.openLink);

    const run: ActionRunner['run'] = (action, url, trigger, given) => {
        if (opensModal(action)) origin.current = originOf(trigger);
        session.run(action, url, given);
    };

    // The props of either modal: the URL it opens or runs, and where the focus goes once it closes.
    const shared = opened && {
        url: opened.url,
        open,
        onOpenChange: session.setOpen,
        // A menu item that opened the modal is gone by then, so the focus returns to the menu's trigger.
        finalFocus: () => {
            const { trigger } = origin.current;
            return trigger?.isConnected ? trigger : nearest(origin.current);
        },
        onClosed: () => {
            const target = nearest(origin.current);
            if (target && document.activeElement === document.body) target.focus();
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
    const scope = trigger?.closest<HTMLElement>('tr[data-record-row]') ?? null;
    const rows = scope?.closest('table')?.querySelectorAll('tr[data-record-row]');
    return { trigger, scope, index: rows ? Array.prototype.indexOf.call(rows, scope) : -1 };
}

// Where the focus goes once a modal closes when its trigger is gone: the first control of the trigger's row, or of the
// row now at its place, which followed a deleted row, or else the last row, or else the table's caption.
function nearest({ scope, index }: Origin): HTMLElement | null {
    if (scope?.isConnected) return firstControl(scope) ?? scope.closest('table')?.caption ?? null;
    const table = document.querySelector<HTMLTableElement>('table:has(> caption)');
    if (!table) return null;
    const rows = table.querySelectorAll<HTMLElement>('tr[data-record-row]');
    const row = index >= 0 ? rows[Math.min(index, rows.length - 1)] : undefined;
    return (row && firstControl(row)) ?? table.caption ?? null;
}

// The row itself when the keyboard moves along the rows, or else its link to its record, or else its first control.
function firstControl(row: HTMLElement) {
    if (row.hasAttribute('tabindex')) return row;
    return (
        row.querySelector<HTMLElement>('a[href]:not([tabindex="-1"])') ??
        row.querySelector<HTMLElement>('button:not([disabled]), [tabindex="0"]')
    );
}
