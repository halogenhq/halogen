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
import { usePage } from '@inertiajs/react';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { useState } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { useActionRunner } from '@/components/actions/action-runner';
import { useSlot } from '@/hooks/use-slot';
import { ActionTrigger } from '@/components/actions/action-trigger';
import { HeaderActions, ResourceHeaderActions } from '@/components/actions/header-actions';
import { FormActionsBar } from '@/components/form/form-actions-bar';
import { PageActionsRegion, PageDockProvider, PageHeader } from '@/components/patterns/page-header';
import { DataTableBulkBar } from '@/components/table/data-table-bulk-bar';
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
    const remove: Action = { name: 'delete', label: 'Delete', color: 'danger', requiresConfirmation: true };

    it("fills the View page's declared action in the primary, before Edit, and keeps Delete at the menu's end", async () => {
        const view = (actions: Action[]) => (
            <PageHeader
                title="Hello"
                actions={
                    <HeaderActions
                        resource={resource}
                        record={{ id: 1, title: 'Hello' }}
                        actions={actions}
                        states={{ edit: { url: '/admin/posts/1/edit' }, publish: {}, archive: {}, delete: {} }}
                        choice="edit"
                    />
                }
            />
        );
        const { rerender } = render(view([remove, { ...archive, color: 'warning', outlined: true }, edit]));
        const row = screen.getByRole('group', { name: 'Page actions' });
        expect(row.lastElementChild?.contains(within(row).getByRole('link', { name: 'Edit' }))).toBe(true);
        rerender(view([publish, remove, { ...archive, color: 'warning', outlined: true }, edit]));
        const main = within(row).getByRole('button', { name: 'Publish' });
        expect(row.lastElementChild?.contains(main)).toBe(true);
        expect(main.dataset.halogenColor).toBe('primary');
        expect(within(row).getByRole('button', { name: 'Archive' }).dataset.halogenColor).toBeUndefined();
        expect(within(row).queryByRole('button', { name: 'Delete' })).toBeNull();

        fireEvent.click(within(row).getByRole('button', { name: 'More' }));
        const menu = await screen.findByRole('menu');
        expect(
            within(menu)
                .getAllByRole('menuitem')
                .map((item) => item.textContent),
        ).toEqual(['Delete']);
    });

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

        it('keeps a lone action by the title in its own style', () => {
            render(<PageDockProvider>{header([archive], 'edit')}</PageDockProvider>);
            expect(document.querySelector('[data-page-actions-bar]')).toBeNull();
            expect(controls()).toEqual(['Archive', 'Discussion']);
        });

        it('puts several actions in the menu, with none of them docked', async () => {
            render(<PageDockProvider>{header([archive, edit], 'none')}</PageDockProvider>);
            expect(document.querySelector('[data-page-actions-bar]')).toBeNull();
            expect(controls()).toEqual(['Discussion', 'More']);
            expect(await menuItems()).toEqual(['Archive', 'Edit']);
        });

        it("puts them all in the menu of the form's bar, whose Save is the main one", async () => {
            render(
                <PageDockProvider>
                    {header([publish, archive, remove], 'outlined')}
                    <FormActionsBar sticky>
                        <button type="button">Save</button>
                    </FormActionsBar>
                </PageDockProvider>,
            );
            const bar = screen.getByRole('button', { name: 'Save' }).closest('[data-sticky-action-bar]')!;
            expect(bar.contains(row())).toBe(true);
            expect(await menuItems()).toEqual(['Publish', 'Archive', 'Delete']);
        });

        it("keeps a list's New beside its other action", () => {
            render(
                <PageHeader
                    title="Posts"
                    actions={
                        <ResourceHeaderActions
                            resource={resource}
                            actions={[sync]}
                            states={{ 'sync-partner-feed': {} }}
                            primary={<a href="/admin/posts/create">New post</a>}
                        />
                    }
                />,
            );
            expect(controls()).toEqual(['Sync partner feed', 'New post']);
        });
    });

    it('gives the controls, the menu and the main action one place on every page of a record', () => {
        const order = () =>
            [...screen.getByRole('group', { name: 'Page actions' }).querySelectorAll('button, a')]
                .filter((control) => !control.closest('[inert]'))
                .map((control) => control.getAttribute('aria-label') ?? control.textContent);
        const page = (choice: PrimaryChoice) => (
            <PageHeader
                title="Hello"
                actions={
                    <HeaderActions
                        resource={resource}
                        record={{ id: 1, title: 'Hello' }}
                        actions={[publish, archive, remove]}
                        states={{ publish: {}, archive: {}, delete: {} }}
                        choice={choice}
                        controls={<button type="button">Discussion</button>}
                    />
                }
            />
        );
        const { rerender } = render(page('edit'));
        expect(order()).toEqual(['Archive', 'Discussion', 'More', 'Publish']);
        expect(screen.getByRole('button', { name: 'Publish' }).dataset.halogenColor).toBe('primary');
        rerender(page('outlined'));
        expect(order()).toEqual(['Archive', 'Discussion', 'More', 'Publish']);
        expect(screen.getByRole('button', { name: 'Publish' }).dataset.halogenColor).toBeUndefined();
    });

    it("ends a list's header with its New button, after the resource's own actions", () => {
        render(
            <ResourceHeaderActions
                resource={resource}
                actions={[{ ...sync, color: 'primary' }]}
                states={{ 'sync-partner-feed': {} }}
                primary={<a href="/admin/posts/create">New post</a>}
            />,
        );
        const row = screen.getByRole('group', { name: 'Page actions' });
        expect(row.lastElementChild?.textContent).toBe('New post');
        expect(within(row).getByRole('button', { name: 'Sync partner feed' }).className).toContain(
            colorClass('primary', 'outline'),
        );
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

    it('keeps its room after the label until it loads, and is as wide once it has', () => {
        page('/admin/comments');
        const { rerender } = render(trigger());
        expect(count().getAttribute('aria-hidden')).toBe('true');
        expect(count().className.split(' ')).toContain('w-6');
        page('/admin/comments', { pending: { label: '40', color: 'warning' } });
        rerender(trigger());
        expect(count().textContent).toBe('40');
        expect(count().className.split(' ')).toContain('min-w-6');
        expect(count().className).toContain('color-warning');
    });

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

    it("sits on an icon button's corner, which keeps no room for it", () => {
        page('/admin/comments');
        const { rerender } = render(trigger({ ...pending, icon: 'pencil' }, 'iconButton'));
        expect(count().tagName.toLowerCase()).toBe('svg');
        page('/admin/comments', { pending: { label: '40' } });
        rerender(trigger({ ...pending, icon: 'pencil' }, 'iconButton'));
        expect(count().className.split(' ')).toEqual(expect.arrayContaining(['absolute', 'ring-card']));
    });
});

