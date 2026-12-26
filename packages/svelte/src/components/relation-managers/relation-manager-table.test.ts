// @vitest-environment jsdom
import {
    managerProp,
    type Action,
    type Records,
    type Resource,
    type ResourceRecord,
    type TableQuery,
} from '@halogenhq/core';
import { screen, within } from '@testing-library/svelte';
import { cleanup, render, showPage } from '@/test/draw.svelte';
import { part } from '@/test/parts';
import { afterEach, describe, expect, it, vi } from 'vitest';
import RelationManagerTable from '@/components/relation-managers/relation-manager-table.svelte';
import { english } from '@/test/catalog';

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

const create = { type: 'action', name: 'create', label: 'New tag', isBuiltin: true, color: null } as unknown as Action;
const attach = { type: 'action', name: 'attach', label: 'Add existing', isBuiltin: true } as unknown as Action;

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

async function renderManager({
    heading,
    headerActions = [create, attach],
    data = [{ id: 1, name: 'Rust' }],
}: { heading?: string; headerActions?: Action[]; data?: ResourceRecord[] } = {}) {
    const resource = {
        version: 1,
        slug: 'tags',
        modelLabel: 'tag',
        pluralModelLabel: 'tags',
        navigationLabel: 'Tags',
        recordRouteKeyName: 'id',
        recordTitleAttribute: 'name',
        table: {
            columns: [{ component: 'TextColumn', name: 'name', label: 'Name', sortable: false, searchable: false }],
            filters: [],
            filtersLayout: 'dropdown',
            searchable: true,
            recordActions: [],
            toolbarActions: [],
            headerActions,
            paginationPageOptions: [10],
            defaultPaginationPageOption: 10,
        },
    } as unknown as Resource;
    const records = { data, current_page: 1, last_page: 1, per_page: 10, total: data.length, links: [] };
    showPage('/admin/posts/1/tags', {
        panel: { path: '/admin', locale: 'en', catalogUrl: english, timezone: 'UTC' },
        auth: { user: null },
        [managerProp('tags')]: {
            resource,
            records: records as unknown as Records,
            can: {},
            recordActions: {},
            bulkActions: {},
            optionLabels: {},
            query,
        },
    });
    await render(() =>
        part(
            RelationManagerTable,
            {
                name: 'tags',
                owner: { slug: 'posts', recordRouteKeyName: 'id' } as Resource,
                record: { id: 1 } as ResourceRecord,
            },
            heading ? { heading: () => part('h2', null, heading) } : {},
        ),
    );
    return screen.getAllByRole('group', { name: 'Actions' });
}

describe('RelationManagerTable', () => {
    it("fills the create as the page's primary action, as the list's New is", async () => {
        const button = within((await renderManager())[0]).getByRole('button', { name: 'New tag' });
        expect(button.className.split(' ')).not.toContain('bg-card');
    });

    // P72: in a group that never shrinks, the toolbar measured only what it showed, so what it folded never came back
    // and the search gave up its room instead; a narrow list holds them on a row of their own above its search.
    it("sits in the table's toolbar beside its search without a heading, growing into the row's room", async () => {
        const [above, beside] = await renderManager();
        const search = screen.getByRole('textbox', { name: 'Search' });
        const place = beside.parentElement!;
        expect(place.parentElement!.contains(search), 'on the search field’s row').toBe(true);
        expect(place.className.split(' ')).toEqual(
            expect.arrayContaining(['hidden', '@xl/list:block', 'min-w-0', '@xl/list:flex-auto']),
        );
        expect(beside.closest('.shrink-0'), "outside the row's end, which never shrinks").toBeNull();
        expect(above.parentElement!.className.split(' ')).toContain('@xl/list:hidden');
        expect(above.parentElement!.nextElementSibling!.contains(search), 'above the search field’s row').toBe(true);
        for (const actions of [above, beside]) {
            expect(actions.className.split(' ')).toEqual(expect.arrayContaining(['flex-1', 'justify-end']));
            expect(within(actions).getByRole('button', { name: 'Add existing' })).toBeTruthy();
        }
    });

    it('folds into the toolbar of a narrow list without a New button', async () => {
        const all = await renderManager({ headerActions: [attach] });
        expect(all).toHaveLength(1);
        expect(all[0].parentElement!.className.split(' ')).not.toContain('hidden');
        expect(all[0].parentElement!.parentElement!.contains(screen.getByRole('textbox', { name: 'Search' }))).toBe(
            true,
        );
    });

    it('shares the row of a heading', async () => {
        const [actions] = await renderManager({ heading: 'Tags' });
        const heading = screen.getByRole('heading', { name: 'Tags' });
        expect(actions.parentElement).toBe(heading.parentElement);
        expect(actions.parentElement!.contains(screen.getByRole('textbox', { name: 'Search' }))).toBe(false);
    });
});
