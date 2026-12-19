import { describe, expect, it, vi } from 'vitest';
import {
    coverWindowBottom,
    openDatabaseNotifications,
    subscribeToDatabaseNotificationsOpen,
    subscribeToWindowBottom,
    toastPlacement,
} from './toast';
import { failed } from './writes';
import type { Page } from '@inertiajs/core';

describe('toastPlacement', () => {
    it('puts the toasts at the bottom end unless the panel says otherwise', () => {
        expect(toastPlacement()).toEqual({ side: 'bottom', align: 'end' });
        expect(toastPlacement('top-center')).toEqual({ side: 'top', align: 'center' });
        expect(toastPlacement('bottom-start')).toEqual({ side: 'bottom', align: 'start' });
    });

    it("drops a phone's toasts from the top while a layer covers the window's bottom, until the last one closes", () => {
        const changed = vi.fn();
        const unsubscribe = subscribeToWindowBottom(changed);
        const sheet = coverWindowBottom();
        const drawer = coverWindowBottom();
        expect(toastPlacement('bottom-end', { phone: true })).toEqual({ side: 'top', align: 'end' });
        expect(toastPlacement('bottom-end')).toEqual({ side: 'bottom', align: 'end' });
        sheet();
        sheet();
        expect(toastPlacement('bottom-end', { phone: true }).side).toBe('top');
        drawer();
        expect(toastPlacement('bottom-end', { phone: true }).side).toBe('bottom');
        expect(changed).toHaveBeenCalledTimes(4);
        unsubscribe();
    });
});

describe('openDatabaseNotifications', () => {
    it('opens the drawer that listens, until it stops listening', () => {
        const open = vi.fn();
        const unsubscribe = subscribeToDatabaseNotificationsOpen(open);
        openDatabaseNotifications();
        expect(open).toHaveBeenCalledTimes(1);
        unsubscribe();
        openDatabaseNotifications();
        expect(open).toHaveBeenCalledTimes(1);
    });
});

describe('failed', () => {
    const page = (flash: Page['flash']) => ({ flash }) as Page;

    it('takes a danger toast among the toasts that a write flashed for a failure', () => {
        expect(
            failed(
                page({
                    toasts: [
                        { title: 'Sent', status: 'info' },
                        { title: 'Gone', status: 'danger' },
                    ],
                }),
            ),
        ).toBe(true);
        expect(failed(page({ toasts: [{ title: 'Saved', status: 'success' }] }))).toBe(false);
        expect(failed(page({}))).toBe(false);
    });
});
