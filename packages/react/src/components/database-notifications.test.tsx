// @vitest-environment jsdom
import type { Action, DatabaseNotification } from '@halogenhq/core';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { DatabaseNotifications } from '@/components/database-notifications';
import { Sheet, SheetContent } from '@/components/ui/sheet';
import { useDatabaseNotifications } from '@/hooks/use-database-notifications';

vi.mock('@/hooks/use-database-notifications');

const link: Action = { name: 'view', label: 'Open the post', url: '/admin/posts/1', requiresConfirmation: false };
const stored = (actions?: Action[], readAt?: string): DatabaseNotification => ({
    id: 'n1',
    notification: { status: 'success', title: 'Published', body: 'Rust 2027 is out.', actions },
    createdAt: '2026-12-01T10:00:00Z',
    readAt,
});
const session = { mark: vi.fn(), remove: vi.fn(), markAllAsRead: vi.fn(), clear: vi.fn(), open: vi.fn() };

function draw(notifications: DatabaseNotification[], count = 1) {
    vi.mocked(useDatabaseNotifications).mockReturnValue({ ...session, notifications, count });
    render(
        <Sheet open>
            <SheetContent>
                <DatabaseNotifications open={false} onClose={() => {}} />
            </SheetContent>
        </Sheet>,
    );
}

beforeEach(() => void vi.clearAllMocks());
afterEach(cleanup);

it('links the title to the page that its actions open, and keeps the others as controls', () => {
    const file: Action = { ...link, name: 'file', label: 'Download', url: '/admin/file', openUrlInNewTab: true };
    draw([stored([file, link])]);
    const title = screen.getByRole('link', { name: 'Published', description: 'Open the post' });
    expect(title.getAttribute('href')).toBe('/admin/posts/1');
    expect(screen.getAllByRole('link').map((element) => element.textContent)).toEqual(['Published', 'Download']);
    session.open.mockImplementation((_target, _action, event) => event.preventDefault());
    fireEvent.click(title);
    expect(session.open).toHaveBeenCalledWith(
        expect.objectContaining({ id: 'n1' }),
        link,
        expect.anything(),
        undefined,
    );
});

it('names its icon buttons, describes them by the notification, and clears from the menu', () => {
    draw([stored()]);
    expect(screen.queryByRole('link')).toBeNull();
    const item = within(screen.getByRole('listitem'));
    fireEvent.click(item.getByRole('button', { name: 'Mark as read', description: /Published/ }));
    expect(session.mark).toHaveBeenCalledWith(expect.objectContaining({ id: 'n1' }), true);
    fireEvent.click(item.getByRole('button', { name: 'Remove', description: /Published/ }));
    expect(session.remove).toHaveBeenCalledOnce();

    expect(screen.queryByText('Clear all')).toBeNull();
    fireEvent.click(screen.getByRole('button', { name: 'More' }));
    fireEvent.click(screen.getByRole('menuitem', { name: 'Clear all' }));
    expect(session.clear).toHaveBeenCalledOnce();
});
