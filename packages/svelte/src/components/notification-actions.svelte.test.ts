// @vitest-environment jsdom
import type { Action } from '@halogenhq/core';
import { router } from '@inertiajs/svelte';
import { fireEvent, screen } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { tick, type ComponentProps } from 'svelte';
import NotificationActions from '@/components/notification-actions.svelte';
import { toast } from '@/lib/toast';
import { render } from '@/test/render';

vi.mock('@/lib/toast', async (original) => ({
    ...(await original<typeof import('@/lib/toast')>()),
    toast: vi.fn(() => Promise.resolve()),
}));

afterEach(() => void vi.restoreAllMocks());

const draw = (props: ComponentProps<typeof NotificationActions>) => render(NotificationActions, props);

const action = (name: string, label: string, url?: string): Action => ({
    name,
    label,
    requiresConfirmation: false,
    url,
});

describe('NotificationActions', () => {
    it('draws a link as a link, with a target as tall as a small button, in its colour or the primary text', async () => {
        draw({
            actions: [
                action('view', 'View', '/admin/posts/1'),
                { ...action('spam', 'Spam', '/admin/comments/7'), color: 'danger' },
            ],
        });
        const view = screen.getByRole('link', { name: 'View' });
        expect(view.classList).not.toContain('h-auto');
        expect(view.classList).toContain('text-primary-text');
        const spam = screen.getByRole('link', { name: 'Spam' });
        expect(spam.classList).toContain('color-danger');
        expect(spam.classList).not.toContain('text-primary-text');
    });

    it('fills a button in its colour, or outlines it', async () => {
        const track = { ...action('track', 'Track', '/admin/orders/1'), view: 'button' as const };
        draw({
            actions: [
                { ...track, color: 'danger' },
                { ...track, name: 'later', label: 'Later', color: 'danger', outlined: true },
                { ...track, name: 'plain', label: 'Plain' },
            ],
        });
        const classes = (name: string) => screen.getByRole('link', { name }).classList;
        expect(classes('Track')).toContain('bg-(--tone)');
        expect(classes('Later')).not.toContain('bg-(--tone)');
        expect(classes('Later')).toContain('color-danger');
        expect(classes('Plain')).not.toContain('color-danger');
    });

    it("visits the panel's own pages, those of a panel at the root too, and follows any other link", async () => {
        const visit = vi.spyOn(router, 'visit').mockImplementation(() => {});
        try {
            const props = $state({ actions: [action('view', 'View', '/posts/1')], panelPath: '' });
            draw(props);
            await fireEvent.click(screen.getByRole('link', { name: 'View' }));
            expect(visit).toHaveBeenCalledOnce();

            props.panelPath = '/admin';
            await tick();
            await fireEvent.click(screen.getByRole('link', { name: 'View' }));
            expect(visit).toHaveBeenCalledOnce();
        } finally {
            visit.mockRestore();
        }
    });

    it('leaves the visit to a callback that prevents it, as one that marks the notification as read first', async () => {
        const visit = vi.spyOn(router, 'visit').mockImplementation(() => {});
        draw({
            actions: [action('view', 'View', '/admin/posts/1')],
            panelPath: '/admin',
            onAction: (_action, event) => event.preventDefault(),
        });
        await fireEvent.click(screen.getByRole('link', { name: 'View' }));
        expect(visit).not.toHaveBeenCalled();
    });

    it('leaves out an action whose URL could run script', async () => {
        draw({ actions: [action('view', 'View', '/admin/posts/1'), action('open', 'Open', 'javascript:alert(1)')] });
        expect(screen.getByRole('link', { name: 'View' }).getAttribute('href')).toBe('/admin/posts/1');
        expect(screen.queryByText('Open')).toBeNull();
    });

    it('opens a new tab when the action says so, and reports the action picked and closes', async () => {
        const onAction = vi.fn();
        const onClose = vi.fn();
        const download = { ...action('download', 'Download', 'https://example.com/1'), openUrlInNewTab: true };
        draw({ actions: [download, action('later', 'Later')], onAction, onClose });

        const link = screen.getByRole('link', { name: 'Download' });
        expect(link.getAttribute('target')).toBe('_blank');
        expect(link.getAttribute('rel')).toBe('noopener noreferrer');
        await fireEvent.click(screen.getByRole('button', { name: 'Later' }));
        expect(onAction).toHaveBeenCalledWith(expect.objectContaining({ name: 'later' }), expect.anything());
        expect(onClose).toHaveBeenCalledOnce();
    });

    it("posts a run to the record action's endpoint, and closes the notification only when the action says so", async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        try {
            const onClose = vi.fn();
            const approve = { ...action('approve', 'Approve'), runUrl: '/admin/comments/7/actions/approve' };
            const spam = { ...action('spam', 'Spam'), runUrl: '/admin/comments/7/actions/spam', close: true };
            draw({ actions: [approve, spam], onClose });

            await fireEvent.click(screen.getByRole('button', { name: 'Approve' }));
            const options = expect.objectContaining({ preserveScroll: true });
            expect(post).toHaveBeenLastCalledWith('/admin/comments/7/actions/approve', {}, options);
            expect(onClose).not.toHaveBeenCalled();
            await fireEvent.click(screen.getByRole('button', { name: 'Spam' }));
            expect(post).toHaveBeenLastCalledWith('/admin/comments/7/actions/spam', {}, options);
            expect(onClose).toHaveBeenCalledOnce();

            // No form shows why the server refuses it.
            post.mock.lastCall?.[2]?.onError?.({ note: 'The note is required.' });
            expect(toast).toHaveBeenCalledExactlyOnceWith({ status: 'danger', title: 'The note is required.' });
        } finally {
            post.mockRestore();
        }
    });

    it('sends a run once the callback that marks the notification is done with it', async () => {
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
            draw({ actions: [approve], onAction, onClose });

            await fireEvent.click(screen.getByRole('button', { name: 'Approve' }));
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

    it('renders nothing without an action to show', async () => {
        const { container } = draw({ actions: [action('x', 'X', 'javascript:x')] });
        expect(container.textContent).toBe('');
    });
});
