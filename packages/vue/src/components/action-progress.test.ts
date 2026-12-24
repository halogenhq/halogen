// @vitest-environment jsdom
import type { QueuedRun } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { fireEvent, screen } from '@testing-library/vue';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { h, nextTick } from 'vue';
import { cleanup, render, showPage } from '@/test/draw';
import { page } from '@/test/page';
import { ActionProgress } from '@/components/action-progress';
import { toast } from '@/lib/toast';

const announce = vi.hoisted(() => vi.fn());
const poll = vi.hoisted(() => ({ start: vi.fn(), stop: vi.fn() }));

vi.mock('@inertiajs/vue3', async (original) => ({
    ...(await original<typeof import('@inertiajs/vue3')>()),
    usePage: () => page,
    usePoll: () => poll,
}));

vi.mock('@ui-sdk/core', async (original) => ({
    ...(await original<typeof import('@ui-sdk/core')>()),
    announce,
}));

vi.mock('@/lib/toast', async (original) => ({
    ...(await original<typeof import('@/lib/toast')>()),
    toast: vi.fn(() => Promise.resolve()),
}));

async function show(runs: QueuedRun[], broadcasting: unknown = null) {
    showPage('/admin', { panel: { broadcasting }, queuedRuns: runs });
    return await render(() => h(ActionProgress));
}

const run = (overrides: Partial<QueuedRun> = {}): QueuedRun => ({
    id: 'run-1',
    label: 'Unsubscribe',
    records: 250,
    progress: 40,
    isFinished: false,
    isCancelled: false,
    cancelUrl: '/admin/queued-runs/run-1',
    ...overrides,
});

afterEach(() => {
    cleanup();
    vi.clearAllMocks();
});

describe('ActionProgress', () => {
    it('shows nothing without a run', async () => {
        const { container } = await show([]);
        expect(container.childElementCount).toBe(0);
    });

    it("shows a run's progress and cancels it", async () => {
        const remove = vi.spyOn(router, 'delete').mockImplementation(() => {});
        await show([run()]);
        const bar = screen.getByRole('progressbar', { name: 'Unsubscribe on 250 records' });
        expect(bar.getAttribute('aria-valuenow')).toBe('40');
        expect(bar.getAttribute('aria-valuetext')).toBe('40% done');
        expect(screen.getByText('40% done')).toBeTruthy();

        await fireEvent.click(screen.getByRole('button', { name: 'Cancel Unsubscribe' }));
        expect(remove).toHaveBeenCalledWith(
            '/admin/queued-runs/run-1',
            expect.objectContaining({ only: ['queuedRuns'] }),
        );
    });

    it('says how a run ended, with nothing left to cancel', async () => {
        await show([run({ id: 'a', progress: 100, isFinished: true }), run({ id: 'b', isCancelled: true })]);
        expect(screen.getByText('Done')).toBeTruthy();
        expect(screen.getByText('Cancelled')).toBeTruthy();
        expect(screen.queryByRole('button')).toBeNull();
    });

    it('tries an import that stopped again', async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const retryUrl = '/admin/subscribers/imports/retry/01JQ0000000000000000000000';
        await show([run({ label: 'Import Subscribers', isCancelled: true, retryUrl })]);
        expect(screen.getByText('Stopped')).toBeTruthy();

        await fireEvent.click(screen.getByRole('button', { name: 'Try Import Subscribers again' }));
        expect(post).toHaveBeenCalledWith(retryUrl, {}, expect.objectContaining({ preserveScroll: true }));

        // No form shows why the server refuses it.
        const title = 'Your last import is still running. Wait for it to finish.';
        post.mock.calls[0]?.[2]?.onError?.({ file: title });
        expect(toast).toHaveBeenCalledExactlyOnceWith({ status: 'danger', title });
    });

    it('says that a run ended once, as it ends, and nothing of one that had ended', async () => {
        const reload = vi.spyOn(router, 'reload').mockImplementation(() => {});
        await show([run()]);
        expect(announce).not.toHaveBeenCalled();
        page.props = { ...page.props, queuedRuns: [run({ progress: 100, isFinished: true })] };
        await nextTick();
        expect(announce).toHaveBeenCalledExactlyOnceWith('Unsubscribe on 250 records: Done');
        // The page shows what the run changed, and the run until the next visit.
        expect(reload).toHaveBeenCalledExactlyOnceWith({ except: ['queuedRuns'] });
        cleanup();
        announce.mockClear();
        reload.mockClear();
        await show([run({ isCancelled: true })]);
        expect(announce).not.toHaveBeenCalled();
        expect(reload).not.toHaveBeenCalled();
    });

    it('titles a run on no record with its label alone', async () => {
        await show([run({ label: 'Back up now', records: 0 })]);
        expect(screen.getByRole('progressbar', { name: 'Back up now' })).toBeTruthy();
    });

    it('polls while a run goes on in a panel that does not broadcast', async () => {
        await show([run()]);
        expect(poll.start).toHaveBeenCalled();
        cleanup();
        vi.clearAllMocks();

        await show([run()], { key: 'app' });
        expect(poll.start).not.toHaveBeenCalled();
        cleanup();

        await show([run({ progress: 100, isFinished: true })]);
        expect(poll.start).not.toHaveBeenCalled();
    });
});
