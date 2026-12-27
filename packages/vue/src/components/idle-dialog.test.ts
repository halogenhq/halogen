// @vitest-environment jsdom
import { followPage, holdUnsavedForm } from '@halogenhq/core';
import { HttpNetworkError } from '@inertiajs/core';
import { http, router } from '@inertiajs/vue3';
import { fireEvent, screen } from '@testing-library/vue';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { h } from 'vue';
import IdleDialog from '@/components/idle-dialog.vue';
import IdlePrompt from '@/components/idle-prompt.vue';
import { english } from '@/test/catalog';
import { act, cleanup, render, showPage } from '@/test/draw';

const LIMIT = 900;
const client = http.getClient();
let secondsLeft: number;
let isOnline: boolean;
let sent: string[];
let stop: () => void;

function show(shown: object) {
    const panel = { path: '/admin', locale: 'en', catalogUrl: english, ...shown };
    showPage('/admin', { panel });
    document.dispatchEvent(new CustomEvent('inertia:navigate', { detail: { page: { props: { panel } } } }));
}
const pass = (seconds: number) => act(() => vi.advanceTimersByTimeAsync(seconds * 1000));

beforeEach(() => {
    vi.useFakeTimers();
    vi.stubGlobal(
        'BroadcastChannel',
        class extends EventTarget {
            postMessage() {}
            close() {}
        },
    );
    [secondsLeft, isOnline, sent] = [58, true, []];
    http.setClient({
        request: async ({ method, url }) => {
            sent.push(`${method} ${url}`);
            if (!isOnline) throw new HttpNetworkError('offline');
            return { status: 200, data: method === 'get' ? JSON.stringify({ secondsLeft }) : '', headers: {} };
        },
    });
    stop = followPage();
    show({ idleTimeout: LIMIT, reportsActivity: true });
});

afterEach(() => {
    cleanup();
    stop();
    http.setClient(client);
    vi.useRealTimers();
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
});

it('warns a minute before the logout, and stays logged in by its first answer', async () => {
    await render(() => h(IdleDialog));
    await pass(LIMIT - 61);
    expect(screen.queryByRole('alertdialog')).toBeNull();
    await pass(1);
    expect(screen.getByRole('alertdialog', { name: 'Still there?' }).textContent).toContain(
        "You'll be logged out in 58 seconds.",
    );
    expect(screen.queryByText(/Changes you haven't saved/)).toBeNull();
    const stay = screen.getByRole('button', { name: 'Stay logged in' });
    await pass(1);
    expect(document.activeElement).toBe(stay);

    await fireEvent.click(stay);
    await pass(1);
    expect(sent).toEqual(['get /admin/idle', 'post /admin/idle']);
    expect(screen.queryByRole('alertdialog')).toBeNull();
});

it('tells of unsaved changes, and reads the time out once more at twenty seconds', async () => {
    const release = holdUnsavedForm();
    await render(() => h(IdleDialog));
    await pass(LIMIT - 60);
    expect(screen.getByRole('alertdialog').textContent).toContain("Changes you haven't saved will be lost.");
    const status = screen.getByRole('status', { hidden: true });
    expect(status.textContent).toBe('');
    await pass(38);
    expect(status.textContent).toBe("You'll be logged out in 20 seconds.");
    await pass(5);
    expect(status.textContent).toBe("You'll be logged out in 20 seconds.");
    release();
});

it('logs out', async () => {
    const post = vi.spyOn(router, 'post').mockImplementation(() => {});
    await render(() => h(IdleDialog));
    await pass(LIMIT - 60);
    await fireEvent.click(screen.getByRole('button', { name: 'Log out' }));
    expect(post).toHaveBeenCalledExactlyOnceWith('/admin/logout', {}, expect.anything());
});

it('covers the page while it waits for the server after a sleep', async () => {
    await render(() => h(IdleDialog));
    isOnline = false;
    vi.setSystemTime(Date.now() + 600_000);
    await pass(1);
    expect(screen.getByRole('alertdialog', { name: "Checking that you're still logged in" })).toBeTruthy();
    isOnline = true;
    secondsLeft = 300;
    await pass(5);
    expect(screen.queryByRole('alertdialog')).toBeNull();
});

it('loads nothing on a panel that no limit counts for', async () => {
    show({});
    await render(() => h(IdlePrompt));
    await pass(LIMIT);
    expect(sent).toEqual([]);
});
