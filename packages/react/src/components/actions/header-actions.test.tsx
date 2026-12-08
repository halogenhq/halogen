// @vitest-environment jsdom
import type { Action, Records, Resource, TableQuery } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import translations from '../../../../../crates/halogen/resources/lang/en.json';
import { useActionRunner } from '@/components/actions/action-runner';
import { HeaderActions, ResourceHeaderActions } from '@/components/actions/header-actions';
import { DataTableBulkBar } from '@/components/data-table-bulk-bar';

const sync: Action = {
    name: 'sync-partner-feed',
    label: 'Sync partner feed',
    requiresConfirmation: false,
    isResourceAction: true,
};
const exporting: Action = { name: 'export', label: 'Export', requiresConfirmation: false, isResourceAction: true };
const publishSelected: Action = { name: 'publish-selected', label: 'Publish selected', requiresConfirmation: false };
const exportSelected: Action = { name: 'export', label: 'Export', requiresConfirmation: false };
const exporter = {
    columns: [
        { name: 'title', label: 'Title', isSelected: true },
        { name: 'user__name', label: 'Author', isSelected: true },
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
} as Records;

beforeEach(() => {
    vi.mocked(usePage).mockReturnValue({
        url: '/admin/posts?search=rust&sort=-title&page=3&per_page=25',
        props: { panel: { path: '/admin', locale: 'en' }, translations },
    } as unknown as ReturnType<typeof usePage>);
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

describe('ResourceHeaderActions', () => {
    it("runs the resource's own action under the resource, and hides one the user may not run", () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        render(
            <ResourceHeaderActions
                resource={resource}
                actions={[sync, exporting]}
                states={{ 'sync-partner-feed': {} }}
            />,
        );
        expect(screen.queryByRole('button', { name: 'Export' })).toBeNull();
        fireEvent.click(screen.getByRole('button', { name: 'Sync partner feed' }));
        expect(post).toHaveBeenCalledWith('/admin/posts/actions/sync-partner-feed', {}, expect.anything());
    });

    it("exports the checked columns of every record that the list's query selects, rather than its page", async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        render(<ResourceHeaderActions resource={resource} actions={[exporting]} states={{ export: {} }} />);
        fireEvent.click(screen.getByRole('button', { name: 'Export' }));
        const dialog = await screen.findByRole('dialog', { name: 'Export posts' });
        expect(within(dialog).getByRole('checkbox', { name: 'Reading time' }).getAttribute('aria-checked')).toBe(
            'false',
        );
        fireEvent.click(within(dialog).getByRole('checkbox', { name: 'Reading time' }));
        fireEvent.click(within(dialog).getByRole('checkbox', { name: 'Title' }));
        fireEvent.click(within(dialog).getByRole('radio', { name: 'Excel (XLSX)' }));
        fireEvent.click(within(dialog).getByRole('button', { name: 'Export' }));
        expect(post).toHaveBeenCalledWith(
            '/admin/posts/exports',
            { query: 'search=rust&sort=-title', columns: ['user__name', 'reading_time'], format: 'xlsx' },
            expect.objectContaining({ preserveScroll: true }),
        );
    });
});

describe('HeaderActions', () => {
    it("runs an action that runs on no record under the resource, from a record page's header", () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        render(
            <HeaderActions
                resource={resource}
                record={{ id: 1, title: 'Hello' }}
                actions={[sync]}
                states={{ 'sync-partner-feed': {} }}
            />,
        );
        fireEvent.click(screen.getByRole('button', { name: 'Sync partner feed' }));
        expect(post).toHaveBeenCalledWith('/admin/posts/actions/sync-partner-feed', {}, expect.anything());
    });
});

