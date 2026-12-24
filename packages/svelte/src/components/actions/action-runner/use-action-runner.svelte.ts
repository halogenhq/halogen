import type { Action, ActionItem } from '@halogenhq/core';
import { createActionRun, type RunOptions } from '@halogenhq/core/action-run';
import { startAction } from '@/components/actions/action-chunks';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';
import { useActionLink } from '@/lib/use-action-link.svelte';
import { useSession } from '@/lib/use-session.svelte';
import { useSnapshot, type Current } from '@/lib/use-snapshot.svelte';

// Who owns the actions whose modals' file fields upload: a resource, by its slug, or a schema page, by its path.
export type UploadOwner = { resource: string } | { page: string };

// What a place that draws the actions reads of their runner.
export type RunnerState = {
    // Runs `action` at its endpoint `url`, or opens its modal first when it has one (see `opensModal`), from the
    // `trigger` that the focus returns to. An action that shows its page in a modal, such as `ViewAction`, opens the
    // page at `url` there.
    run: (action: Action, url: string, trigger: HTMLElement | null, options?: RunOptions) => void;
    // The endpoint of the action that is running without a modal, whose trigger spins.
    readonly running: string | null | undefined;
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

type Session = ReturnType<typeof createActionRun>;

// Runs the actions of a page's records, and holds the one modal that they open, which the page draws once with
// `ActionRunnerModal`.
export type ActionRunner = RunnerState & {
    readonly running: string | null;
    readonly options: RunnerOptions;
    readonly shown: Current<ReturnType<Session['getSnapshot']>>;
    readonly session: Session;
};

// The runner of the actions of the resource or the page `slug`, which core's `createActionRun` runs. A run invalidates
// its cached pages, and the server's toast tells how it went.
//
// A page whose address names one of its record actions `deepLinks` and a record, as `?action=publish&record=12` does,
// opens that action's modal on the record once the page has authorized it, as a link in a notification asks.
//
// The modal lives with the page rather than with its trigger: the run draws the record again, which may remount the
// trigger's cell or take the trigger away, as a delete does, or an approval that takes a comment out of the pending tab
// once its visit comes back. The session then gives the focus to the row or card that took the trigger's place.
export function useActionRunner(options: () => RunnerOptions): ActionRunner {
    const t = useTranslator();
    const session = useSession(createActionRun, () => {
        const { slug, resourceUrl, deepLinks, defaults } = options();
        return { slug, resourceUrl, deepLinks, defaults, t, notify: toast, onOpen: startAction };
    });
    const shown = useSnapshot(session, (snapshot) => snapshot);
    useActionLink(session.openLink);
    return {
        run: session.run,
        session,
        shown,
        get running() {
            return shown.current.running;
        },
        get options() {
            return options();
        },
    };
}
