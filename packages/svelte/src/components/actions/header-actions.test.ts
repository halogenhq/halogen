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
import { createSelection } from '@halogenhq/core/table';
import { router } from '@inertiajs/svelte';
import { fireEvent, screen, within } from '@testing-library/svelte';
import { setContext, tick } from 'svelte';
import { createAttachmentKey } from 'svelte/attachments';
import { act, box, cleanup, render, showPage } from '@/test/draw.svelte';
import { textOf } from '@/test/events';
import { component, part } from '@/test/parts';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { ActionRunnerModal, useActionRunner } from '@/components/actions/action-runner';
import { ActionTrigger } from '@/components/actions/action-trigger';
import {
    HeaderActions,
    headerSlots,
    ResourceHeaderActions,
    type PrimaryChoice,
} from '@/components/actions/header-actions';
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
const exportSelected: Action = { name: 'export', label: 'Export', requiresConfirmation: false };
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

describe('ResourceHeaderActions', () => {
    it('asks before it runs the action that the address names, where the page takes links', async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        vi.spyOn(router, 'replace').mockImplementation(() => {});
        window.history.replaceState({}, '', '/admin/posts?action=sync-partner-feed');
        const states = { 'sync-partner-feed': {} };
        await render(() => part(ResourceHeaderActions, { resource, actions: [sync], states }));
        await tick();
        expect(screen.queryByRole('alertdialog')).toBeNull();
        cleanup();

        await render(() => part(ResourceHeaderActions, { resource, actions: [sync], states, deepLinks: true }));
        const dialog = await screen.findByRole('alertdialog', { name: 'Sync partner feed' });
        expect(post).not.toHaveBeenCalled();
        await fireEvent.click(within(dialog).getByRole('button', { name: 'Sync partner feed' }));
        expect(post).toHaveBeenCalledWith('/admin/posts/actions/sync-partner-feed', {}, expect.anything());
    });

    it("runs the resource's own action under the resource, and hides one the user may not run", async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        await render(() =>
            part(ResourceHeaderActions, { resource, actions: [sync, exporting], states: { 'sync-partner-feed': {} } }),
        );
        expect(screen.queryByRole('button', { name: 'Export' })).toBeNull();
        await fireEvent.click(screen.getByRole('button', { name: 'Sync partner feed' }));
        expect(post).toHaveBeenCalledWith('/admin/posts/actions/sync-partner-feed', {}, expect.anything());
    });

    it("posts an action beside the list's deferred props, after a visit in flight", async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        await render(() =>
            part(ResourceHeaderActions, { resource, actions: [sync], states: { 'sync-partner-feed': {} } }),
        );
        const deferred = { detail: { visit: { method: 'get', async: true, only: ['tabCounts'] } } };
        const detail = { visit: { method: 'get' } };
        document.dispatchEvent(new CustomEvent('inertia:start', deferred));
        document.dispatchEvent(new CustomEvent('inertia:start', { detail }));
        try {
            await fireEvent.click(screen.getByRole('button', { name: 'Sync partner feed' }));
            await new Promise((resolve) => setTimeout(resolve));
            expect(post).not.toHaveBeenCalled();
        } finally {
            document.dispatchEvent(new CustomEvent('inertia:finish', { detail }));
        }
        await vi.waitFor(() => expect(post).toHaveBeenCalledTimes(1));
        expect(post).toHaveBeenCalledWith('/admin/posts/actions/sync-partner-feed', {}, expect.anything());
        document.dispatchEvent(new CustomEvent('inertia:finish', deferred));
    });

    it("exports the checked columns of every record that the list's query selects, rather than its page", async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        await render(() => part(ResourceHeaderActions, { resource, actions: [exporting], states: { export: {} } }));
        await fireEvent.click(screen.getByRole('button', { name: 'Export' }));
        const dialog = await screen.findByRole('dialog', { name: 'Export posts' });
        expect(within(dialog).getByRole('checkbox', { name: 'Reading time' }).getAttribute('aria-checked')).toBe(
            'false',
        );
        await fireEvent.click(within(dialog).getByRole('checkbox', { name: 'Reading time' }));
        await fireEvent.click(within(dialog).getByRole('checkbox', { name: 'Title' }));
        await fireEvent.click(within(dialog).getByRole('radio', { name: 'Excel (XLSX)' }));
        await fireEvent.click(within(dialog).getByRole('button', { name: 'Export' }));
        expect(post).toHaveBeenCalledWith(
            '/admin/posts/exports',
            { query: 'search=rust&sort=-title', columns: ['user__name', 'reading_time'], format: 'xlsx' },
            expect.objectContaining({ preserveScroll: true }),
        );
    });

    it("sends the export's options, and shows the error of one under its field", async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const options = [{ component: 'TextInput', name: 'campaign', label: 'Campaign', required: false }];
        const asking = {
            ...resource,
            table: { ...resource.table, exporter: { ...exporter, options } },
        } as unknown as Resource;
        await render(() =>
            part(ResourceHeaderActions, { resource: asking, actions: [exporting], states: { export: {} } }),
        );
        await fireEvent.click(screen.getByRole('button', { name: 'Export' }));
        const dialog = await screen.findByRole('dialog', { name: 'Export posts' });
        await fireEvent.input(await within(dialog).findByLabelText('Campaign'), { target: { value: 'spring' } });
        await fireEvent.click(within(dialog).getByRole('button', { name: 'Export' }));
        expect(post).toHaveBeenCalledWith(
            '/admin/posts/exports',
            expect.objectContaining({ options: { campaign: 'spring' } }),
            expect.anything(),
        );
        const visit = post.mock.calls[0]![2]!;
        await visit.onError!({ 'options.campaign': 'The campaign is over.' });
        await tick();
        expect(await within(dialog).findByText('The campaign is over.')).toBeTruthy();
    });
});

