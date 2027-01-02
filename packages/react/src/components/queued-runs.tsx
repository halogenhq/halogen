import {
    cancelRun,
    isGoing,
    QUEUED_RUNS,
    queuedRuns,
    RUNS_INTERVAL,
    runState,
    runTitle,
    type QueuedRun,
    type Translator,
} from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { useEffect, useEffectEvent } from 'react';
import { Button } from '@/components/patterns/button';
import { ProgressBar } from '@/components/patterns/progress-bar';
import { Spinner } from '@/components/ui/spinner';
import { useIsLive, usePolling } from '@/hooks/use-polling';
import { useSnapshot } from '@/hooks/use-snapshot';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { dismissToast, toast } from '@/lib/toast';

// The layout's follower of the user's background runs, each of which has a toast. In a panel that broadcasts, each
// job refreshes the prop over the socket. Without one, the runs reload alone while one of them goes on.
export function QueuedRuns() {
    const t = useTranslator();
    const panel = usePanel();
    const { queuedRuns: runs } = usePage().props;
    const isLive = useIsLive([QUEUED_RUNS]);
    usePolling(RUNS_INTERVAL, () => ({ only: [QUEUED_RUNS] }), runs?.some(isGoing) === true && !isLive);
    const follow = useEffectEvent((next: typeof runs) => queuedRuns.follow(next, { t, panel, toast, dismissToast }));
    useEffect(() => follow(runs), [runs]);
    return null;
}

export function RunProgress({ run, t }: { run: QueuedRun; t: Translator }) {
    if (run.progress === undefined || run.isCancelled) {
        return <p className="text-sm text-muted-foreground">{runState(run, t)}</p>;
    }
    const progress = t('actions.queued.progress', { progress: run.progress });
    return (
        <div className="flex h-5 items-center gap-3">
            <ProgressBar
                value={run.progress}
                label={runTitle(run, t)}
                valueText={progress}
                className="min-w-0 flex-1"
            />
            <span aria-hidden="true" className="text-sm text-muted-foreground tabular-nums">
                {progress}
            </span>
        </div>
    );
}

const goingOn = (runs: QueuedRun[]) => runs.filter(isGoing);

// Those that go on, above the notifications that those that ended left.
export function RunningList() {
    const t = useTranslator();
    const going = useSnapshot(queuedRuns, goingOn);
    if (!going.length) return null;
    return (
        <ul aria-label={t('actions.queued.running')}>
            {going.map((run) => (
                <li key={run.id} className="flex gap-3 border-b px-4 py-3">
                    <Spinner
                        role={undefined}
                        aria-label={undefined}
                        aria-hidden="true"
                        className="mt-0.5 size-5 text-muted-foreground"
                    />
                    <div className="flex min-w-0 flex-1 flex-col gap-1">
                        <p className="text-sm font-medium wrap-anywhere">{runTitle(run, t)}</p>
                        <RunProgress run={run} t={t} />
                    </div>
                    {run.cancelUrl && (
                        <Button
                            variant="outline"
                            size="sm"
                            className="self-center"
                            aria-label={t('actions.queued.cancel', { label: run.label })}
                            onClick={() => cancelRun(run)}
                        >
                            {t('actions.cancel')}
                        </Button>
                    )}
                </li>
            ))}
        </ul>
    );
}
