// @vitest-environment jsdom
import { queuedRuns, type QueuedRun } from '@halogenhq/core';
import { router } from '@inertiajs/svelte';
import { settle } from '@ui-sdk/core/testing';
import { fireEvent, screen, within } from '@testing-library/svelte';
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import { QueuedRuns, RunningList } from '@/components/queued-runs';
import Toaster, { toaster } from '@/components/toaster.svelte';
import { english } from '@/test/catalog';
import { cleanup, showPage } from '@/test/draw.svelte';
import { page } from '@/test/page.svelte';
import { render } from '@/test/render';

const poll = vi.hoisted(() => ({ start: vi.fn(), stop: vi.fn() }));

// The browser tells whether the socket is open.
const socket = vi.hoisted(() => ({ isLost: false }));

vi.mock('@halogenhq/core', async (original) => ({
    ...(await original<typeof import('@halogenhq/core')>()),
    isSocketLost: () => socket.isLost,
}));

vi.mock('@inertiajs/svelte', async (original) => ({
    ...(await original<typeof import('@inertiajs/svelte')>()),
    usePage: () => page,
    usePoll: () => poll,
}));

const run = (overrides: Partial<QueuedRun> = {}): QueuedRun => ({
    id: 'run-1',
    label: 'Unsubscribe',
    records: 250,
    progress: 40,
    isCancelled: false,
    isWaiting: false,
    cancelUrl: '/admin/queued-runs/run-1',
    ...overrides,
});
const ended = run({ cancelUrl: undefined, notification: { status: 'success', title: 'Unsubscribe: done for 250' } });

async function show(runs: QueuedRun[], isLive = false) {
    showPage('/admin', { queuedRuns: runs });
    Object.assign(page, { liveProps: isLive ? { queuedRuns: {} } : {} });
    render(QueuedRuns);
    render(RunningList);
    render(Toaster);
    await settle();
}

async function reload(runs: QueuedRun[]) {
    page.props = { ...page.props, queuedRuns: runs };
    await settle();
}

beforeAll(() => {
    // The `Toaster` reads the panel's messages from the visit that showed the page.
    document.dispatchEvent(
        new CustomEvent('inertia:navigate', {
            detail: { page: { props: { panel: { locale: 'en', catalogUrl: english } } } },
        }),
    );
});

beforeEach(() => {
    sessionStorage.clear();
    vi.spyOn(router, 'reload').mockImplementation(() => {});
});

afterEach(async () => {
    toaster.dismiss();
    queuedRuns.follow([], { t: String, panel: {}, toast: vi.fn(), dismissToast: vi.fn() });
    await settle();
    cleanup();
    vi.clearAllMocks();
    socket.isLost = false;
});

const toastOf = async (title: string) => {
    const named = await screen.findByText(title, {
        selector: '[data-slot="toast-title"], [data-slot="toast-title"] *',
    });
    return within(named.closest('[data-halogen-toast]') as HTMLElement);
};

describe('QueuedRuns', () => {
    it('follows a run in one toast to its end', async () => {
        const remove = vi.spyOn(router, 'delete').mockImplementation(() => {});
        await show([run()]);
        const toast = await toastOf('Unsubscribe on 250 records');
        const progress = () => toast.getByRole('progressbar').getAttribute('aria-valuenow');
        expect(progress()).toBe('40');
        await reload([run({ progress: 80 })]);
        expect(progress()).toBe('80');

        await fireEvent.click(toast.getByRole('button', { name: 'Cancel' }));
        expect(remove).toHaveBeenCalledOnce();
        expect(progress()).toBe('80');

        await reload([ended]);
        const told = await toastOf('Unsubscribe: done for 250');
        expect(told.queryByRole('progressbar')).toBeNull();
        expect(toaster.toasts()).toHaveLength(1);
    });

    it('lists the runs that go on, each with its Cancel', async () => {
        const remove = vi.spyOn(router, 'delete').mockImplementation(() => {});
        await show([run({ label: 'Back up now', records: 0, progress: undefined }), { ...ended, id: 'b' }]);
        const list = within(screen.getByRole('list', { name: 'Running in the background' }));
        expect(list.getAllByRole('listitem')).toHaveLength(1);
        expect(list.getByText('Back up now')).toBeTruthy();
        // Nothing measures it, so no bar pretends to.
        expect(list.queryByRole('progressbar')).toBeNull();
        await fireEvent.click(list.getByRole('button', { name: 'Cancel Back up now' }));
        expect(remove).toHaveBeenCalledOnce();
    });

    it('says that a run waits for the queue', async () => {
        await show([run({ progress: undefined, isWaiting: true })]);
        const toast = await toastOf('Unsubscribe on 250 records');
        expect(toast.getByText('Waiting in the queue')).toBeTruthy();
        const list = within(screen.getByRole('list', { name: 'Running in the background' }));
        expect(list.getByText('Waiting in the queue')).toBeTruthy();
    });

    it('polls while a run goes on that no open socket brings', async () => {
        await show([run()]);
        expect(poll.start).toHaveBeenCalled();
        cleanup();
        poll.start.mockClear();
        await show([run()], true);
        cleanup();
        await show([ended]);
        expect(poll.start).not.toHaveBeenCalled();
        cleanup();
        socket.isLost = true;
        await show([run()], true);
        expect(poll.start).toHaveBeenCalled();
    });
});
