// @vitest-environment jsdom
import type { QueuedRun } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { ActionProgress } from '@/components/action-progress';
import { toast } from '@/lib/toast';
import { english } from '@/test/catalog';

const page = vi.hoisted(() => ({ props: {} as Record<string, unknown> }));
const announce = vi.hoisted(() => vi.fn());
const poll = vi.hoisted(() => ({ start: vi.fn(), stop: vi.fn() }));

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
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

function show(runs: QueuedRun[], broadcasting: unknown = null) {
    page.props = { panel: { locale: 'en', catalogUrl: english, broadcasting }, queuedRuns: runs };
    return render(<ActionProgress />);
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
    it('shows nothing without a run', () => {
        const { container } = show([]);
        expect(container.innerHTML).toBe('');
    });

    it("shows a run's progress and cancels it", () => {
        const remove = vi.spyOn(router, 'delete').mockImplementation(() => {});
        show([run()]);
        const bar = screen.getByRole('progressbar', { name: 'Unsubscribe on 250 records' });
        expect(bar.getAttribute('aria-valuenow')).toBe('40');
        expect(bar.getAttribute('aria-valuetext')).toBe('40% done');
        expect(screen.getByText('40% done')).toBeTruthy();

        fireEvent.click(screen.getByRole('button', { name: 'Cancel Unsubscribe' }));
        expect(remove).toHaveBeenCalledWith(
            '/admin/queued-runs/run-1',
            expect.objectContaining({ only: ['queuedRuns'] }),
        );
    });

    it('says how a run ended, with nothing left to cancel', () => {
        show([run({ id: 'a', progress: 100, isFinished: true }), run({ id: 'b', isCancelled: true })]);
        expect(screen.getByText('Done')).toBeTruthy();
        expect(screen.getByText('Cancelled')).toBeTruthy();
        expect(screen.queryByRole('button')).toBeNull();
    });

    it('tries an import that stopped again', () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const retryUrl = '/admin/subscribers/imports/retry/01JQ0000000000000000000000';
        show([run({ label: 'Import Subscribers', isCancelled: true, retryUrl })]);
        expect(screen.getByText('Stopped')).toBeTruthy();

        fireEvent.click(screen.getByRole('button', { name: 'Try Import Subscribers again' }));
        expect(post).toHaveBeenCalledWith(retryUrl, {}, expect.objectContaining({ preserveScroll: true }));

        // No form shows why the server refuses it.
        const title = 'Your last import here is still running. Import this file once it has finished.';
        post.mock.calls[0]?.[2]?.onError?.({ file: title });
        expect(toast).toHaveBeenCalledExactlyOnceWith({ status: 'danger', title });
    });

    it('says that a run ended once, as it ends, and nothing of one that had ended', () => {
        const reload = vi.spyOn(router, 'reload').mockImplementation(() => {});
        const { rerender } = show([run()]);
        expect(announce).not.toHaveBeenCalled();
        page.props = { ...page.props, queuedRuns: [run({ progress: 100, isFinished: true })] };
        rerender(<ActionProgress />);
        expect(announce).toHaveBeenCalledExactlyOnceWith('Unsubscribe on 250 records: Done');
        // The page shows what the run changed, and the run until the next visit.
        expect(reload).toHaveBeenCalledExactlyOnceWith({ except: ['queuedRuns'] });
        cleanup();
        announce.mockClear();
        reload.mockClear();
        show([run({ isCancelled: true })]);
        expect(announce).not.toHaveBeenCalled();
        expect(reload).not.toHaveBeenCalled();
    });

    it('titles a run on no record with its label alone', () => {
        show([run({ label: 'Back up now', records: 0 })]);
        expect(screen.getByRole('progressbar', { name: 'Back up now' })).toBeTruthy();
    });

    it('polls while a run goes on in a panel that does not broadcast', () => {
        show([run()]);
        expect(poll.start).toHaveBeenCalled();
        cleanup();
        vi.clearAllMocks();

        show([run()], { key: 'app' });
        expect(poll.start).not.toHaveBeenCalled();
        cleanup();

        show([run({ progress: 100, isFinished: true })]);
        expect(poll.start).not.toHaveBeenCalled();
    });
});
