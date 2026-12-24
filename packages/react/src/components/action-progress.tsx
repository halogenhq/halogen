import type { QueuedRun } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { announce } from '@ui-sdk/core';
import { useEffect, useEffectEvent, useRef } from 'react';
import { ProgressBar } from '@/components/patterns/progress-bar';
import { Button } from '@/components/patterns/button';
import { usePolling } from '@/hooks/use-polling';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { toastErrors } from '@/lib/writes';

// How often the runs reload in a panel that doesn't broadcast, in milliseconds.
const POLLING_INTERVAL = 3000;

const PROP = 'queuedRuns';

// The runs stay until a run's notification sums them up. In a panel that broadcasts, the prop is live and each chunk's
// job refreshes it; otherwise the runs reload alone while one of them goes on. The page reloads what it shows once a
// run ends, all but the runs, which keep the one that ended until the next visit.
export function ActionProgress() {
    const t = useTranslator();
    const panel = usePanel();
    const { queuedRuns } = usePage().props;
    const runs = queuedRuns ?? [];
    const going = runs.some((run) => !run.isFinished && !run.isCancelled);
    usePolling(POLLING_INTERVAL, () => ({ only: [PROP] }), going && !panel.broadcasting);

    if (!runs.length) return null;
    return (
        <ul
            data-action-progress=""
            aria-label={t('actions.queued.running')}
            className="flex flex-col gap-2 border-b bg-muted/40 px-4 sm:px-6 xl:px-8 py-2"
        >
            {runs.map((run) => (
                <Run key={run.id} run={run} />
            ))}
        </ul>
    );
}

function Run({ run }: { run: QueuedRun }) {
    const t = useTranslator();
    const going = !run.isFinished && !run.isCancelled;
    const retryUrl = run.retryUrl;
    // Only an import that failed can be tried again.
    const state = run.isCancelled
        ? t(retryUrl ? 'imports.failed.state' : 'actions.queued.stopped')
        : run.isFinished
          ? t('actions.queued.done')
          : t('actions.queued.progress', { progress: run.progress });
    // An action on no record, such as a page's, runs on none.
    const title = run.records > 0 ? t('actions.queued.records', { label: run.label, count: run.records }) : run.label;
    // A run that ends or stops while the page shows it says so; one that had ended before says nothing.
    const went = useRef(going);
    const ended = useEffectEvent(() => {
        announce(`${title}: ${state}`);
        router.reload({ except: [PROP] });
    });
    useEffect(() => {
        if (went.current && !going) ended();
        went.current = going;
    }, [going]);

    return (
        <li className="flex items-center gap-3 text-sm">
            <span className="min-w-0 flex-1 truncate font-medium">{title}</span>
            <ProgressBar value={run.progress} label={title} valueText={state} className="w-32 shrink-0" />
            <span aria-hidden="true" className="w-24 shrink-0 text-muted-foreground tabular-nums">
                {state}
            </span>
            {going && (
                <Button
                    variant="ghost"
                    size="sm"
                    aria-label={t('actions.queued.cancel', { label: run.label })}
                    onClick={() =>
                        router.delete(run.cancelUrl, { preserveScroll: true, preserveState: true, only: [PROP] })
                    }
                >
                    {t('actions.cancel')}
                </Button>
            )}
            {retryUrl && (
                <Button
                    variant="ghost"
                    size="sm"
                    aria-label={t('actions.queued.retry', { label: run.label })}
                    onClick={() => router.post(retryUrl, {}, { preserveScroll: true, onError: toastErrors })}
                >
                    {t('imports.failed.retry')}
                </Button>
            )}
        </li>
    );
}
