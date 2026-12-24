// @vitest-environment jsdom
import { router } from '@inertiajs/core';
import type { Page, ReloadOptions } from '@inertiajs/core';
import { screen, waitFor } from '@testing-library/svelte';
import { announce } from '@ui-sdk/core';
import { afterEach, expect, it, vi } from 'vitest';
import NotificationBell from '@/components/database-notifications-trigger/notification-bell.svelte';
import { render } from '@/test/render';

vi.mock(import('@ui-sdk/core'), async (original) => ({ ...(await original()), announce: vi.fn() }));

afterEach(() => vi.restoreAllMocks());

const answer = (count: number) => ({ props: { unreadDatabaseNotificationsCount: count } }) as unknown as Page;

it('reads out a rise that a poll finds, once its page has shown', async () => {
    const poll = vi.spyOn(router, 'poll');
    const props = { settings: { pollingInterval: 30_000 }, placement: 'topbar', count: 0 } as const;
    const { rerender } = render(NotificationBell, props as never);
    const reload = poll.mock.calls[0][1] as () => ReloadOptions;

    // Inertia shows the page before it calls `onSuccess`.
    const rise = reload();
    await rerender({ count: 1 });
    await rise.onSuccess!(answer(1));
    expect(announce).toHaveBeenCalledExactlyOnceWith('You have 1 unread notification');

    await reload().onSuccess!(answer(1));
    expect(announce).toHaveBeenCalledOnce();
});

it("names the drawer by its title once the drawer's code takes its placeholder's place", async () => {
    vi.spyOn(router, 'reload').mockImplementation(() => {});
    const props = { settings: { pollingInterval: null }, placement: 'topbar', count: 3 };
    render(NotificationBell, props as never);
    screen.getByRole('button', { name: 'Notifications, 3 unread' }).click();
    await screen.findByText('Loading notifications…');
    await waitFor(() => expect(screen.getByRole('dialog', { name: 'Notifications' })).toBeTruthy());
});