describe('DataTableBulkBar', () => {
    function Toolbar({
        selected,
        table = resource.table,
        allMatching = false,
        narrowed = query,
        allowed = {},
        lens,
    }: {
        selected: string[];
        table?: Resource['table'];
        allMatching?: boolean;
        narrowed?: TableQuery;
        allowed?: BulkActionNames;
        lens?: string;
    }) {
        const runner = useActionRunner({ slug: 'posts', resourceUrl: '/admin/posts' });
        const bar = useSlot();
        const [selection] = useState(() => {
            const versions = { '1': 3, '2': '2026-12-06 09:00:00' };
            const selection = createSelection({ query: narrowed, rows: selected, versions });
            if (allMatching) selection.selectAll();
            else selection.togglePage(true);
            return selection;
        });
        return (
            <>
                <DataTableBulkBar
                    selection={selection}
                    resource={{ ...resource, table, lens }}
                    records={allMatching ? { ...records, total: 40 } : records}
                    query={narrowed}
                    runner={runner}
                    states={{ 'sync-partner-feed': {} }}
                    allowed={allowed}
                    bar={bar}
                    onClear={() => {}}
                    onDeselected={() => {}}
                />
                <div ref={bar.ref} />
                {runner.modal}
            </>
        );
    }

    it('takes the bulk actions into the selection bar, as text and destructive last, with a “More” menu for the rest', () => {
        const bulk = ['Delete', 'Approve', 'Mark as spam', 'Archive'].map((label): Action => ({
            name: label.toLowerCase(),
            label,
            requiresConfirmation: false,
        }));
        render(<Toolbar selected={['1', '2']} table={{ ...resource.table, toolbarActions: bulk }} />);
        const bar = screen.getByRole('region', { name: 'Selected posts' });
        expect(within(bar).getByText('2 selected')).not.toBeNull();
        const actions = within(bar).getByRole('group', { name: 'Bulk actions' });
        expect(
            within(actions)
                .getAllByRole('button')
                .map((button) => button.textContent || button.ariaLabel),
        ).toEqual(['Approve', 'Mark as spam', 'Archive', 'Delete', 'More']);
        expect(within(actions).getByRole('button', { name: 'Approve' }).dataset.halogenButton).toBe('link');
        expect(within(bar).getByRole('button', { name: 'Clear selection' })).not.toBeNull();
    });
});

// P72 audit 3: a page's header is a band of the toolbar's control height, its groups and its More button included.
describe("A page header's control height", () => {
    it('draws the actions, a group and the More button one control high', () => {
        render(
            <ResourceHeaderActions
                resource={resource}
                actions={[sync, { view: 'iconButton', group: [{ ...exporting, name: 'report', label: 'Report' }] }]}
                states={{ 'sync-partner-feed': {}, report: {} }}
            />,
        );
        const row = screen.getByRole('group', { name: 'Page actions' });
        const classes = (name: string) => within(row).getByRole('button', { name }).className.split(' ');
        expect(classes('Sync partner feed')).toContain('h-8');
        expect(classes('Open actions')).toContain('size-8');
        expect(classes('More')).toContain('size-8');
    });
});
