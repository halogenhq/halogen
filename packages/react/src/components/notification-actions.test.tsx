// @vitest-environment jsdom
import type { Action } from '@halogenhq/core';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { NotificationActions } from '@/components/notification-actions';

afterEach(cleanup);

const action = (name: string, label: string, url?: string): Action => ({
    name,
    label,
    requiresConfirmation: false,
    url,
});

describe('NotificationActions', () => {
    it('leaves out an action whose URL could run script', () => {
        render(
            <NotificationActions
                actions={[action('view', 'View', '/admin/posts/1'), action('open', 'Open', 'javascript:alert(1)')]}
            />,
        );
        expect(screen.getByRole('link', { name: 'View' }).getAttribute('href')).toBe('/admin/posts/1');
        expect(screen.queryByText('Open')).toBeNull();
    });

    it('opens a new tab when the action says so, and reports the action picked', () => {
        const onAction = vi.fn();
        const download = { ...action('download', 'Download', 'https://example.com/1'), shouldOpenUrlInNewTab: true };
        render(<NotificationActions actions={[download, action('later', 'Later')]} onAction={onAction} />);

        const link = screen.getByRole('link', { name: 'Download' });
        expect(link.getAttribute('target')).toBe('_blank');
        expect(link.getAttribute('rel')).toBe('noopener noreferrer');
        fireEvent.click(screen.getByRole('button', { name: 'Later' }));
        expect(onAction).toHaveBeenCalledWith(expect.objectContaining({ name: 'later' }), expect.anything());
    });

    it('renders nothing without an action to show', () => {
        const { container } = render(<NotificationActions actions={[action('x', 'X', 'javascript:x')]} />);
        expect(container.innerHTML).toBe('');
    });
});
