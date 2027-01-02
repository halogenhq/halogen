// @vitest-environment jsdom
import { router } from '@inertiajs/core';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { QueuedRun } from './contract.gen';
import catalog from '../lang/en.json';
import { replacePlaceholders, type Translator } from './i18n';
import { cancelRun, createQueuedRuns, runState } from './queued-runs';
import type { ToastNotification } from './toast-options';

const run = (overrides: Partial<QueuedRun> = {}): QueuedRun => ({
    id: 'a',
    label: 'Unsubscribe',
    records: 250,
    progress: 40,
    isCancelled: false,
    isWaiting: false,
    cancelUrl: '/admin/queued-runs/a',
    ...overrides,
});
const t: Translator = (key, replacements = {}) =>
    replacePlaceholders(
        (catalog as Record<string, string>)[key] ?? (catalog as Record<string, string>)[`${key}.other`] ?? key,
        replacements,
    );

const finished = { status: 'success', title: 'Unsubscribe: done for 250' } as const;
const failed = { status: 'danger', title: "Unsubscribe didn't finish" } as const;
const ended = (notification: QueuedRun['notification']) => run({ cancelUrl: undefined, notification });

function opened(hasNavigationBadges = false) {
    const runs = createQueuedRuns();
    const toast = vi.fn<(notification: ToastNotification) => void>();
    const dismissToast = vi.fn<(id: string) => void>();
    const follower = { t, panel: { hasNavigationBadges }, toast, dismissToast };
    return { runs, toast, dismissToast, follow: (...next: QueuedRun[]) => runs.follow(next, follower) };
}

let reload: ReturnType<typeof vi.spyOn>;

beforeEach(() => {
    sessionStorage.clear();
    vi.restoreAllMocks();
    reload = vi.spyOn(router, 'reload').mockImplementation(() => {});
});

describe('a background run', () => {
    it('has one toast, which its progress leaves alone and its end takes the place of', () => {
        const { runs, toast, follow } = opened();
        const heard = vi.fn();
        runs.subscribe(heard);
        follow(run());
        follow(run({ progress: 60 }));
        expect(toast).toHaveBeenCalledOnce();
        expect(toast).toHaveBeenLastCalledWith(
            expect.objectContaining({
                id: 'run:a',
                run: 'a',
                title: 'Unsubscribe on 250 records',
                body: 'Running in the background',
            }),
        );
        expect(runs.getSnapshot()[0]?.progress).toBe(60);
        expect(heard).toHaveBeenCalledTimes(2);

        follow(ended(finished));
        follow(ended(finished));
        expect(toast).toHaveBeenCalledTimes(2);
        expect(toast).toHaveBeenLastCalledWith({ ...finished, id: 'run:a', duration: undefined });
        expect(reload).toHaveBeenCalledExactlyOnceWith({ except: ['queuedRuns'] });
    });

    it('says that it waits, and names the command of a worker once none has taken it for a while', () => {
        vi.useFakeTimers();
        const { runs, toast, follow } = opened();
        const state = () => runState(runs.getSnapshot()[0], t);
        const waiting = run({ progress: undefined, isWaiting: true, workerCommand: 'queue:work --queue=backups' });
        follow(waiting);
        expect(state()).toBe('Waiting in the queue');
        expect(toast).toHaveBeenLastCalledWith(expect.objectContaining({ body: 'Waiting in the queue' }));

        vi.advanceTimersByTime(6000);
        follow(waiting);
        const heard = vi.fn();
        runs.subscribe(heard);
        vi.advanceTimersByTime(4000);
        expect(heard).toHaveBeenCalledOnce();
        expect(state()).toContain('Run queue:work --queue=backups');

        follow(run({ progress: undefined }));
        expect(state()).toBe('Running in the background');
        expect(toast).toHaveBeenCalledOnce();
        vi.useRealTimers();
    });

    it('keeps the command of a worker that takes it in time to itself', () => {
        vi.useFakeTimers();
        const { runs, follow } = opened();
        follow(run({ isWaiting: true, workerCommand: 'queue:work' }));
        follow(run({ progress: 0 }));
        vi.advanceTimersByTime(60_000);
        expect(runs.getSnapshot()[0].workerCommand).toBeUndefined();
        expect(vi.getTimerCount()).toBe(0);
        vi.useRealTimers();
    });

    it('reloads the counts of the menu once it ends, which no other reload brings', () => {
        const { follow } = opened(true);
        follow(run());
        follow(ended(finished));
        expect(reload).toHaveBeenCalledTimes(2);
        expect(reload).toHaveBeenLastCalledWith(expect.objectContaining({ only: ['navigationBadges'] }));
    });

    it('says how it went where it ended before a page showed it, and says it once in a tab', () => {
        const first = opened();
        first.follow();
        first.follow(ended(finished));
        expect(first.toast).toHaveBeenCalledOnce();
        expect(reload).not.toHaveBeenCalled();

        const reloaded = opened();
        reloaded.follow(ended(finished));
        expect(reloaded.toast).not.toHaveBeenCalled();
    });

    it('says nothing of one that ended before the tab opened', () => {
        const { toast, follow } = opened();
        follow(ended(finished));
        follow(ended(finished), { ...ended(failed), id: 'b' });
        expect(toast).toHaveBeenCalledExactlyOnceWith(expect.objectContaining({ id: 'run:b' }));
    });

    it('stays out of the way once its toast is closed, unless it fails', () => {
        const { toast, follow } = opened();
        follow(run(), run({ id: 'b' }));
        for (const [notification] of toast.mock.calls) notification.onClose?.();
        toast.mockClear();

        const reloaded = opened();
        reloaded.follow(run(), run({ id: 'b' }));
        expect(reloaded.toast).not.toHaveBeenCalled();
        reloaded.follow(ended(finished), { ...ended(failed), id: 'b' });
        expect(reloaded.toast).toHaveBeenCalledExactlyOnceWith(expect.objectContaining({ id: 'run:b', ...failed }));
        expect(toast).not.toHaveBeenCalled();
    });

    it('says that it is being cancelled, with nothing left to press', () => {
        const { toast, follow } = opened();
        follow(run());
        const remove = vi.spyOn(router, 'delete').mockImplementation(() => {});
        toast.mock.lastCall?.[0].button?.onClick();
        expect(remove).toHaveBeenCalledWith(
            '/admin/queued-runs/a',
            expect.objectContaining({ only: ['queuedRuns'], preserveState: true }),
        );
        follow(run({ isCancelled: true, cancelUrl: undefined }));
        expect(toast).toHaveBeenLastCalledWith(expect.objectContaining({ body: 'Cancelling', button: undefined }));
        cancelRun(run({ cancelUrl: undefined }));
        expect(remove).toHaveBeenCalledOnce();
    });

    it('keeps an end that offers something until the user closes it, and follows an import tried again', () => {
        const { toast, follow } = opened();
        const actions = [{ name: 'retry', label: 'Try again', runUrl: '/admin/imports/retry/a' }];
        follow();
        follow(ended({ ...failed, actions } as QueuedRun['notification']));
        expect(toast).toHaveBeenLastCalledWith(expect.objectContaining({ duration: 'persistent' }));
        follow(run());
        expect(toast).toHaveBeenLastCalledWith(expect.objectContaining({ run: 'a' }));
        follow(ended(finished));
        expect(toast).toHaveBeenCalledTimes(3);
    });

    it('takes its toast along where the page has it no more, such as one of another tenant', () => {
        const { dismissToast, follow } = opened();
        follow(run());
        follow();
        expect(dismissToast).toHaveBeenCalledExactlyOnceWith('run:a');
    });
});
