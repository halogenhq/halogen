// @vitest-environment jsdom
import type { Action, DatabaseNotification } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { fireEvent, screen, within } from '@testing-library/vue';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { computed, h } from 'vue';
import { cleanup, render, showPage } from '@/test/draw';
import DatabaseNotifications from '@/components/database-notifications/database-notifications.vue';
import { Sheet, SheetContent } from '@/components/ui/sheet';
import { useDatabaseNotifications } from '@/lib/use-database-notifications';

vi.mock('@/lib/use-database-notifications');

const link: Action = { name: 'view', label: 'Open the post', url: '/admin/posts/1', requiresConfirmation: false };
const stored = (actions?: Action[], readAt?: string): DatabaseNotification => ({
    id: 'n1',
    notification: { status: 'success', title: 'Published', body: 'Rust 2027 is out.', actions },
    createdAt: '2026-12-01T10:00:00Z',
    readAt,
});
const session = { mark: vi.fn(), remove: vi.fn(), markAllAsRead: vi.fn(), clear: vi.fn(), open: vi.fn() };

async function draw(notifications: DatabaseNotification[], count = 1) {
    vi.mocked(useDatabaseNotifications).mockReturnValue({
        ...session,
        notifications: computed(() => notifications),
        count: computed(() => count),
    });
    await render(() =>
        h(Sheet, { open: true }, () =>
            h(SheetContent, null, () => h(DatabaseNotifications, { open: false, onClose: () => {} })),
        ),
    );
}

beforeEach(() => {
    vi.clearAllMocks();
    showPage('/admin', { panel: { path: '/admin' } });
});
afterEach(cleanup);

it("shows every action by its label, in a group that the notification's title names", async () => {
    const file: Action = { ...link, name: 'file', label: 'Download', url: '/admin/file', openUrlInNewTab: true };
    await draw([stored([link, file])]);
    const actions = within(screen.getByRole('group', { name: /Published/ })).getAllByRole('link');
    expect(actions.map((element) => element.textContent)).toEqual(['Open the post', 'Download']);
    const visit = vi.spyOn(router, 'visit').mockImplementation(() => {});
    session.open.mockImplementation((_target, _action, event) => event.preventDefault());
    await fireEvent.click(actions[0]);
    expect(visit, 'the session opens it, once the notification is read').not.toHaveBeenCalled();
    expect(session.open).toHaveBeenCalledWith(
        expect.objectContaining({ id: 'n1' }),
        link,
        expect.anything(),
        undefined,
    );
});

it('names its icon buttons, describes them by the notification, and clears from the menu', async () => {
    await draw([stored()]);
    expect(screen.queryByRole('link')).toBeNull();
    const item = within(screen.getByRole('listitem'));
    await fireEvent.click(item.getByRole('button', { name: 'Mark as read', description: /Published/ }));
    expect(session.mark).toHaveBeenCalledWith(expect.objectContaining({ id: 'n1' }), true);
    await fireEvent.click(item.getByRole('button', { name: 'Remove', description: /Published/ }));
    expect(session.remove).toHaveBeenCalledOnce();

    expect(screen.queryByText('Clear all')).toBeNull();
    await fireEvent.click(screen.getByRole('button', { name: 'More' }));
    await fireEvent.click(screen.getByRole('menuitem', { name: 'Clear all' }));
    expect(session.clear).toHaveBeenCalledOnce();
});
