import type { Action, ActionItem } from '@halogenhq/core';
import { createActionRun, type RunOptions } from '@halogenhq/core/action-run';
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

// The runner of the actions of the resource or the page `slug`, which core's `createActionRun` runs. A run invalidates
// its cached pages, and the server's toast tells how it went.
//
// A page whose address names one of its record actions `deepLinks` and a record, as `?action=publish&record=12` does,
// opens that action's modal on the record once the page has authorized it, as a link in a notification asks.
//
// The modal lives with the page rather than with its trigger: the run re-renders the record, which may remount the
// trigger's cell or take the trigger away, as a delete does, or an approval that takes a comment out of the pending tab
// once its visit comes back. The session then gives the focus to the row or card that took the trigger's place.
export function useActionRunner({ slug, resourceUrl, deepLinks, uploads, defaults }: RunnerOptions): ActionRunner {
    const t = useTranslator();
    const options = { slug, resourceUrl, deepLinks, defaults, t, notify: toast, onOpen: startAction };
    const [session] = useState(() => createActionRun(options));
    useLayoutEffect(() => session.setOptions(options));
    const { opened, opening, open, running } = useSnapshot(session, (snapshot) => snapshot);
    useActionLink(session.openLink);

    // The props of either modal: the URL it opens or runs, and where the focus goes once it closes.
    const shared = opened && {
        url: opened.url,
        open,
        onOpenChange: session.setOpen,
        finalFocus: session.finalFocus,
        onClosed: session.restoreFocus,
    };
    const modal =
        shared &&
        (opened.action.inModal ? (
            <ViewModal
                key={opening}
                {...shared}
                action={opened.action}
                resourceUrl={resourceUrl}
                recordKey={opened.options.key ?? ''}
                record={opened.options.record}
            />
        ) : (
            <ActionModal
                key={opening}
                action={opened.action}
                name={opened.action.name}
                resourceUrl={resourceUrl}
                slug={slug}
                uploads={uploads}
                options={opened.options}
                {...shared}
            />
        ));
    return { run: session.run, running, modal };
}
