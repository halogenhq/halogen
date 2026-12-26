// @vitest-environment jsdom
import type { Select, SelectTable } from '@halogenhq/core';
import { http } from '@inertiajs/svelte';
import { screen } from '@testing-library/svelte';
import { fireEvent } from '@/test/events';
import { cleanup, showPage } from '@/test/draw.svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { part } from '@/test/parts';
import { SelectField as BareSelectField } from '@/components/fields/select';
import { english } from '@/test/catalog';
import { controlled, framed } from '@/test/fields';

const SelectField = framed(BareSelectField);

const url = '/admin/comments';
const titles = ['Ownership in practice', 'Lifetimes in practice', 'Async traits'];

// Two records a page. The select writes the posts' IDs, and the table tells its rows by their slugs.
function answer(params: Record<string, unknown>): SelectTable {
    const page = Number(params.page ?? 1);
    const search = typeof params.search === 'string' ? params.search : '';
    const found = titles.filter((title) => title.includes(search));
    const shown = found.slice((page - 1) * 2, page * 2);
    const id = (title: string) => titles.indexOf(title) + 1;
    return {
        resource: {
            slug: 'posts',
            modelLabel: 'Post',
            pluralModelLabel: 'Posts',
            navigationLabel: 'Posts',
            recordRouteKeyName: 'slug',
            recordTitleAttribute: 'title',
            form: { columns: {}, components: [] },
            table: {
                columns: [
                    { component: 'TextColumn', name: 'title', label: 'Title', sortable: true, searchable: true },
                    { component: 'TextColumn', name: 'author', label: 'Author', sortable: false, searchable: false },
                ],
                filters: [],
                recordActions: [],
                toolbarActions: [],
                headerActions: [],
                searchable: true,
                paginationPageOptions: [2],
                maxSelectableRecords: 100,
            },
        },
        records: {
            data: shown.map((title) => ({
                slug: title.toLowerCase().replaceAll(' ', '-'),
                title,
                author: 'Ada',
                $cells: { author: { url: '/admin/staff/1' } },
            })),
            current_page: page,
            from: 1,
            to: shown.length,
            per_page: 2,
            last_page: Math.ceil(found.length / 2),
            total: found.length,
            links: [],
        },
        options: shown.map((title) => ({ value: String(id(title)), label: title })),
        query: { search, searchColumns: {}, sort: [], filters: {}, page, perPage: 2 },
    } as unknown as SelectTable;
}

describe('a select that chooses from a table', () => {
    const request = vi.fn(async ({ params }: { url: string; params: Record<string, unknown> }) => ({
        data: JSON.stringify(answer(params)),
    }));

    beforeEach(() => {
        request.mockClear();
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        showPage('/admin', {
            panel: { path: '/admin', locale: 'en', formattingLocale: 'en', catalogUrl: english },
            auth: { user: null },
        });
    });

    afterEach(() => {
        cleanup();
        localStorage.clear();
        vi.restoreAllMocks();
    });

    const row = async (title: string) => (await screen.findByRole('rowheader', { name: title })).closest('tr')!;
    it("offers the table of the type that a polymorphic relation's type field holds, and asks for it", async () => {
        const lead = {
            name: 'lead_id',
            label: 'Lead',
            searchable: true,
            searchResults: true,
            optionsFrom: 'lead_type',
            typeModals: { post: { tableSelect: true } },
        } as unknown as Select;
        const shown = (kind: string) =>
            controlled(
                null,
                (props) => part(SelectField, { component: lead, optionsUrl: url, parentValue: kind, ...props }),
                {
                    id: 'lead_id',
                },
            );

        shown('meetup');
        expect(screen.queryByRole('button', { name: 'Choose Lead from a table' })).toBeNull();
        cleanup();

        shown('post');
        await fireEvent.click(screen.getByRole('button', { name: 'Choose Lead from a table' }));
        await row('Ownership in practice');
        expect(request.mock.lastCall?.[0]).toMatchObject({
            url: '/admin/comments/fields/lead_id/table',
            params: expect.objectContaining({ parent: 'post' }),
        });
    });
});