describe('DataTableBulkBar', () => {
    function Toolbar({
        selected,
        table = resource.table,
        allMatching = false,
        narrowed = query,
    }: {
        selected: string[];
        table?: Resource['table'];
        allMatching?: boolean;
        narrowed?: TableQuery;
    }) {
        const runner = useActionRunner('posts', '/admin/posts');
        return (
            <DataTableBulkBar
                table={{
                    getSelectedRowIds: () => selected,
                    getIsAllPageRowsSelected: () => false,
                }}
                selection={{
                    rowSelection: {},
                    onRowSelectionChange: () => {},
                    toggle: () => {},
                    allMatching,
                    selectAll: () => {},
                    except: [],
                    selection: allMatching ? { all: true, except: [] } : { keys: selected },
                    clear: () => {},
                }}
                resource={{ ...resource, table }}
                records={allMatching ? { ...records, total: 40 } : records}
                query={narrowed}
                base="/admin/posts"
                runner={runner}
                states={{ 'sync-partner-feed': {} }}
                versions={{ '1': 3, '2': '2026-12-06 09:00:00' }}
                onDeselected={() => {}}
            />
        );
    }

    // B4: no bulk action waits disabled before a selection, nor holds its place hidden.
    it('shows the bulk actions only once records are selected, and runs its other actions at once', () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const { container } = render(<Toolbar selected={[]} />);
        expect(screen.queryByRole('button', { name: 'Publish selected' })).toBeNull();
        expect(container.querySelector('.invisible')).toBeNull();
        expect(screen.queryByRole('region', { name: 'Selected posts' })).toBeNull();
        fireEvent.click(screen.getByRole('button', { name: 'Sync partner feed' }));
        expect(post).toHaveBeenCalledWith('/admin/posts/actions/sync-partner-feed', {}, expect.anything());
    });

    it("exports the selected records' keys through the export's dialog", async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const table = { ...resource.table, toolbarActions: [exportSelected] };
        render(<Toolbar selected={['1', '3']} table={table} />);
        const bar = screen.getByRole('region', { name: 'Selected posts' });
        fireEvent.click(within(bar).getByRole('button', { name: 'Export' }));
        const dialog = await screen.findByRole('dialog', { name: 'Export posts' });
        expect(within(dialog).getByText('The file holds 2 records. Choose its columns.')).not.toBeNull();
        fireEvent.click(within(dialog).getByRole('button', { name: 'Export' }));
        expect(post).toHaveBeenCalledWith(
            '/admin/posts/exports',
            { query: 'search=rust&sort=-title', columns: ['title', 'user__name'], format: 'csv', keys: ['1', '3'] },
            expect.anything(),
        );
    });

    it('enables the bulk actions once records are selected', () => {
        render(<Toolbar selected={['1']} />);
        expect(screen.getByRole('button', { name: 'Publish selected' }).getAttribute('aria-disabled')).not.toBe('true');
        expect(screen.getByText('1 selected')).not.toBeNull();
    });

    it("sends the selected rows' versions for a bulk action that requires them, which every match can't", () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const reviewed = { ...publishSelected, requiresVersion: true };
        const table = { ...resource.table, toolbarActions: [reviewed] };
        render(<Toolbar selected={['1', '3']} table={table} />);
        const bar = screen.getByRole('region', { name: 'Selected posts' });
        fireEvent.click(within(bar).getByRole('button', { name: 'Publish selected' }));
        expect(post).toHaveBeenCalledWith(
            '/admin/posts/bulk-actions/publish-selected',
            { keys: ['1', '3'], versions: { '1': 3 }, input: {} },
            expect.anything(),
        );
        cleanup();

        render(<Toolbar selected={['1', '2']} table={table} allMatching />);
        const all = within(screen.getByRole('region', { name: 'Selected posts' }));
        expect(all.getByRole('button', { name: 'Publish selected' }).getAttribute('aria-disabled')).toBe('true');
    });

    it("runs a bulk action on every match of the list's search, column searches and filters", () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const narrowed: TableQuery = {
            ...query,
            search: 'rust',
            searchColumns: { email: 'example.com' },
            filters: { status: ['published'] },
        };
        render(<Toolbar selected={['1', '2']} allMatching narrowed={narrowed} />);
        const bar = screen.getByRole('region', { name: 'Selected posts' });
        fireEvent.click(within(bar).getByRole('button', { name: 'Publish selected' }));
        const [url, data] = post.mock.calls[0] ?? [];
        const params = new URL(String(url), 'http://localhost').searchParams;
        expect(params.get('search')).toBe('rust');
        expect(params.get('search_columns[email]')).toBe('example.com');
        expect(params.getAll('filter[status][]')).toEqual(['published']);
        expect(data).toEqual({ all: true, except: [], input: {} });
    });

    it('takes the bulk actions into the selection bar, in a toolbar whose “More” menu takes those that don’t fit', () => {
        const bulk = ['Approve', 'Mark as spam', 'Archive', 'Delete'].map((label): Action => ({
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
        ).toEqual(['Approve', 'Mark as spam', 'Archive', 'Delete selected', 'More']);
        expect(within(bar).getByRole('button', { name: 'Clear selection' })).not.toBeNull();
    });
});
