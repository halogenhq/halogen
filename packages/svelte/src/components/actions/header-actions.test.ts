// @vitest-environment jsdom
import {
    colorClass,
    type Action,
    type ActionView,
    type BulkActionNames,
    type NavigationBadge,
    type Records,
    type Resource,
    type TableQuery,
} from '@halogenhq/core';
import type { PrimaryChoice } from '@halogenhq/core/action-items';
import { createSelection } from '@halogenhq/core/table';
import { fireEvent, screen, within } from '@testing-library/svelte';
import { setContext, tick } from 'svelte';
import { createAttachmentKey } from 'svelte/attachments';
import { act, box, cleanup, render, showPage } from '@/test/draw.svelte';
import { textOf } from '@/test/events';
import { component, part } from '@/test/parts';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { ActionRunnerModal, useActionRunner } from '@/components/actions/action-runner';
import { ActionTrigger } from '@/components/actions/action-trigger';
import { HeaderActions, ResourceHeaderActions } from '@/components/actions/header-actions';
import FormActionsBar from '@/components/form/form-actions-bar.svelte';
import { PageActionsRegion, PageDockProvider, PageHeader, useIsDocked } from '@/components/patterns/page-header';
import { DataTableBulkBar } from '@/components/table/data-table-bulk-bar';
import { SELECTION_PLACE, type SelectionPlace } from '@/components/table/selection-place';
import { english } from '@/test/catalog';

