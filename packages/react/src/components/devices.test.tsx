// @vitest-environment jsdom
import type { DevicesState } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { Devices } from '@/components/devices';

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

it('lists the devices with their browser, system, address and last activity', () => {
    render(<Devices state={state} />);
    const section = screen.getByRole('group', { name: 'Devices' });
    expect(
        within(section)
            .getAllByRole('listitem')
            .map((row) => row.textContent),
    ).toEqual([
        'Safari on macOSThis device192.0.2.30',
        'Chrome on Android192.0.2.20 · Last active 5 minutes ago',
        'Unknown browser on LinuxLast active 9 minutes ago',
        'Unknown deviceLast active 1 hour ago',
    ]);
    expect(within(section).getByText('And 1 more device')).toBeTruthy();
});

it('logs the other devices out with the password', async () => {
    const visit = vi.spyOn(router, 'visit').mockImplementation(() => {});
    render(<Devices state={state} />);
    fireEvent.click(screen.getByRole('button', { name: 'Log out other devices' }));
    const dialog = screen.getByRole('dialog', { name: 'Log out your other devices?' });
    fireEvent.change(within(dialog).getByLabelText('Current password'), { target: { value: 'secret' } });
    fireEvent.click(within(dialog).getByRole('button', { name: 'Log out other devices' }));
    await waitFor(() => expect(visit).toHaveBeenCalledOnce());
    expect(visit.mock.calls[0]).toMatchObject([logoutUrl, { method: 'delete', data: { password: 'secret' } }]);
});

it('offers what the server can do: the button without a list, and a list without the button', () => {
    const { rerender } = render(<Devices state={{ logoutUrl }} />);
    expect(screen.queryByRole('list')).toBeNull();
    expect(screen.getByText('Log out every device but this one.')).toBeTruthy();
    rerender(<Devices state={{ items: state.items }} />);
    expect(screen.queryByRole('button', { name: 'Log out other devices' })).toBeNull();
});
