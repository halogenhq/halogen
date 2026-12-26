import type { Action, ActionItem } from '@halogenhq/core';
import { createActionRun, type RunOptions } from '@halogenhq/core/action-run';
import { computed, h, watchEffect, type ComputedRef, type FunctionalComponent } from 'vue';
import { startAction } from '@/components/actions/action-chunks';
import { ActionModal } from '@/components/actions/action-modal';
import ViewModal from '@/components/actions/view-modal.vue';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';
import { useActionLink } from '@/lib/use-action-link';
import { useSnapshot } from '@/lib/use-snapshot';

// Who owns the actions whose modals' file fields upload: a resource, by its slug, or a schema page, by its path.
export type UploadOwner = { resource: string } | { page: string };

// What a place that draws the actions reads of their runner.
export type RunnerState = {
    // Runs `action` at its endpoint `url`, or opens its modal first when it has one (see `opensModal`), from the
    // `trigger` that the focus returns to. An action that shows its page in a modal, such as `ViewAction`, opens the
    // page at `url` there.
    run: (action: Action, url: string, trigger: HTMLElement | null, options?: RunOptions) => void;
    // The endpoint of the action that is running without a modal, whose trigger spins.
    running: string | null | undefined;
};

// Runs the actions of a page's records, and holds the one modal that they open.
export type ActionRunner = {
    run: RunnerState['run'];
    running: ComputedRef<string | null>;
    // The modal of the action that the user opened, which the page draws once.
    modal: FunctionalComponent;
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
// The modal lives with the page rather than with its trigger: the run draws the record again, which may remount the
// trigger's cell or take the trigger away, as a delete does, or an approval that takes a comment out of the pending tab
// once its visit comes back. The session then gives the focus to the row or card that took the trigger's place.
export function useActionRunner(options: () => RunnerOptions): ActionRunner {
    const t = useTranslator();
    const all = () => {
        const { slug, resourceUrl, deepLinks, defaults } = options();
        return { slug, resourceUrl, deepLinks, defaults, t, notify: toast, onOpen: startAction };
    };
    const session = createActionRun(all());
    watchEffect(() => session.setOptions(all()));
    const snapshot = useSnapshot(session, (shown) => shown);
    useActionLink(session.openLink);

    const modal: FunctionalComponent = () => {
        const { opened, opening, open } = snapshot.value;
        if (!opened) return null;
        const { slug, resourceUrl, uploads } = options();
        // The props of either modal: the URL it opens or runs, and where the focus goes once it closes.
        const shared = {
            key: opening,
            url: opened.url,
            open,
            'onUpdate:open': session.setOpen,
            finalFocus: session.finalFocus,
            onClosed: session.restoreFocus,
        };
        if (opened.action.inModal) {
            const { url: _url, ...view } = shared;
            return h(ViewModal, {
                ...view,
                action: opened.action,
                resourceUrl,
                recordKey: opened.options.key ?? '',
                record: opened.options.record,
            });
        }
        return h(ActionModal, {
            ...shared,
            action: opened.action,
            name: opened.action.name,
            resourceUrl,
            slug,
            uploads,
            options: opened.options,
        });
    };
    return { run: session.run, running: computed(() => snapshot.value.running), modal };
}