describe('HeaderActions', () => {
    it("runs an action that runs on no record under the resource, from a record page's header", async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        await render(() =>
            part(HeaderActions, {
                resource,
                record: { id: 1, title: 'Hello' },
                actions: [sync],
                states: { 'sync-partner-feed': {} },
                choice: 'none',
            }),
        );
        await fireEvent.click(screen.getByRole('button', { name: 'Sync partner feed' }));
        expect(post).toHaveBeenCalledWith('/admin/posts/actions/sync-partner-feed', {}, expect.anything());
    });
});

describe("A page header's actions (U8)", () => {
    const edit: Action = { name: 'edit', label: 'Edit', requiresConfirmation: false };
    const publish: Action = { name: 'publish', label: 'Publish', color: 'success', requiresConfirmation: false };
    const archive: Action = { name: 'archive', label: 'Archive', requiresConfirmation: false };
    const remove: Action = { name: 'delete', label: 'Delete', color: 'danger', requiresConfirmation: true };
    const purge: Action = { name: 'purge', label: 'Purge', color: 'danger', requiresConfirmation: true };
    const shown = () => true;

    it('fills one primary action, sets the destructive ones apart and keeps the others in order', () => {
        const items = [publish, remove, archive, edit, purge];
        expect(headerSlots(items, shown, 'edit')).toEqual({
            primary: publish,
            rest: [archive, edit],
            folded: [],
            destructive: [remove, purge],
        });
        expect(headerSlots(items, shown, 'auto').primary).toBe(publish);
        expect(headerSlots(items, shown, 'none')).toEqual({
            primary: undefined,
            rest: [publish, archive, edit],
            folded: [],
            destructive: [remove, purge],
        });
        expect(headerSlots(items, (action) => action !== publish, 'edit').primary).toBe(edit);
        expect(headerSlots([archive, { ...publish, outlined: true }], shown, 'auto').primary).toBeUndefined();
    });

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

        it('keeps the actions by the title when none is the main one', async () => {
            await render(() => part(PageDockProvider, null, () => [header([archive], 'edit')]));
            expect(document.querySelector('[data-page-actions-bar]')).toBeNull();
            expect(controls()).toEqual(['More', 'Discussion']);
        });

        it("puts them all in the menu of the form's bar, whose Save is the main one", async () => {
            await render(() =>
                part(PageDockProvider, null, () => [
                    header([publish, archive, remove], 'none'),
                    part(FormActionsBar, { sticky: true }, () => [part('button', { type: 'button' }, 'Save')]),
                ]),
            );
            const bar = screen.getByRole('button', { name: 'Save' }).closest('[data-sticky-action-bar]')!;
            expect(bar.contains(row())).toBe(true);
            expect(await menuItems()).toEqual(['Publish', 'Archive', 'Delete']);
        });

        it("keeps a list's New beside its menu", async () => {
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
            expect(controls()).toEqual(['More', 'New post']);
        });
    });

    it("folds a group with the default trigger into the one More menu, before the destructive actions, and keeps a labelled group's own", async () => {
        const feature: Action = { name: 'feature', label: 'Feature', requiresConfirmation: false };
        const pin: Action = { name: 'pin', label: 'Pin', requiresConfirmation: false };
        await render(() =>
            part(HeaderActions, {
                resource,
                record: { id: 1, title: 'Hello' },
                actions: [archive, { group: [feature] }, { label: 'Tools', group: [pin] }, remove],
                states: { archive: {}, feature: {}, pin: {}, delete: {} },
                choice: 'none',
            }),
        );
        const row = screen.getByRole('group', { name: 'Page actions' });
        expect(within(row).queryByRole('button', { name: 'Open actions' })).toBeNull();
        expect(within(row).getAllByRole('button', { name: 'More' })).toHaveLength(1);
        expect(within(row).getByRole('button', { name: 'Tools' })).toBeTruthy();

        await fireEvent.click(within(row).getByRole('button', { name: 'More' }));
        const menu = await screen.findByRole('menu');
        expect(
            within(menu)
                .getAllByRole('menuitem')
                .map((item) => textOf(item)),
        ).toEqual(['Feature', 'Delete']);
        expect(within(menu).getAllByRole('separator')).toHaveLength(1);
    });

    it("sits the page's own controls in the actions' row, before the primary action", async () => {
        await render(() =>
            part(
                HeaderActions,
                {
                    resource,
                    record: { id: 1, title: 'Hello' },
                    actions: [archive, edit],
                    states: { edit: { url: '/admin/posts/1/edit' }, archive: {} },
                    choice: 'edit',
                },
                { controls: () => part('button', { type: 'button' }, 'Discussion') },
            ),
        );
        const row = screen.getByRole('group', { name: 'Page actions' });
        const discussion = within(row).getByRole('button', { name: 'Discussion' });
        const editLink = within(row).getByRole('link', { name: 'Edit' });
        expect(discussion.compareDocumentPosition(editLink)).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
        expect(discussion.parentElement?.contains(editLink)).toBe(true);
        expect(discussion.parentElement?.className).toContain('gap-2');
        expect(row.lastElementChild?.contains(discussion)).toBe(true);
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

    it("shows at the end of a menu's item", async () => {
        page('/admin/posts', { pending: { label: '40' } });
        await render(() =>
            part(ResourceHeaderActions, {
                resource,
                actions: [{ label: 'Queue', group: [pending] }],
                states: { pending: {} },
            }),
        );
        await fireEvent.click(screen.getByRole('button', { name: 'Queue' }));
        const item = await screen.findByRole('menuitem');
        expect(textOf(item.lastElementChild)).toBe('40');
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

    // B4: no bulk action waits disabled before a selection, nor holds its place hidden.
    it('shows the bulk actions only once records are selected, and runs its other actions at once', async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const { container } = await render(() => part(Toolbar, { selected: [] }));
        expect(screen.queryByRole('button', { name: 'Publish selected' })).toBeNull();
        expect(container.querySelector('.invisible')).toBeNull();
        expect(screen.queryByRole('region', { name: 'Selected posts' })).toBeNull();
        await fireEvent.click(screen.getByRole('button', { name: 'Sync partner feed' }));
        expect(post).toHaveBeenCalledWith('/admin/posts/actions/sync-partner-feed', {}, expect.anything());
    });

    it("exports the selected records' keys through the export's dialog", async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const table = { ...resource.table, toolbarActions: [exportSelected] };
        await render(() => part(Toolbar, { selected: ['1', '3'], table }));
        const bar = screen.getByRole('region', { name: 'Selected posts' });
        await fireEvent.click(within(bar).getByRole('button', { name: 'Export' }));
        const dialog = await screen.findByRole('dialog', { name: 'Export posts' });
        expect(within(dialog).getByText('2 records')).not.toBeNull();
        await fireEvent.click(within(dialog).getByRole('button', { name: 'Export' }));
        expect(post).toHaveBeenCalledWith(
            '/admin/posts/exports',
            { query: 'search=rust&sort=-title', columns: ['title', 'user__name'], format: 'csv', keys: ['1', '3'] },
            expect.anything(),
        );
    });

    // A lens's address is its list's alone, and the resource's actions stay under the resource's.
    it('runs what the list asks for under the lens that it shows', async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const lens = 'top-posts';
        await render(() => part(Toolbar, { selected: ['1'], lens }));
        await fireEvent.click(screen.getByRole('button', { name: 'Publish selected' }));
        expect(post).toHaveBeenLastCalledWith(
            '/admin/posts/lenses/top-posts/bulk-actions/publish-selected',
            { keys: ['1'], input: {} },
            expect.anything(),
        );
        cleanup();

        await render(() =>
            part(Toolbar, { selected: ['1'], table: { ...resource.table, toolbarActions: [exportSelected] }, lens }),
        );
        await fireEvent.click(screen.getByRole('button', { name: 'Export' }));
        const dialog = await screen.findByRole('dialog', { name: 'Export posts' });
        await fireEvent.click(within(dialog).getByRole('button', { name: 'Export' }));
        expect(post).toHaveBeenLastCalledWith(
            '/admin/posts/lenses/top-posts/exports',
            expect.objectContaining({ keys: ['1'] }),
            expect.anything(),
        );
        cleanup();

        await render(() => part(Toolbar, { selected: [], lens }));
        await fireEvent.click(screen.getByRole('button', { name: 'Sync partner feed' }));
        expect(post).toHaveBeenLastCalledWith('/admin/posts/actions/sync-partner-feed', {}, expect.anything());
    });

    it('opens a linked bulk action on the records that the address names, and selects them', async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const replace = vi.spyOn(router, 'replace').mockImplementation(() => {});
        window.history.replaceState(
            {},
            '',
            '/admin/posts?tab=draft&action=publish-selected&records[]=1&records[]=7&versions[1]=3',
        );
        const table = { ...resource.table, toolbarActions: [{ ...publishSelected, requiresVersion: true }] };
        await render(() => part(Toolbar, { selected: [], table }));
        const dialog = await screen.findByRole('alertdialog', { name: 'Publish selected (2 posts)' });
        expect(screen.getByText('2 selected')).not.toBeNull();
        expect(replace).toHaveBeenCalledWith(expect.objectContaining({ url: '/admin/posts?tab=draft' }));
        expect(post).not.toHaveBeenCalled();
        await fireEvent.click(within(dialog).getByRole('button', { name: 'Publish selected' }));
        expect(post).toHaveBeenCalledWith(
            '/admin/posts/bulk-actions/publish-selected',
            { keys: ['1', '7'], versions: { '1': '3' }, input: {} },
            expect.anything(),
        );
    });

    it("asks before it runs a linked action of the toolbar's own", async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        vi.spyOn(router, 'replace').mockImplementation(() => {});
        window.history.replaceState({}, '', '/admin/posts?action=sync-partner-feed');
        await render(() => part(Toolbar, { selected: [] }));
        const dialog = await screen.findByRole('alertdialog', { name: 'Sync partner feed' });
        expect(post).not.toHaveBeenCalled();
        await fireEvent.click(within(dialog).getByRole('button', { name: 'Sync partner feed' }));
        expect(post).toHaveBeenCalledWith('/admin/posts/actions/sync-partner-feed', {}, expect.anything());
    });

    it('enables the bulk actions once records are selected', async () => {
        await render(() => part(Toolbar, { selected: ['1'] }));
        expect(screen.getByRole('button', { name: 'Publish selected' }).getAttribute('aria-disabled')).not.toBe('true');
        expect(screen.getByText('1 selected')).not.toBeNull();
    });

    it("sends the selected rows' versions for a bulk action that requires them, which every match can't", async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const reviewed = { ...publishSelected, requiresVersion: true };
        const table = { ...resource.table, toolbarActions: [reviewed] };
        await render(() => part(Toolbar, { selected: ['1', '3'], table }));
        const bar = screen.getByRole('region', { name: 'Selected posts' });
        await fireEvent.click(within(bar).getByRole('button', { name: 'Publish selected' }));
        expect(post).toHaveBeenCalledWith(
            '/admin/posts/bulk-actions/publish-selected',
            { keys: ['1', '3'], versions: { '1': 3 }, input: {} },
            expect.anything(),
        );
        cleanup();

        await render(() => part(Toolbar, { selected: ['1', '2'], table, allMatching: true }));
        const all = within(screen.getByRole('region', { name: 'Selected posts' }));
        expect(all.getByRole('button', { name: 'Publish selected' }).getAttribute('aria-disabled')).toBe('true');
    });

    it("shows a bulk action's patch at once over each selected row that allows it", async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const approve: Action = {
            name: 'approve',
            label: 'Approve',
            requiresConfirmation: false,
            optimistic: { status: 'approved' },
        };
        const page = {
            records: {
                ...records,
                data: ['1', '2', '3'].map((id) => ({ id: Number(id), status: 'pending' })),
            },
        };
        const statuses = (patched: unknown) =>
            (patched as typeof page).records.data.map((record) => `${record.id}:${record.status}`);
        const table = { ...resource.table, toolbarActions: [approve] };
        const allowed = { '1': ['approve'], '2': ['approve'], '3': [] };
        await render(() => part(Toolbar, { selected: ['1', '3'], table, allowed }));
        await fireEvent.click(
            within(screen.getByRole('region', { name: 'Selected posts' })).getByRole('button', { name: 'Approve' }),
        );
        await vi.waitFor(() => expect(post).toHaveBeenCalled());
        const [url, data, options] = post.mock.calls[0] ?? [];
        expect(url).toBe('/admin/posts/bulk-actions/approve');
        expect(data).toEqual({ keys: ['1', '3'], input: {} });
        expect(statuses(options?.optimistic?.(page as never))).toEqual(['1:approved', '2:pending', '3:pending']);
        cleanup();
        post.mockClear();

        await render(() => part(Toolbar, { selected: ['1', '2'], table, allowed, allMatching: true }));
        await fireEvent.click(
            within(screen.getByRole('region', { name: 'Selected posts' })).getByRole('button', { name: 'Approve' }),
        );
        await vi.waitFor(() => expect(post).toHaveBeenCalled());
        const [, , every] = post.mock.calls[0] ?? [];
        expect(statuses(every?.optimistic?.(page as never))).toEqual(['1:approved', '2:approved', '3:pending']);
    });

    it("runs a bulk action on every match of the list's search, column searches and filters", async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const narrowed: TableQuery = {
            ...query,
            search: 'rust',
            searchColumns: { email: 'example.com' },
            filters: { status: ['published'] },
        };
        await render(() => part(Toolbar, { selected: ['1', '2'], allMatching: true, narrowed }));
        const bar = screen.getByRole('region', { name: 'Selected posts' });
        await fireEvent.click(within(bar).getByRole('button', { name: 'Publish selected' }));
        const [url, data] = post.mock.calls[0] ?? [];
        const params = new URL(String(url), 'http://localhost').searchParams;
        expect(params.get('search')).toBe('rust');
        expect(params.get('search_columns[email]')).toBe('example.com');
        expect(params.getAll('filter[status][]')).toEqual(['published']);
        expect(data).toEqual({ all: true, except: [], input: {} });
    });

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
