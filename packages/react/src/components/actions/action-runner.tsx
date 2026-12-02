import { router } from '@inertiajs/react';
import { lazy, Suspense, useState, type ReactNode } from 'react';
import { resourceCacheTag } from '@/lib/cache-tags';
import type { Action } from '@/types';

// Loaded when a modal first opens, since it brings the form renderer and its fields, which a list doesn't show.
const ActionModal = lazy(() =>
    import('@/components/actions/action-modal').then((module) => ({ default: module.ActionModal })),
);

/** Runs the actions of a page's records, and holds the one modal that they open. */
export type ActionRunner = {
    /**
     * Runs `action` at its endpoint `url`, or opens its modal first when it asks for confirmation or has fields, from
     * the `trigger` that the focus returns to.
     */
    run: (action: Action, url: string, trigger: HTMLElement | null) => void;
    /** The endpoint of the action that is running without a modal, whose trigger spins. */
    running: string | null;
    /** The modal of the action that the user opened, which the page renders once. */
    modal: ReactNode;
};

type Opened = { action: Action; url: string; trigger: HTMLElement | null; scope: HTMLElement | null };

/**
 * The runner of the actions of the resource `slug`, whose relationship selects search under `resourceUrl`. A run
 * invalidates the resource's cached pages, and the server's toast tells how it went.
 *
 * The modal lives with the page rather than with its trigger: the run re-renders the record, which may remount the
 * trigger's cell or take the trigger away. The focus then goes to the first control of the trigger's row, or else
 * to its table's caption.
 */
export function useActionRunner(slug: string, resourceUrl: string): ActionRunner {
    const [opened, setOpened] = useState<Opened | null>(null);
    const [open, setOpen] = useState(false);
    const [running, setRunning] = useState<string | null>(null);

    const run: ActionRunner['run'] = (action, url, trigger) => {
        if (action.requiresConfirmation || action.schema?.length) {
            setOpened({ action, url, trigger, scope: trigger?.closest('tr') ?? null });
            setOpen(true);
            return;
        }
        router.post(
            url,
            {},
            {
                preserveScroll: true,
                invalidateCacheTags: resourceCacheTag(slug),
                onStart: () => setRunning(url),
                onFinish: () => setRunning(null),
            },
        );
    };

    const modal = opened && (
        <Suspense>
            <ActionModal
                action={opened.action}
                url={opened.url}
                resourceUrl={resourceUrl}
                slug={slug}
                open={open}
                onOpenChange={setOpen}
                // A menu item that opened the modal is gone by then, so the focus returns to the menu's trigger.
                finalFocus={() => (opened.trigger?.isConnected ? opened.trigger : nearest(opened.scope))}
                onClosed={() => {
                    const target = nearest(opened.scope);
                    if (target && document.activeElement === document.body) target.focus();
                }}
            />
        </Suspense>
    );
    return { run, running, modal };
}

/** The first control of the row `scope`, or else its table's caption. */
function nearest(scope: HTMLElement | null): HTMLElement | false {
    const control = scope?.querySelector<HTMLElement>('a[href]:not([tabindex="-1"]), button:not([disabled])');
    return control ?? scope?.closest('table')?.caption ?? false;
}
