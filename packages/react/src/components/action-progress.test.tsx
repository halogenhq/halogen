// @vitest-environment jsdom
import type { QueuedRun } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import translations from '../../../../crates/halogen/resources/lang/en.json';
import { ActionProgress } from '@/components/action-progress';

const page = vi.hoisted(() => ({ props: {} as Record<string, unknown> }));
const poll = vi.hoisted(() => ({ start: vi.fn(), stop: vi.fn() }));

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: () => page,
    usePoll: () => poll,
}));

function show(runs: QueuedRun[], broadcasting: unknown = null) {
    page.props = { panel: { locale: 'en', broadcasting }, translations, queuedRuns: runs };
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
