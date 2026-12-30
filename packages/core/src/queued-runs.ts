import { router } from '@inertiajs/core';
import type { Panel, QueuedRun } from './contract.gen';
import type { Translator } from './i18n';
import type { ToastNotification } from './toast-options';
import { yieldToWrites } from './writes';

// The prop of the user's background runs.
/** @internal */
export const QUEUED_RUNS = 'queuedRuns';

// How often the runs reload in a panel that doesn't broadcast, in milliseconds.
/** @internal */
export const RUNS_INTERVAL = 3000;

/** @internal */
export const isGoing = (run: QueuedRun) => !run.notification;

// An action on no record, such as a page's, runs on none.
/** @internal */
export const runTitle = (run: QueuedRun, t: Translator) =>
    run.records > 0 ? t('actions.queued.records', { label: run.label, count: run.records }) : run.label;

// What stands for a run whose progress nothing measures.
/** @internal */
export const runState = (run: QueuedRun, t: Translator) =>
    t(run.isCancelled ? 'actions.queued.cancelling' : 'actions.queued.running');

/** @internal */
export function cancelRun({ cancelUrl }: QueuedRun): void {
    if (cancelUrl) router.delete(cancelUrl, { preserveScroll: true, preserveState: true, only: [QUEUED_RUNS] });
}

type Follower = {
    t: Translator;
    panel: Pick<Panel, 'hasNavigationBadges'>;
    toast: (notification: ToastNotification) => void;
    dismissToast: (id: string) => void;
};

const STORAGE = 'halogen:runs';
const KEPT = 50;

// The runs whose toast the user closed, and those whose end this tab told, which a reload of the document keeps.
type Told = Record<string, 'closed' | 'ended'>;

// Nothing in a tab that opens, which has no runs of its own to tell the end of.
function readTold(): Told | null {
    try {
        return JSON.parse(sessionStorage.getItem(STORAGE) ?? 'null') as Told | null;
    } catch {
        return null;
    }
}

function writeTold(told: Told): void {
    try {
        sessionStorage.setItem(STORAGE, JSON.stringify(Object.fromEntries(Object.entries(told).slice(-KEPT))));
    } catch {
        // A document that reloads then tells an end again.
    }
}

// One toast follows each run from page to page: it goes on until the server says how the run went, and turns into that.
// The user may close it, as the bell's panel lists the runs that go on.
export function createQueuedRuns() {
    let runs: QueuedRun[] = [];
    let told: Told | undefined;
    // The runs that this document saw going on, and whether they were cancelled.
    const going = new Map<string, boolean>();
    const listeners = new Set<() => void>();
    const toastId = (id: string) => `run:${id}`;

    const tell = (id: string, state?: Told[string]) => {
        const { [id]: _, ...rest } = told ?? {};
        told = state ? { ...rest, [id]: state } : rest;
        writeTold(told);
    };

    const start = (run: QueuedRun, { t, toast }: Follower) => {
        const { id, isCancelled, cancelUrl } = run;
        // One that the user tries again.
        if (told?.[id] === 'ended') tell(id);
        const isShown = going.get(id) === isCancelled;
        going.set(id, isCancelled);
        if (isShown || told?.[id] === 'closed') return;
        toast({
            id: toastId(id),
            status: 'info',
            title: runTitle(run, t),
            body: runState(run, t),
            run: id,
            button: cancelUrl
                ? { label: t('actions.cancel'), onClick: () => cancelRun(run), staysOpen: true }
                : undefined,
            onClose: () => tell(id, 'closed'),
        });
    };

    const end = (run: QueuedRun, notification: NonNullable<QueuedRun['notification']>, { panel, toast }: Follower) => {
        const { id } = run;
        const wasGoing = going.delete(id);
        const before = told?.[id];
        if (before === 'ended') return;
        tell(id, 'ended');
        if (before !== 'closed' || notification.status === 'danger') {
            toast({
                ...notification,
                id: toastId(id),
                // One that offers something, such as a file, waits for the user.
                duration: notification.duration ?? (notification.actions?.length ? 'persistent' : undefined),
            });
        }
        if (!wasGoing) return;
        // The page shows what the run changed. The menu's counts are optional, which only a reload that names them brings.
        router.reload({ except: [QUEUED_RUNS] });
        if (panel.hasNavigationBadges) {
            router.reload(yieldToWrites({ only: ['navigationBadges'], preserveErrors: true }));
        }
    };

    return {
        follow(next: QueuedRun[] | null | undefined, follower: Follower): void {
            runs = next ?? [];
            if (!told) {
                told =
                    readTold() ??
                    Object.fromEntries(runs.filter((run) => !isGoing(run)).map(({ id }) => [id, 'ended']));
                writeTold(told);
            }
            listeners.forEach((listener) => listener());
            for (const id of going.keys()) {
                if (runs.some((run) => run.id === id)) continue;
                going.delete(id);
                follower.dismissToast(toastId(id));
            }
            for (const run of runs) {
                if (run.notification) end(run, run.notification, follower);
                else start(run, follower);
            }
        },
        getSnapshot: (): QueuedRun[] => runs,
        subscribe(listener: () => void): () => void {
            listeners.add(listener);
            return () => listeners.delete(listener);
        },
    };
}

/** @internal */
export const queuedRuns = createQueuedRuns();