const sync: Action = {
    name: 'sync-partner-feed',
    label: 'Sync partner feed',
    requiresConfirmation: false,
    resourceAction: true,
};
const exporting: Action = { name: 'export', label: 'Export', requiresConfirmation: false, resourceAction: true };
const publishSelected: Action = { name: 'publish-selected', label: 'Publish selected', requiresConfirmation: false };
const exporter = {
    columns: [
        { name: 'title', label: 'Title', selected: true },
        { name: 'user__name', label: 'Author', selected: true },
        { name: 'reading_time', label: 'Reading time' },
    ],
    formats: ['csv', 'xlsx'],
};
const resource = {
    slug: 'posts',
    modelLabel: 'post',
    pluralModelLabel: 'posts',
    recordRouteKeyName: 'id',
    recordTitleAttribute: 'title',
    table: { toolbarActions: [publishSelected, sync], importer: null, exporter, maxSelectableRecords: 100 },
} as unknown as Resource;
const query: TableQuery = {
    search: null,
    searchColumns: {},
    sort: [],
    group: null,
    page: 1,
    cursor: null,
    perPage: 10,
    filters: {},
    tab: null,
};
const records = {
    data: [],
    current_page: 1,
    last_page: 1,
    per_page: 10,
    total: 0,
    from: null,
    to: null,
    links: [],
    path: '/admin/posts',
    first_page_url: '/admin/posts?page=1',
    last_page_url: '/admin/posts?page=1',
    next_page_url: null,
    prev_page_url: null,
} satisfies Records;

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
    const remove: Action = { name: 'delete', label: 'Delete', color: 'danger', requiresConfirmation: true };

    it("fills the View page's declared action in the primary, before Edit, and keeps Delete at the menu's end", async () => {
        const view = (actions: Action[]) =>
            part(
                PageHeader,
                { title: 'Hello' },
                {
                    actions: () =>
                        part(HeaderActions, {
                            resource,
                            record: { id: 1, title: 'Hello' },
                            actions,
                            states: { edit: { url: '/admin/posts/1/edit' }, publish: {}, archive: {}, delete: {} },
                            choice: 'edit',
                        }),
                },
            );
        const { rerender } = await render(() => view([remove, { ...archive, color: 'warning', outlined: true }, edit]));
        const row = screen.getByRole('group', { name: 'Page actions' });
        expect(row.lastElementChild?.contains(within(row).getByRole('link', { name: 'Edit' }))).toBe(true);
        await rerender(() => view([publish, remove, { ...archive, color: 'warning', outlined: true }, edit]));
        const main = within(row).getByRole('button', { name: 'Publish' });
        expect(row.lastElementChild?.contains(main)).toBe(true);
        expect(main.dataset.halogenColor).toBe('primary');
        expect(within(row).getByRole('button', { name: 'Archive' }).dataset.halogenColor).toBeUndefined();
        expect(within(row).queryByRole('button', { name: 'Delete' })).toBeNull();

        await fireEvent.click(within(row).getByRole('button', { name: 'More' }));
        const menu = await screen.findByRole('menu');
        expect(
            within(menu)
                .getAllByRole('menuitem')
                .map((item) => textOf(item)),
        ).toEqual(['Delete']);
    });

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

        it('keeps a lone action by the title in its own style', async () => {
            await render(() => part(PageDockProvider, null, () => [header([archive], 'edit')]));
            expect(document.querySelector('[data-page-actions-bar]')).toBeNull();
            expect(controls()).toEqual(['Archive', 'Discussion']);
        });

        it('puts several actions in the menu, with none of them docked', async () => {
            await render(() => part(PageDockProvider, null, () => [header([archive, edit], 'none')]));
            expect(document.querySelector('[data-page-actions-bar]')).toBeNull();
            expect(controls()).toEqual(['Discussion', 'More']);
            expect(await menuItems()).toEqual(['Archive', 'Edit']);
        });

        it("puts them all in the menu of the form's bar, whose Save is the main one", async () => {
            await render(() =>
                part(PageDockProvider, null, () => [
                    header([publish, archive, remove], 'outlined'),
                    part(FormActionsBar, { sticky: true }, () => [part('button', { type: 'button' }, 'Save')]),
                ]),
            );
            const bar = screen.getByRole('button', { name: 'Save' }).closest('[data-sticky-action-bar]')!;
            expect(bar.contains(row())).toBe(true);
            expect(await menuItems()).toEqual(['Publish', 'Archive', 'Delete']);
        });

        it("keeps a list's New beside its other action", async () => {
            await render(() =>
                part(
                    PageHeader,
                    { title: 'Posts' },
                    {
                        actions: () =>
                            part(
                                ResourceHeaderActions,
                                { resource, actions: [sync], states: { 'sync-partner-feed': {} } },
                                { primary: () => part('a', { href: '/admin/posts/create' }, 'New post') },
                            ),
                    },
                ),
            );
            expect(controls()).toEqual(['Sync partner feed', 'New post']);
        });
    });

    it('gives the controls, the menu and the main action one place on every page of a record', async () => {
        const order = () =>
            [...screen.getByRole('group', { name: 'Page actions' }).querySelectorAll('button, a')]
                .filter((control) => !control.closest('[inert]'))
                .map((control) => control.getAttribute('aria-label') ?? control.textContent?.trim());
        const page = (choice: PrimaryChoice) =>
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
                                actions: [publish, archive, remove],
                                states: { publish: {}, archive: {}, delete: {} },
                                choice,
                            },
                            { controls: () => part('button', { type: 'button' }, 'Discussion') },
                        ),
                },
            );
        const { rerender } = await render(() => page('edit'));
        expect(order()).toEqual(['Archive', 'Discussion', 'More', 'Publish']);
        expect(screen.getByRole('button', { name: 'Publish' }).dataset.halogenColor).toBe('primary');
        await rerender(() => page('outlined'));
        expect(order()).toEqual(['Archive', 'Discussion', 'More', 'Publish']);
        expect(screen.getByRole('button', { name: 'Publish' }).dataset.halogenColor).toBeUndefined();
    });

    it("ends a list's header with its New button, after the resource's own actions", async () => {
        await render(() =>
            part(
                ResourceHeaderActions,
                { resource, actions: [{ ...sync, color: 'primary' }], states: { 'sync-partner-feed': {} } },
                { primary: () => part('a', { href: '/admin/posts/create' }, 'New post') },
            ),
        );
        const row = screen.getByRole('group', { name: 'Page actions' });
        expect(textOf(row.lastElementChild)).toBe('New post');
        expect(within(row).getByRole('button', { name: 'Sync partner feed' }).className).toContain(
            colorClass('primary', 'outline'),
        );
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

    it('keeps its room after the label until it loads, and is as wide once it has', async () => {
        page('/admin/comments');
        const { rerender } = await render(() => trigger());
        expect(count().getAttribute('aria-hidden')).toBe('true');
        expect(count().className.split(' ')).toContain('w-6');
        page('/admin/comments', { pending: { label: '40', color: 'warning' } });
        await rerender(() => trigger());
        expect(textOf(count())).toBe('40');
        expect(count().className.split(' ')).toContain('min-w-6');
        expect(count().className).toContain('color-warning');
    });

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

    it("sits on an icon button's corner, which keeps no room for it", async () => {
        page('/admin/comments');
        const { rerender } = await render(() => trigger({ ...pending, icon: 'pencil' }, 'iconButton'));
        expect(count().tagName.toLowerCase()).toBe('svg');
        page('/admin/comments', { pending: { label: '40' } });
        await rerender(() => trigger({ ...pending, icon: 'pencil' }, 'iconButton'));
        expect(count().className.split(' ')).toEqual(expect.arrayContaining(['absolute', 'ring-card']));
    });
});

