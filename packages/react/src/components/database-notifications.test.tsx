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

it("shows every action by its label, in a group that the notification's title names", () => {
    const file: Action = { ...link, name: 'file', label: 'Download', url: '/admin/file', openUrlInNewTab: true };
    draw([stored([link, file])]);
    const actions = within(screen.getByRole('group', { name: /Published/ })).getAllByRole('link');
    expect(actions.map((element) => element.textContent)).toEqual(['Open the post', 'Download']);
    session.open.mockImplementation((_target, _action, event) => event.preventDefault());
    fireEvent.click(actions[0]);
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
