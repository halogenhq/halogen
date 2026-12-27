// @vitest-environment jsdom
import type { DevicesState } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { fireEvent, screen, waitFor, within } from '@testing-library/vue';
import { afterEach, expect, it, vi } from 'vitest';
import { h } from 'vue';
import Devices from '@/components/devices.vue';
import { cleanup, render } from '@/test/draw';

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

const logoutUrl = 'http://localhost/admin/forge/devices';
const ago = (minutes: number) => new Date(Date.now() - minutes * 60_000).toISOString();

const state: DevicesState = {
    logoutUrl,
    items: [
        {
            isCurrent: true,
            lastActiveAt: ago(0),
            browser: 'Safari',
            system: 'macOS',
            kind: 'desktop',
            ipAddress: '192.0.2.30',
        },
        {
            isCurrent: false,
            lastActiveAt: ago(5),
            browser: 'Chrome',
            system: 'Android',
            kind: 'mobile',
            ipAddress: '192.0.2.20',
        },
        { isCurrent: false, lastActiveAt: ago(9), system: 'Linux', kind: 'desktop' },
        { isCurrent: false, lastActiveAt: ago(60) },
    ],
    more: 1,
};

const textOf = (element: Element) => element.textContent?.replaceAll(/\s+/g, ' ').trim();

it('lists the devices with their browser, system, address and last activity', async () => {
    await render(() => h(Devices, { state }));
    const section = screen.getByRole('group', { name: 'Devices' });
    expect(within(section).getAllByRole('listitem').map(textOf)).toEqual([
        'Safari on macOS This device192.0.2.30',
        'Chrome on Android 192.0.2.20 · Last active 5 minutes ago',
        'Unknown browser on Linux Last active 9 minutes ago',
        'Unknown device Last active 1 hour ago',
    ]);
    expect(within(section).getByText('And 1 more device')).toBeTruthy();
});

it('logs the other devices out with the password', async () => {
    const visit = vi.spyOn(router, 'visit').mockImplementation(() => {});
    await render(() => h(Devices, { state }));
    await fireEvent.click(screen.getByRole('button', { name: 'Log out other devices' }));
    const dialog = await screen.findByRole('dialog', { name: 'Log out your other devices?' });
    await fireEvent.update(within(dialog).getByLabelText('Current password'), 'secret');
    await fireEvent.click(within(dialog).getByRole('button', { name: 'Log out other devices' }));
    await waitFor(() => expect(visit).toHaveBeenCalledOnce());
    expect(visit.mock.calls[0]).toMatchObject([logoutUrl, { method: 'delete', data: { password: 'secret' } }]);
});

it('offers what the server can do: the button without a list, and a list without the button', async () => {
    const { rerender } = await render(() => h(Devices, { state: { logoutUrl } }));
    expect(screen.queryByRole('list')).toBeNull();
    expect(screen.getByText('Log out every device but this one.')).toBeTruthy();
    await rerender(() => h(Devices, { state: { items: state.items } }));
    expect(screen.queryByRole('button', { name: 'Log out other devices' })).toBeNull();
});