describe('DataTableBulkBar', () => {
    type ToolbarProps = {
        selected: string[];
        table?: Resource['table'];
        allMatching?: boolean;
        narrowed?: TableQuery;
        allowed?: BulkActionNames;
        lens?: string;
    };
    const Toolbar = component(
        ({
            selected,
            table = resource.table,
            allMatching = false,
            narrowed = query,
            allowed = {},
            lens,
        }: ToolbarProps) => {
            const runner = useActionRunner(() => ({ slug: 'posts', resourceUrl: '/admin/posts' }));
            const place = box<HTMLElement | null>(null);
            setContext<SelectionPlace>(SELECTION_PLACE, {
                get element() {
                    return place.current;
                },
                shows: true,
            });
            const versions = { '1': 3, '2': '2026-12-06 09:00:00' };
            const selection = createSelection({ query: narrowed, rows: selected, versions });
            if (allMatching) selection.selectAll();
            else selection.togglePage(true);
            return () => [
                part(DataTableBulkBar, {
                    selection,
                    resource: { ...resource, table, lens },
                    records: allMatching ? { ...records, total: 40 } : records,
                    query: narrowed,
                    runner,
                    states: { 'sync-partner-feed': {} },
                    allowed,
                    onClear: () => {},
                    onDeselected: () => {},
                }),
                part('div', { [createAttachmentKey()]: (element: HTMLElement) => void (place.current = element) }),
                part(ActionRunnerModal, { runner }),
            ];
        },
    );

    it('takes the bulk actions into the selection bar, as text and destructive last, with a “More” menu for the rest', async () => {
        const bulk = ['Delete', 'Approve', 'Mark as spam', 'Archive'].map((label): Action => ({
            name: label.toLowerCase(),
            label,
            requiresConfirmation: false,
        }));
        await render(() => part(Toolbar, { selected: ['1', '2'], table: { ...resource.table, toolbarActions: bulk } }));
        const bar = screen.getByRole('region', { name: 'Selected posts' });
        expect(within(bar).getByText('2 selected')).not.toBeNull();
        const actions = within(bar).getByRole('group', { name: 'Bulk actions' });
        expect(
            within(actions)
                .getAllByRole('button')
                .map((button) => textOf(button) || button.ariaLabel),
        ).toEqual(['Approve', 'Mark as spam', 'Archive', 'Delete', 'More']);
        expect(within(actions).getByRole('button', { name: 'Approve' }).dataset.halogenButton).toBe('link');
        expect(within(bar).getByRole('button', { name: 'Clear selection' })).not.toBeNull();
    });
});

// P72 audit 3: a page's header is a band of the toolbar's control height, its groups and its More button included.
describe("A page header's control height", () => {
    it('draws the actions, a group and the More button one control high', async () => {
        await render(() =>
            part(ResourceHeaderActions, {
                resource,
                actions: [sync, { view: 'iconButton', group: [{ ...exporting, name: 'report', label: 'Report' }] }],
                states: { 'sync-partner-feed': {}, report: {} },
            }),
        );
        const row = screen.getByRole('group', { name: 'Page actions' });
        const classes = (name: string) => within(row).getByRole('button', { name }).className.split(' ');
        expect(classes('Sync partner feed')).toContain('h-8');
        expect(classes('Open actions')).toContain('size-8');
        expect(classes('More')).toContain('size-8');
    });
});
