import type { QueuedRun } from '@halogenhq/core';
import { router, usePage, usePoll } from '@inertiajs/react';
import { useEffect } from 'react';
import { Button } from '@/components/ui/button';
import { useTranslator } from '@/lib/i18n';
import { useIsWriting } from '@/lib/writes';

/** How often the runs reload in a panel that doesn't broadcast, in milliseconds. */
const POLLING_INTERVAL = 3000;

const PROP = 'queuedRuns';

/**
 * The user's runs of queued actions, each with its progress and a button that cancels it, under the top bar of every
 * page until a run's notification sums it up. In a panel that broadcasts, the prop is live and each chunk's job
 * refreshes it; otherwise the runs reload alone while one of them goes on, never while a write is in flight.
 */
export function ActionProgress() {
    const t = useTranslator();
    const { panel, queuedRuns } = usePage().props;
    const runs = queuedRuns ?? [];
    const going = runs.some((run) => !run.isFinished && !run.isCancelled);
    const polls = going && !panel.broadcasting;
    const poll = usePoll(POLLING_INTERVAL, { only: [PROP] }, { autoStart: polls });
    const writing = useIsWriting();
    useEffect(() => {
        if (polls && !writing) poll.start();
        else poll.stop();
    }, [polls, writing]);

    if (!runs.length) return null;
    return (
        <ul
            data-action-progress=""
            aria-label={t('actions.queued.running')}
            className="flex flex-col gap-2 border-b bg-muted/40 px-page py-2"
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
    const state = run.isCancelled
        ? t('actions.queued.stopped')
        : run.isFinished
          ? t('actions.queued.done')
          : t('actions.queued.progress', { progress: run.progress });
    const title = t('actions.queued.records', { label: run.label, count: run.records });

    return (
        <li className="flex items-center gap-3 text-sm">
            <span className="min-w-0 flex-1 truncate font-medium">{title}</span>
            <div
                role="progressbar"
                aria-label={title}
                aria-valuemin={0}
                aria-valuemax={100}
                aria-valuenow={run.progress}
                aria-valuetext={state}
                className="h-1.5 w-32 shrink-0 overflow-hidden rounded-full bg-muted"
            >
                <div className="h-full bg-primary transition-[width]" style={{ width: `${run.progress}%` }} />
            </div>
            <span className="w-24 shrink-0 text-muted-foreground tabular-nums" aria-live="polite">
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
        </li>
    );
}
