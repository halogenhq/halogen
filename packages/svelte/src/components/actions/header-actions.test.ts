// @vitest-environment jsdom
import { colorClass, type Action, type ActionView, type NavigationBadge, type Resource } from '@halogenhq/core';
import type { PrimaryChoice } from '@halogenhq/core/action-items';
import { fireEvent, screen, within } from '@testing-library/svelte';
import { tick } from 'svelte';
import { act, box, cleanup, render, showPage } from '@/test/draw.svelte';
import { textOf } from '@/test/events';
import { component, part } from '@/test/parts';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { ActionTrigger } from '@/components/actions/action-trigger';
import { HeaderActions } from '@/components/actions/header-actions';
import { PageActionsRegion, PageDockProvider, PageHeader, useIsDocked } from '@/components/patterns/page-header';
import { english } from '@/test/catalog';

const resource = {
    slug: 'posts',
    modelLabel: 'post',
    pluralModelLabel: 'posts',
    recordRouteKeyName: 'id',
    recordTitleAttribute: 'title',
} as unknown as Resource;

beforeEach(() => {
    showPage('/admin/posts?search=rust&sort=-title&page=3&per_page=25', {
        panel: { path: '/admin', locale: 'en', catalogUrl: english },
    });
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
        await render(() =>
            part(
                PageHeader,
                { title: 'Hello' },
                {
                    actions: () =>
                        part(HeaderActions, {
                            resource,
                            record: { id: 1, title: 'Hello' },
                            actions: [revoke, archive, { group: [pin, drop] }],
                            states: { revoke: { color: 'danger' }, archive: { color: 'warning' }, pin: {}, drop: {} },
                            choice: 'none',
                        }),
                },
            ),
        );
        const row = screen.getByRole('group', { name: 'Page actions' });
        const shown = within(row).getByRole('button', { name: 'Revoke' });
        expect(shown.dataset.halogenColor).toBe('danger');
        expect(shown.dataset.halogenButton).toBe('solid');
        expect(within(row).getByRole('button', { name: 'Archive' }).dataset.halogenColor).toBeUndefined();
        await fireEvent.click(within(row).getByRole('button', { name: 'More' }));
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
                .filter((control) => !control.closest('[data-overflow]'))
                .map((control) => control.getAttribute('aria-label') ?? textOf(control));
        const menuItems = async () => {
            await fireEvent.click(within(row()).getByRole('button', { name: 'More' }));
            const menu = await screen.findByRole('menu');
            return within(menu)
                .getAllByRole('menuitem')
                .map((item) => textOf(item));
        };
        const header = (actions: Action[], choice: PrimaryChoice) =>
            part(
                PageHeader,
                { title: 'Hello' },
                {
                    actions: () =>
                        part(
                            HeaderActions,
                            {
                                resource,
                                record: { id: 1, title: 'Hello' },
                                actions,
                                states: { edit: { url: '/admin/posts/1/edit' }, publish: {}, archive: {}, delete: {} },
                                choice,
                            },
                            { controls: () => part('button', { type: 'button' }, 'Discussion') },
                        ),
                },
            );

        it("docks a record's main action beside the others' menu, and leaves the page's controls by the title", async () => {
            await render(() =>
                part(PageDockProvider, null, () => [header([publish, archive, edit], 'edit'), part(PageActionsRegion)]),
            );
            expect(row().closest('[data-page-actions-bar]')).toBeTruthy();
            expect(screen.getByRole('button', { name: 'Discussion' }).closest('[data-page-actions-bar]')).toBeNull();
            expect(controls()).toEqual(['More', 'Publish']);
            expect(await menuItems()).toEqual(['Archive', 'Edit']);
        });

        it('docks two holders at once, and lets go once both have', async () => {
            const shown = box([publish, archive]);
            const both = () => shown.current.map((action) => header([action], 'edit'));
            await render(() => part(PageDockProvider, null, () => [both(), part(PageActionsRegion)]));
            const bars = () => document.querySelectorAll('[data-page-actions-bar] [role="group"]');
            const docked = bars().length;
            expect(docked).toBeGreaterThan(0);
            await act(() => (shown.current = [archive]));
            expect(bars()).toHaveLength(0);
        });

        it('stays docked while the actions move to another place', async () => {
            const Page = component(() => {
                const docked = useIsDocked();
                const actions = () => header([publish, archive], 'edit');
                return () => (docked.current ? actions() : part('section', null, actions));
            });
            await render(() => part(PageDockProvider, null, () => [part(Page), part(PageActionsRegion)]));
            await tick();
            expect(row().closest('[data-page-actions-bar]')).toBeTruthy();
            expect(document.querySelector('section')).toBeNull();
        });
    });
});

describe('A badge that loads after the page', () => {
    const pending: Action = { name: 'pending', label: 'Pending', requiresConfirmation: false, countBadge: true };

    function page(url: string, actionBadges?: Record<string, NavigationBadge>) {
        showPage(url, { panel: { path: '/admin', locale: 'en', catalogUrl: english }, actionBadges });
    }

    function trigger(action = pending, view: ActionView = 'button') {
        return part(ActionTrigger, { action, state: {}, view, running: false, onRun: () => {} });
    }

    function count() {
        return screen.getByRole('button', { name: /^Pending/ }).lastElementChild as HTMLElement;
    }

    it("shows the last one while the list's next visit loads its own, and not on another page", async () => {
        page('/admin/comments', { pending: { label: '40' } });
        const { rerender } = await render(() => trigger());
        page('/admin/comments?tab=spam');
        await rerender(() => trigger());
        expect(textOf(count())).toBe('40');
        page('/admin/comments?tab=spam', { pending: { label: '39' } });
        await rerender(() => trigger());
        expect(textOf(count())).toBe('39');
        page('/admin/posts');
        await rerender(() => trigger());
        expect(count().getAttribute('aria-hidden')).toBe('true');
    });

    it('gives up its room when the server has none, or shows the fixed one', async () => {
        page('/admin/comments', {});
        const { rerender } = await render(() => trigger());
        expect(textOf(count())).toBe('Pending');
        await rerender(() => trigger({ ...pending, badge: { label: 'New' } }));
        expect(textOf(count())).toBe('New');
    });

    it('shows on an icon button once it loads', async () => {
        page('/admin/comments');
        const { rerender } = await render(() => trigger({ ...pending, icon: 'pencil' }, 'iconButton'));
        expect(count().tagName.toLowerCase()).toBe('svg');
        page('/admin/comments', { pending: { label: '40' } });
        await rerender(() => trigger({ ...pending, icon: 'pencil' }, 'iconButton'));
        expect(textOf(count())).toBe('40');
    });
});
