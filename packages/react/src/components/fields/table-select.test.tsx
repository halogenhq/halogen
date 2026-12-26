// @vitest-environment jsdom
import type { Select, SelectTable } from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import { http, router, usePage } from '@inertiajs/react';
import { cleanup, fireEvent, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { SelectField as BareSelectField } from '@/components/fields/select';
import { english } from '@/test/catalog';
import { controlled, framed } from '@/test/fields';

const SelectField = framed(BareSelectField);

const url = '/admin/comments';
const post: Select = {
    name: 'post_id',
    label: 'Post',
    required: true,
    searchable: true,
    tableSelect: true,
    relationship: { resource: 'posts', titleAttribute: 'title' },
} as unknown as Select;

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
        vi.mocked(usePage).mockReturnValue({
            props: {
                panel: { path: '/admin', locale: 'en', formattingLocale: 'en', catalogUrl: english },
                auth: { user: null },
            },
        } as unknown as ReturnType<typeof usePage>);
    });

    afterEach(() => {
        cleanup();
        localStorage.clear();
        vi.restoreAllMocks();
    });

    function open(initial: FormDataConvertible, component: Select = post) {
        const field = controlled(
            initial,
            (props) => <SelectField component={component} optionsUrl={url} {...props} />,
            {
                id: component.name,
            },
        );
        fireEvent.click(screen.getByRole('button', { name: `Choose ${component.label} from a table` }));
        return field;
    }
    const row = async (title: string) => (await screen.findByRole('rowheader', { name: title })).closest('tr')!;
    const choose = () => fireEvent.click(screen.getByRole('button', { name: 'Choose' }));

    it('writes the value of the row that the user clicks, and shows its label', async () => {
        const visit = vi.spyOn(router, 'get');
        const { onChange } = open(null);
        expect(await screen.findByRole('dialog', { name: 'Choose Post from a table' })).toBeTruthy();
        fireEvent.click(within(await row('Lifetimes in practice')).getByText('Lifetimes in practice'));
        // A single choice replaces the one before.
        fireEvent.click(within(await row('Ownership in practice')).getByRole('checkbox'));
        expect(screen.queryByRole('checkbox', { name: 'Select page' })).toBeNull();
        expect(onChange).not.toHaveBeenCalled();
        choose();
        expect(onChange).toHaveBeenLastCalledWith('1');
        await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
        expect(screen.getByRole<HTMLInputElement>('combobox').value).toBe('Ownership in practice');
        expect(request.mock.lastCall?.[0].url).toBe('/admin/comments/fields/post_id/table');
        expect(visit).not.toHaveBeenCalled();
    });

    it('keeps the choices of a multiple select as the table moves on, up to its limit', async () => {
        const posts = { ...post, name: 'posts', label: 'Posts', multiple: true, maxItems: 2 } as Select;
        const { onChange } = open([], posts);
        fireEvent.click(within(await row('Ownership in practice')).getByRole('checkbox'));
        fireEvent.input(screen.getByRole('textbox', { name: 'Search' }), { target: { value: 'traits' } });
        fireEvent.click(within(await row('Async traits')).getByRole('checkbox'));
        expect(screen.getByText('2 of 2 selected')).toBeTruthy();
        fireEvent.input(screen.getByRole('textbox', { name: 'Search' }), { target: { value: 'Lifetimes' } });
        fireEvent.click(within(await row('Lifetimes in practice')).getByRole('checkbox'));
        expect(screen.getByText('2 of 2 selected')).toBeTruthy();
        choose();
        expect(onChange).toHaveBeenLastCalledWith(['1', '3']);
    });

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
                (props) => <SelectField component={lead} optionsUrl={url} parentValue={kind} {...props} />,
                {
                    id: 'lead_id',
                },
            );

        shown('meetup');
        expect(screen.queryByRole('button', { name: 'Choose Lead from a table' })).toBeNull();
        cleanup();

        shown('post');
        fireEvent.click(screen.getByRole('button', { name: 'Choose Lead from a table' }));
        await row('Ownership in practice');
        expect(request.mock.lastCall?.[0]).toMatchObject({
            url: '/admin/comments/fields/lead_id/table',
            params: expect.objectContaining({ parent: 'post' }),
        });
    });

    it('links no cell away from the form, and changes nothing on Cancel', async () => {
        const { onChange } = open('1');
        const shown = await row('Ownership in practice');
        expect(within(shown).getByRole('checkbox').getAttribute('aria-checked')).toBe('true');
        expect(within(shown).getByText('Ada')).toBeTruthy();
        expect(screen.queryByRole('link', { name: 'Ada' })).toBeNull();
        fireEvent.click(within(await row('Lifetimes in practice')).getByRole('checkbox'));
        fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
        await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
        expect(onChange).not.toHaveBeenCalled();
    });

    it('says that the table failed to load', async () => {
        request.mockRejectedValueOnce(new Error('offline'));
        open(null);
        expect((await screen.findByRole('alert')).textContent).toBe("Couldn't load the table. Try again.");
    });

    it('has no button where the select is locked or opens no table', () => {
        controlled(null, (props) => (
            <SelectField component={{ ...post, readOnly: true }} optionsUrl={url} {...props} />
        ));
        controlled(null, (props) => (
            <SelectField component={{ ...post, tableSelect: undefined }} optionsUrl={url} {...props} />
        ));
        expect(screen.queryByRole('button', { name: 'Choose Post from a table' })).toBeNull();
    });
});
