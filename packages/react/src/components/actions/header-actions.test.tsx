// @vitest-environment jsdom
import { colorClass, type Action, type ActionView, type NavigationBadge, type Resource } from '@halogenhq/core';
import type { PrimaryChoice } from '@halogenhq/core/action-items';
import { usePage } from '@inertiajs/react';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { ActionTrigger } from '@/components/actions/action-trigger';
import { HeaderActions } from '@/components/actions/header-actions';
import { PageActionsRegion, PageDockProvider, PageHeader } from '@/components/patterns/page-header';
import { english } from '@/test/catalog';

const resource = {
    slug: 'posts',
    modelLabel: 'post',
    pluralModelLabel: 'posts',
    recordRouteKeyName: 'id',
    recordTitleAttribute: 'title',
} as unknown as Resource;

beforeEach(() => {
    vi.mocked(usePage).mockReturnValue({
        url: '/admin/posts?search=rust&sort=-title&page=3&per_page=25',
        props: { panel: { path: '/admin', locale: 'en', catalogUrl: english } },
    } as unknown as ReturnType<typeof usePage>);
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
    window.history.replaceState({}, '', '/');
});

describe("A page header's actions (U8)", () => {
    const edit: Action = { name: 'edit', label: 'Edit', requiresConfirmation: false };
    const publish: Action = { name: 'publish', label: 'Publish', color: 'success', requiresConfirmation: false };
    const archive: Action = { name: 'archive', label: 'Archive', requiresConfirmation: false };

    it('draws only the danger that an action declares, on the header and in its menus', async () => {
        const revoke: Action = { name: 'revoke', label: 'Revoke', requiresConfirmation: false };
        const pin: Action = { name: 'pin', label: 'Pin', color: 'info', requiresConfirmation: false };
        const drop: Action = { name: 'drop', label: 'Drop', color: 'danger', requiresConfirmation: true };
        render(
            <PageHeader
                title="Hello"
                actions={
                    <HeaderActions
                        resource={resource}
                        record={{ id: 1, title: 'Hello' }}
                        actions={[revoke, archive, { group: [pin, drop] }]}
                        states={{ revoke: { color: 'danger' }, archive: { color: 'warning' }, pin: {}, drop: {} }}
                        choice="none"
                    />
                }
            />,
        );
        const row = screen.getByRole('group', { name: 'Page actions' });
        const shown = within(row).getByRole('button', { name: 'Revoke' });
        expect(shown.dataset.halogenColor).toBe('danger');
        expect(shown.dataset.halogenButton).toBe('solid');
        expect(within(row).getByRole('button', { name: 'Archive' }).dataset.halogenColor).toBeUndefined();
        fireEvent.click(within(row).getByRole('button', { name: 'More' }));
        const menu = await screen.findByRole('menu');
        expect(within(menu).getByRole('menuitem', { name: 'Drop' }).dataset.variant).toBe('destructive');
        const item = within(menu).getByRole('menuitem', { name: 'Pin' });
        expect(item.dataset.variant).toBe('default');
        expect(item.className).not.toContain(colorClass('info', 'text'));
    });

    describe('on a phone', () => {
        beforeEach(() => void vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390));

        const row = () => screen.getByRole('group', { name: 'Page actions' });
        const controls = () =>
            [...row().querySelectorAll('button, a')]
                .filter((control) => !control.closest('[inert]'))
                .map((control) => control.getAttribute('aria-label') ?? control.textContent);
        const menuItems = async () => {
            fireEvent.click(within(row()).getByRole('button', { name: 'More' }));
            const menu = await screen.findByRole('menu');
            return within(menu)
                .getAllByRole('menuitem')
                .map((item) => item.textContent);
        };
        const header = (actions: Action[], choice: PrimaryChoice) => (
            <PageHeader
                title="Hello"
                actions={
                    <HeaderActions
                        resource={resource}
                        record={{ id: 1, title: 'Hello' }}
                        actions={actions}
                        states={{ edit: { url: '/admin/posts/1/edit' }, publish: {}, archive: {}, delete: {} }}
                        choice={choice}
                        controls={<button type="button">Discussion</button>}
                    />
                }
            />
        );

        it("docks a record's main action beside the others' menu, and leaves the page's controls by the title", async () => {
            render(
                <PageDockProvider>
                    {header([publish, archive, edit], 'edit')}
                    <PageActionsRegion />
                </PageDockProvider>,
            );
            expect(row().closest('[data-page-actions-bar]')).toBeTruthy();
            expect(screen.getByRole('button', { name: 'Discussion' }).closest('[data-page-actions-bar]')).toBeNull();
            expect(controls()).toEqual(['More', 'Publish']);
            expect(await menuItems()).toEqual(['Archive', 'Edit']);
        });
    });
});

describe('A badge that loads after the page', () => {
    const pending: Action = { name: 'pending', label: 'Pending', requiresConfirmation: false, countBadge: true };

    function page(url: string, actionBadges?: Record<string, NavigationBadge>) {
        vi.mocked(usePage).mockReturnValue({
            url,
            props: { panel: { path: '/admin', locale: 'en', catalogUrl: english }, actionBadges },
        } as unknown as ReturnType<typeof usePage>);
    }

    function trigger(action = pending, view: ActionView = 'button') {
        return <ActionTrigger action={action} state={{}} view={view} running={false} onRun={() => {}} />;
    }

    function count() {
        return screen.getByRole('button', { name: /^Pending/ }).lastElementChild as HTMLElement;
    }

    it("shows the last one while the list's next visit loads its own, and not on another page", () => {
        page('/admin/comments', { pending: { label: '40' } });
        const { rerender } = render(trigger());
        page('/admin/comments?tab=spam');
        rerender(trigger());
        expect(count().textContent).toBe('40');
        page('/admin/comments?tab=spam', { pending: { label: '39' } });
        rerender(trigger());
        expect(count().textContent).toBe('39');
        page('/admin/posts');
        rerender(trigger());
        expect(count().getAttribute('aria-hidden')).toBe('true');
    });

    it('gives up its room when the server has none, or shows the fixed one', () => {
        page('/admin/comments', {});
        const { rerender } = render(trigger());
        expect(count().textContent).toBe('Pending');
        rerender(trigger({ ...pending, badge: { label: 'New' } }));
        expect(count().textContent).toBe('New');
    });

    it('shows on an icon button once it loads', () => {
        page('/admin/comments');
        const { rerender } = render(trigger({ ...pending, icon: 'pencil' }, 'iconButton'));
        expect(count().tagName.toLowerCase()).toBe('svg');
        page('/admin/comments', { pending: { label: '40' } });
        rerender(trigger({ ...pending, icon: 'pencil' }, 'iconButton'));
        expect(count().textContent).toBe('40');
    });
});
