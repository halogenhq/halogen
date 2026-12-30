// @vitest-environment jsdom
import type { Action } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { NotificationActions } from '@/components/notification-actions';

vi.mock('@/lib/toast', async (original) => ({
    ...(await original<typeof import('@/lib/toast')>()),
    toast: vi.fn(() => Promise.resolve()),
}));

afterEach(cleanup);

const action = (name: string, label: string, url?: string): Action => ({
    name,
    label,
    requiresConfirmation: false,
    url,
});

describe('NotificationActions', () => {
    it('draws a link in its colour', () => {
        render(
            <NotificationActions
                actions={[
                    action('view', 'View', '/admin/posts/1'),
                    { ...action('spam', 'Spam', '/admin/comments/7'), color: 'danger' },
                ]}
            />,
        );
        const spam = screen.getByRole('link', { name: 'Spam' });
        expect(spam.classList).toContain('color-danger');
    });

    it('fills a button in its colour, or outlines it', () => {
        const track = { ...action('track', 'Track', '/admin/orders/1'), view: 'button' as const };
        render(
            <NotificationActions
                actions={[
                    { ...track, color: 'danger' },
                    { ...track, name: 'later', label: 'Later', color: 'danger', outlined: true },
                    { ...track, name: 'plain', label: 'Plain' },
                ]}
            />,
        );
        const classes = (name: string) => screen.getByRole('link', { name }).classList;
        expect(classes('Track')).toContain('bg-(--tone)');
        expect(classes('Later')).not.toContain('bg-(--tone)');
        expect(classes('Later')).toContain('color-danger');
        expect(classes('Plain')).not.toContain('color-danger');
    });

    it('sends a run once the callback that marks the notification is done with it', () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        try {
            let marked: (() => void) | undefined;
            const onAction = vi.fn((_action: Action, _event: unknown, run?: () => void) => {
                marked = run;
            });
            const onClose = vi.fn();
            const approve = {
                ...action('approve', 'Approve'),
                runUrl: '/admin/comments/7/actions/approve',
                markAsRead: true,
            };
            render(<NotificationActions actions={[approve]} onAction={onAction} onClose={onClose} />);

            fireEvent.click(screen.getByRole('button', { name: 'Approve' }));
            expect(onAction).toHaveBeenCalledWith(
                expect.objectContaining({ name: 'approve' }),
                expect.anything(),
                expect.any(Function),
            );
            expect(post).not.toHaveBeenCalled();
            expect(onClose).not.toHaveBeenCalled();
            marked?.();
            expect(post).toHaveBeenCalledWith(
                '/admin/comments/7/actions/approve',
                {},
                expect.objectContaining({ preserveScroll: true }),
            );
        } finally {
            post.mockRestore();
        }
    });
});
