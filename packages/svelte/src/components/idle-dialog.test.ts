// @vitest-environment jsdom
import { followPage, holdUnsavedForm } from '@halogenhq/core';
import { HttpNetworkError } from '@inertiajs/core';
import { http, router } from '@inertiajs/svelte';
import { screen } from '@testing-library/svelte';
import { flushSync } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import IdleDialog from '@/components/idle-dialog.svelte';
import IdlePrompt from '@/components/idle-prompt.svelte';
import { english } from '@/test/catalog';
import { fireEvent, textOf } from '@/test/events';
import { page } from '@/test/page.svelte';
import { render } from '@/test/render';

const LIMIT = 900;
const client = http.getClient();
let secondsLeft: number;
let isOnline: boolean;
let sent: string[];
let stop: () => void;

function show(shown: object) {
    const panel = { path: '/admin', locale: 'en', catalogUrl: english, ...shown };
    Object.assign(page.props, { panel });
    document.dispatchEvent(new CustomEvent('inertia:navigate', { detail: { page: { props: { panel } } } }));
}

async function pass(seconds: number) {
    await vi.advanceTimersByTimeAsync(seconds * 1000);
    flushSync();
}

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
    stop();
    http.setClient(client);
    vi.useRealTimers();
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
});

it('warns a minute before the logout, and stays logged in by its first answer', async () => {
    render(IdleDialog);
    await pass(LIMIT - 61);
    expect(screen.queryByRole('alertdialog')).toBeNull();
    await pass(1);
    expect(textOf(screen.getByRole('alertdialog', { name: 'Still there?' }))).toContain(
        "You'll be logged out in 58 seconds.",
    );
    expect(screen.queryByText(/Changes you haven't saved/)).toBeNull();
    const stay = screen.getByRole('button', { name: 'Stay logged in' });
    await pass(1);
    expect(document.activeElement).toBe(stay);

    fireEvent.click(stay);
    await pass(1);
    expect(sent).toEqual(['get /admin/idle', 'post /admin/idle']);
    expect(screen.queryByRole('alertdialog')).toBeNull();
});

it('tells of unsaved changes, and reads the time out once more at twenty seconds', async () => {
    const release = holdUnsavedForm();
    render(IdleDialog);
    await pass(LIMIT - 60);
    expect(textOf(screen.getByRole('alertdialog'))).toContain("Changes you haven't saved will be lost.");
    const status = screen.getByRole('status', { hidden: true });
    expect(textOf(status)).toBe('');
    await pass(38);
    expect(textOf(status)).toBe("You'll be logged out in 20 seconds.");
    await pass(5);
    expect(textOf(status)).toBe("You'll be logged out in 20 seconds.");
    release();
});

it('logs out', async () => {
    const post = vi.spyOn(router, 'post').mockImplementation(() => {});
    render(IdleDialog);
    await pass(LIMIT - 60);
    fireEvent.click(screen.getByRole('button', { name: 'Log out' }));
    expect(post).toHaveBeenCalledExactlyOnceWith('/admin/logout', {}, expect.anything());
});

it('covers the page while it waits for the server after a sleep', async () => {
    render(IdleDialog);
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
    render(IdlePrompt);
    await pass(LIMIT);
    expect(sent).toEqual([]);
});
