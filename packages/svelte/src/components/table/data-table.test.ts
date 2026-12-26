// @vitest-environment jsdom
import type {
    Action,
    Records,
    RecordAbilities,
    RecordActionsPosition,
    Resource,
    ResourceRecord,
    TableQuery,
} from '@halogenhq/core';
import { contextOffers } from '@halogenhq/core/assistant-context';
import { ROW_PROPS } from '@halogenhq/core/table';
import { http, router } from '@inertiajs/svelte';
import { fireEvent, screen, waitFor, within } from '@testing-library/svelte';
import { cleanup, render, showPage } from '@/test/draw.svelte';
import { pathOf, textOf } from '@/test/events';
import { part } from '@/test/parts';
import { tick } from 'svelte';
import { shortcuts } from '@ui-sdk/svelte/shortcuts';
import { afterEach, beforeEach, describe, expect, it, onTestFinished, vi } from 'vitest';
import translations from '@halogenhq/core/lang/en.json';
import DataTable from '@/components/table/data-table.svelte';
import type { DataTableProps } from '@/components/table/data-table-props';

// Inertia's infinite scroll needs the app's context, which the table's own tests leave out.
vi.mock('@/components/table/data-table-scroll.svelte', () => import('@/test/children.svelte'));

const column = (name: string, label: string) => ({
    component: 'TextColumn',
    name,
    label,
    sortable: false,
    searchable: false,
    toggleable: false,
});

function resource(position?: RecordActionsPosition, table: Partial<Resource['table']> = {}): Resource {
    return {
        version: 1,
        slug: 'posts',
        modelLabel: 'post',
        pluralModelLabel: 'posts',
        navigationLabel: 'Posts',
        recordRouteKeyName: 'id',
        recordTitleAttribute: 'title',
        table: {
            columns: [column('title', 'Title'), column('status', 'Status')],
            filters: [],
            filtersLayout: 'dropdown',
            recordActions: [{ type: 'action', name: 'edit', label: 'Edit', isBuiltin: true }],
            toolbarActions: [{ type: 'action', name: 'delete', label: 'Delete', isBuiltin: true }],
            headerActions: [],
            paginationPageOptions: [10],
            defaultPaginationPageOption: 10,
            recordActionsPosition: position,
            ...table,
        },
    } as unknown as Resource;
}

const data: ResourceRecord[] = [
    { id: 1, title: 'Rust in production', status: 'published' },
    { id: 2, title: 'Draft: async traits', status: 'draft' },
];

const records = {
    data,
    current_page: 1,
    last_page: 1,
    per_page: 10,
    total: 2,
    from: 1,
    to: 2,
    links: [],
} as unknown as Records;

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

async function renderTable(
    position?: RecordActionsPosition,
    table: Partial<Resource['table']> = {},
    props: Partial<DataTableProps> = {},
    slots: Parameters<typeof part>[2] = {},
) {
    const keys = Object.fromEntries(data.map((record) => [String(record.id), record]));
    await render(() =>
        part(
            DataTable,
            {
                resource: resource(position, table),
                records,
                can: Object.fromEntries(Object.keys(keys).map((key) => [key, ['view', 'update']])) as RecordAbilities,
                recordActions: Object.fromEntries(Object.keys(keys).map((key) => [key, { edit: {} }])),
                bulkActions: Object.fromEntries(Object.keys(keys).map((key) => [key, ['delete']])),
                query,
                ...props,
            },
            slots,
        ),
    );
    return screen.queryByRole('table')!;
}

beforeEach(() => {
    showPage('/admin/posts', { panel: { path: '/admin' } });
    vi.spyOn(router, 'get').mockImplementation(() => {});
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

const t = (key: keyof typeof translations) => translations[key];

it("links each row and its Edit to the record's page with the list that the page shows", async () => {
    const recordActions = { '1': { edit: { url: '/admin/posts/1/edit' } }, '2': { edit: { url: '/elsewhere' } } };
    const shown = { recordActions, query: { ...query, search: 'rust' } };
    const edits = () => screen.getAllByRole('link', { name: 'Edit' }).map((link) => pathOf(link));
    const table = await renderTable(undefined, { recordClick: 'select' }, shown);
    expect(edits()).toEqual(['/admin/posts/1/edit?list=search%3Drust', '/elsewhere']);
    expect(within(table).queryByRole('link', { name: 'Rust in production' })).toBeNull();

    cleanup();
    const opening = await renderTable(undefined, {}, shown);
    expect(pathOf(within(opening).getByRole('link', { name: 'Rust in production' }))).toBe(
        '/admin/posts/1/edit?list=search%3Drust',
    );
});

describe('the table’s chrome', () => {
    it('tints a selected row and marks the header checkbox mixed while some rows are selected', async () => {
        const table = await renderTable();
        const [first, second] = within(table).getAllByRole('row').slice(1);
        expect(first.getAttribute('aria-selected')).toBe('false');

        await fireEvent.click(within(first).getByRole('checkbox'));
        expect(first.dataset.state).toBe('selected');
        expect(first.getAttribute('aria-selected')).toBe('true');
        expect(second.dataset.state).toBeUndefined();
        const page = within(table).getByRole('checkbox', { name: t('table.selection.select_page') });
        expect(page.getAttribute('aria-checked')).toBe('mixed');
        expect(page.hasAttribute('data-indeterminate')).toBe(true);
        expect(page.querySelector('svg')?.classList).toContain('lucide-minus');
        expect([...page.classList]).toEqual(
            expect.arrayContaining(['data-indeterminate:bg-primary', 'data-indeterminate:text-primary-foreground']),
        );
        await fireEvent.click(within(second).getByRole('checkbox'));
        expect(page.getAttribute('aria-checked')).toBe('true');
        expect(page.querySelector('svg')?.classList).toContain('lucide-check');
    });

    it('heads each row with its title, and names its controls after its record', async () => {
        const [row] = within(await renderTable())
            .getAllByRole('row')
            .slice(1);
        const title = within(row).getByRole('rowheader', { name: 'Rust in production' });
        expect(title.getAttribute('scope')).toBe('row');
        expect(within(row).getByRole('checkbox', { name: 'Select Rust in production' })).toBeTruthy();
        expect(within(row).getByRole('button', { name: 'Open actions for Rust in production' })).toBeTruthy();
    });

    it('shows a row’s state across all of its cells, the pinned ones over their own surface', async () => {
        const [row] = within(await renderTable())
            .getAllByRole('row')
            .slice(1);
        await fireEvent.click(within(row).getByRole('checkbox'));
        expect(row.dataset.state).toBe('selected');
        const pinned = [...row.querySelectorAll<HTMLElement>('[data-pinned]')];
        expect(pinned.map((cell) => cell.dataset.pinned)).toEqual(['start', 'start', 'end']);
        for (const cell of pinned) {
            // Opaque, since the other cells scroll under it, with the row's fill over it.
            expect(cell.classList).toContain('bg-card');
            // Above a link's coarse target (z-1), which scrolls under it too.
            expect(cell.classList).toContain('z-2');
            expect(cell.classList).toContain('group-data-[state=selected]/row:from-muted');
            expect(cell.classList).toContain('group-hover/row:from-muted/50');
        }
    });

    it('marks its header, rows and cells with the frozen CSS hooks, a selected row selected', async () => {
        const table = await renderTable();
        expect(table.querySelector('thead')?.hasAttribute('data-halogen-table-header')).toBe(true);
        const [row] = within(table).getAllByRole('row').slice(1);
        expect(row.getAttribute('data-halogen-table-row')).toBe('');
        expect(row.getAttribute('data-halogen-state')).toBe('unselected');
        const cells = [...row.children];
        expect(cells.every((cell) => cell.hasAttribute('data-halogen-table-cell'))).toBe(true);
        expect(cells.some((cell) => cell.getAttribute('data-halogen-table-cell') === 'title')).toBe(true);
        await fireEvent.click(within(row).getByRole('checkbox'));
        expect(row.getAttribute('data-halogen-state')).toBe('selected');
    });

    it("keeps each row at least the density's row height", async () => {
        const table = await renderTable();
        expect(table.closest('[data-halogen-density]')).not.toBeNull();
        for (const row of within(table).getAllByRole('row').slice(1)) expect(row.classList).toContain('h-[2.5rem]');
    });

    it('pins the selection, the title and the actions, which come last by default', async () => {
        const heads = within(await renderTable()).getAllByRole('columnheader');
        expect(heads.map((head) => head.dataset.pinned ?? null)).toEqual(['start', 'start', null, 'end']);
        expect(heads.map((head) => head.dataset.pinEdge ?? null)).toEqual([null, 'start', null, 'end']);
        // The selection's width, which TanStack knows before the table lays out.
        expect(heads[1].style.insetInlineStart).toBe('var(--pin-start-1, 40px)');
        // A pixel over the box's end, so that no cell shows past the actions as it scrolls under them.
        expect(heads[3].style.insetInlineEnd).toBe('var(--pin-end-0, -1px)');
    });

    it("draws a hairline at a pinned column's edge while columns scroll under it, which a dark card shows", async () => {
        const [, title, , actions] = within(await renderTable()).getAllByRole('columnheader');
        expect(title.classList).toContain('after:border-s');
        expect(title.classList).toContain('after:border-border');
        expect(title.classList).toContain('group-data-[scrolled-start]/table:after:opacity-100');
        expect(actions.classList).toContain('after:border-e');
        expect(actions.classList).toContain('group-data-[scrolled-end]/table:after:opacity-100');
    });

    it("fills its title's column, whose width the table sizes by the title's measure", async () => {
        const table = await renderTable(undefined, { columns: [column('title', 'Title'), column('status', 'Status')] });
        const title = within(table).getByText('Rust in production').closest('th')!.firstElementChild!;
        expect(title.className).toContain('max-w-[var(--title-measure,--spacing(50))]');
        expect(title.className).toMatch(/(^|\s)min-w-full(\s|$)/);
    });

    it('keeps an end-aligned title to the end of its cell, under its header', async () => {
        const table = await renderTable(undefined, { columns: [{ ...column('title', 'Title'), alignment: 'end' }] });
        const title = within(table).getByText('Rust in production').closest('th')!.firstElementChild!;
        expect(title.className).toContain('ms-auto');
    });

    it("states a cell's alignment, which its value, its description and its list's items follow", async () => {
        const table = await renderTable(undefined, {
            columns: [column('title', 'Title'), { ...column('views', 'Views'), alignment: 'end', width: '8rem' }],
        });
        const cells = within(table).getAllByRole('row')[1].querySelectorAll<HTMLElement>('[data-column]');
        expect(Array.from(cells, (cell) => [cell.dataset.align, cell.dataset.fluid])).toEqual([
            [undefined, ''],
            ['end', undefined],
        ]);
    });

    it("places a cell's content in the height of its row by its column's vertical alignment", async () => {
        const table = await renderTable(undefined, {
            columns: [
                { ...column('title', 'Title'), verticalAlignment: 'start' },
                { ...column('status', 'Status'), verticalAlignment: 'end' },
                column('views', 'Views'),
            ],
        });
        const cells = within(table).getAllByRole('row')[1].querySelectorAll('[data-column]');
        expect(Array.from(cells, (cell) => cell.className.match(/\balign-\w+/g))).toEqual([
            ['align-top'],
            ['align-bottom'],
            ['align-middle'],
        ]);
    });

    it('cuts the title to one line with an ellipsis, and shows it whole in a tooltip while it is cut (UX-015)', async () => {
        const widths = {
            scrollWidth: vi.spyOn(HTMLElement.prototype, 'scrollWidth', 'get'),
            clientWidth: vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get'),
        };
        widths.scrollWidth.mockImplementation(function (this: HTMLElement) {
            return this.matches('[data-row-link] .truncate') && this.textContent?.startsWith('Rust') ? 240 : 0;
        });
        widths.clientWidth.mockReturnValue(192);
        const table = await renderTable();
        const link = within(table).getByRole('link', { name: 'Rust in production' });
        const line = link.querySelector('.truncate')!;
        expect(line.className).toMatch(/(^|\s)block truncate/);
        const triggers = table.querySelectorAll('[data-slot="tooltip-trigger"]');
        expect(Array.from(triggers, (trigger) => textOf(trigger))).toEqual(['Rust in production']);
        await fireEvent.pointerEnter(triggers[0]);
        expect(textOf(screen.getByRole('tooltip', { hidden: true }))).toBe('Rust in production');
    });

    it('stripes every other row', async () => {
        const [, second] = within(await renderTable(undefined, { striped: true }))
            .getAllByRole('row')
            .slice(1);
        expect(second.classList).toContain('bg-muted');
    });

    // Its pinned edge would otherwise draw an empty strip at the card's end.
    it('leaves the actions column out of a page whose rows have no action to show, or that has no rows', async () => {
        const heads = (table: HTMLElement) =>
            within(table)
                .getAllByRole('columnheader')
                .map((head) => textOf(head));
        expect(heads(await renderTable(undefined, {}, { recordActions: {} }))).not.toContain(t('table.actions.label'));
        cleanup();

        // A page without rows draws no header at all, its actions' column with the rest.
        const empty = { ...records, data: [], total: 0, from: null, to: null } as unknown as Records;
        expect(
            within(await renderTable(undefined, {}, { records: empty })).queryAllByRole('columnheader'),
        ).toHaveLength(0);
        cleanup();

        expect(heads(await renderTable())).toContain(t('table.actions.label'));
    });

    it('moves the actions before the checkboxes, or between them and the columns', async () => {
        const before = within(await renderTable('beforeCells')).getAllByRole('columnheader');
        expect(textOf(before[0])).toBe(t('table.actions.label'));
        expect(before.map((head) => head.dataset.pinned ?? null)).toEqual(['start', 'start', 'start', null]);
        cleanup();

        const between = within(await renderTable('beforeColumns')).getAllByRole('columnheader');
        expect(within(between[0]).queryByRole('checkbox')).not.toBeNull();
        expect(textOf(between[1])).toBe(t('table.actions.label'));
    });
});

// Shows the table as a phone does, below `sm`.
function onPhone() {
    vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390);
}

describe('the shortcuts of the row actions', () => {
    const archive: Action = { name: 'archive', label: 'Archive', requiresConfirmation: false, keyBindings: 'a' };

    it.each(['table', 'cards'])('register once in the %s, and run on the record that has the focus', async (layout) => {
        if (layout === 'cards') onPhone();
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        await renderTable(
            undefined,
            { recordActions: [archive] },
            { recordActions: { 1: { archive: {} }, 2: { archive: {} } } },
        );
        await vi.dynamicImportSettled();
        await tick();
        for (const button of screen.getAllByRole('button', { name: 'Archive' })) {
            button.focus();
            await tick();
            expect(shortcuts.list().filter(({ description }) => description === 'Archive')).toHaveLength(1);
            await fireEvent.keyDown(button, { key: 'a', code: 'KeyA' });
        }
        expect(post.mock.calls.map(([url]) => url)).toEqual([
            '/admin/posts/1/actions/archive',
            '/admin/posts/2/actions/archive',
        ]);
        (document.activeElement as HTMLElement).blur();
        await tick();
        await fireEvent.keyDown(document.body, { key: 'a', code: 'KeyA' });
        expect(post).toHaveBeenCalledTimes(2);
    });
});

describe('cards', () => {
    // U2: a card holds its record's places alone, compact, with its selection, its link and its actions on one line.
    it('lays each record out as a compact card on a phone, by the places its columns take', async () => {
        onPhone();
        await renderTable(undefined, {
            columns: [
                { ...column('title', 'Title'), sortable: true, card: 'title' },
                { ...column('status', 'Status'), card: 'meta' },
                column('body', 'Body'),
            ],
        } as Partial<Resource['table']>);
        expect(screen.queryByRole('table')).toBeNull();
        const cards = within(await screen.findByRole('list', { name: 'Posts' })).getAllByRole('listitem');
        expect(cards).toHaveLength(2);
        expect(within(cards[0]).getByRole('link', { name: 'Rust in production' })).not.toBeNull();
        expect(textOf(within(cards[0]).getByRole('term'))).toBe('Status');
        expect(textOf(within(cards[0]).getByRole('definition'))).toBe('published');
        expect(within(cards[0]).queryByText('Body')).toBeNull();
        expect(within(cards[0]).getByRole('checkbox', { name: /^Select (?!page)/ })).not.toBeNull();
        // On the first line alone, so the lines under it take the card's width.
        expect(
            within(cards[0])
                .getByRole('button', { name: /^Open actions for / })
                .closest('.float-end'),
        ).not.toBeNull();
    });

    it('leaves nothing under a card that has its title alone', async () => {
        onPhone();
        await renderTable(undefined, { columns: [{ ...column('title', 'Title'), card: 'title' }] });
        const [card] = within(await screen.findByRole('list', { name: 'Posts' })).getAllByRole('listitem');
        const under = card.querySelector('[data-column="title"]')!.nextElementSibling!;
        expect(under.matches(':empty')).toBe(true);
    });

    it("opens a card's record from its blank space, and leaves its controls alone", async () => {
        onPhone();
        await renderTable();
        const [card] = within(await screen.findByRole('list', { name: 'Posts' })).getAllByRole('listitem');
        const followed = vi.fn((event: Event) => event.preventDefault());
        card.querySelector('a[data-row-link]')!.addEventListener('click', followed);
        await fireEvent.click(within(card).getByRole('checkbox', { name: /^Select / }));
        expect(followed).not.toHaveBeenCalled();
        await fireEvent.click(card);
        expect(followed).toHaveBeenCalledOnce();
    });

    it('leads a card with its image, whose box stays in place where the image fails or the record has none', async () => {
        onPhone();
        await renderTable(
            undefined,
            {
                columns: [
                    {
                        ...column('cover', 'Cover'),
                        component: 'ImageColumn',
                        decorative: true,
                        size: 40,
                        card: 'image',
                    },
                    { ...column('title', 'Title'), card: 'title' },
                ],
            } as Partial<Resource['table']>,
            {
                records: {
                    ...records,
                    data: [{ ...data[0], cover: '/covers/rust.png' }, data[1]],
                } as unknown as Records,
            },
        );
        const cards = within(await screen.findByRole('list', { name: 'Posts' })).getAllByRole('listitem');
        const [shown, absent] = cards.map((card) => card.querySelector<HTMLElement>('[data-column="cover"]')!);
        expect(shown.querySelector('img')!.getAttribute('src')).toBe('/covers/rust.png');
        expect(absent.querySelector('img')).toBeNull();
        expect([shown.style.width, absent.style.width]).toEqual(['40px', '40px']);
        await fireEvent.error(shown.querySelector('img')!);
        expect(shown.querySelector('img')).toBeNull();
        expect([shown.style.width, shown.style.height]).toEqual(['40px', '40px']);
    });

    it('shows an image that is the only column once, as the title that links to the record', async () => {
        onPhone();
        await renderTable(
            undefined,
            {
                columns: [{ ...column('cover', 'Cover'), component: 'ImageColumn', decorative: true, card: 'image' }],
            } as Partial<Resource['table']>,
            {
                records: { ...records, data: [{ ...data[0], cover: '/covers/rust.png' }] } as unknown as Records,
            },
        );
        const card = within(await screen.findByRole('list', { name: 'Posts' })).getByRole('listitem');
        expect(card.querySelectorAll('img')).toHaveLength(1);
        expect(card.querySelector('a[data-row-link] img')).not.toBeNull();
    });

    it("opens a card's image beside its title, which goes on leading to the record", async () => {
        onPhone();
        const photo = { name: 'a.png', type: 'image/png', viewer: 'image', url: '/a.png' };
        await renderTable(
            undefined,
            {
                columns: [
                    {
                        ...column('cover', 'Cover'),
                        component: 'ImageColumn',
                        alt: 'Hall',
                        openable: true,
                        card: 'image',
                    },
                    { ...column('title', 'Title'), card: 'title' },
                ],
            } as Partial<Resource['table']>,
            { records: { ...records, data: [{ ...data[0], cover: photo }] } as unknown as Records },
        );
        const card = within(await screen.findByRole('list', { name: 'Posts' })).getByRole('listitem');
        const opener = within(card).getByRole('button', { name: 'Open Hall' });
        expect(opener.closest('a')).toBeNull();
        expect(card.querySelector('a[data-row-link]')).not.toBeNull();
        await fireEvent.click(opener);
        await vi.dynamicImportSettled();
        await tick();
        // The card's styles cap an image, which a zoomed one passes.
        expect(card.contains(screen.getByRole('dialog', { name: 'a.png' }))).toBe(false);
    });

    it("keeps the checkbox's room on a card that can't be selected, so that its lines start where the others' do", async () => {
        onPhone();
        await renderTable(
            undefined,
            { columns: [{ ...column('title', 'Title'), card: 'title' }] } as Partial<Resource['table']>,
            {
                bulkActions: { 1: ['delete'] },
            },
        );
        const [selectable, mine] = within(await screen.findByRole('list', { name: 'Posts' })).getAllByRole('listitem');
        expect(within(selectable).queryByRole('checkbox')).not.toBeNull();
        expect(within(mine).queryByRole('checkbox')).toBeNull();
        const room = (mine.firstElementChild as HTMLElement).firstElementChild as HTMLElement;
        expect(room.getAttribute('aria-hidden')).toBe('true');
        expect(room.className.split(' ')).toEqual(expect.arrayContaining(['size-4', 'shrink-0']));
    });

    it('keeps the meta level with its labels, uncut by its pair (UX-038, UX-040)', async () => {
        onPhone();
        await renderTable(undefined, {
            columns: [
                { ...column('title', 'Title'), card: 'title' },
                { ...column('status', 'Status'), card: 'meta' },
                { ...column('id', 'Pinned'), component: 'IconColumn', boolean: true, card: 'meta' },
            ],
        } as Partial<Resource['table']>);
        const [card] = within(await screen.findByRole('list', { name: 'Posts' })).getAllByRole('listitem');
        const [meta, icon] = within(card).getAllByRole('definition');
        // P72: a label sits on its value's first line, and centres on a value without text, which has no baseline.
        expect(meta.parentElement!.className.split(' ')).toContain('items-baseline');
        expect(icon.parentElement!.className.split(' ')).toContain('items-center');
        expect(meta.className).not.toMatch(/(^|\s)(truncate|overflow-hidden)(\s|$)/);
        expect(textOf(meta.querySelector('.truncate'))).toBe('published');
    });

    // A table selects its page from its header's checkbox, which cards have no header to hold.
    it('selects every card of the page from the toolbar’s checkbox', async () => {
        onPhone();
        await renderTable();
        const page = await screen.findByRole('checkbox', { name: t('table.selection.select_page') });
        expect(page.compareDocumentPosition(screen.getByRole('list', { name: 'Posts' }))).toBe(
            Node.DOCUMENT_POSITION_FOLLOWING,
        );
        await fireEvent.click(page);
        await tick();
        for (const row of screen.getAllByRole('checkbox', { name: /^Select (?!page)/ }))
            expect(row.getAttribute('aria-checked')).toBe('true');
        expect(page.getAttribute('aria-checked')).toBe('true');
    });

    it('puts the badge first on the meta line, where it lines up from card to card', async () => {
        onPhone();
        await renderTable(undefined, {
            columns: [
                { ...column('title', 'Title'), card: 'title' },
                { ...column('id', 'ID'), card: 'meta' },
                { ...column('status', 'Status'), card: 'badge' },
            ],
        } as Partial<Resource['table']>);
        const [card] = within(await screen.findByRole('list', { name: 'Posts' })).getAllByRole('listitem');
        const title = card.querySelector<HTMLElement>('[data-column="title"]')!;
        expect(title.className).toContain('wrap-break-word');
        expect(title.className).not.toContain('wrap-anywhere');
        const terms = within(card).getAllByRole('term');
        expect(terms.map((term) => textOf(term))).toEqual(['Status', 'ID']);
        expect(terms[0].className).toBe('sr-only');
    });

    // One line under the title, as a table's row has, with the mark that the eye runs down first on it.
    it("leads the line under the title with a select's swatch, and puts the action on the facts' first line", async () => {
        onPhone();
        const section = {
            ...column('section', 'Section'),
            component: 'SelectColumn',
            card: 'meta',
            options: [{ value: 'news', label: 'News' }],
        };
        await renderTable(
            undefined,
            {
                columns: [
                    { ...column('title', 'Title'), card: 'title' },
                    { ...column('author', 'Author'), card: 'meta' },
                    section,
                ],
                recordActions: [{ type: 'action', name: 'publish', label: 'Publish' }],
            } as unknown as Partial<Resource['table']>,
            {
                recordActions: { 1: { publish: {} } },
                records: {
                    ...records,
                    data: [
                        {
                            ...data[0],
                            author: 'Bao Le',
                            section: 'news',
                            $cells: { title: { description: 'Why it matters' }, section: { color: 'info' } },
                        },
                        { ...data[1], author: 'Bao Le', section: 'news', $cells: { section: { color: 'info' } } },
                    ],
                } as unknown as Records,
            } as Partial<DataTableProps>,
        );
        const [first, second] = within(await screen.findByRole('list', { name: 'Posts' })).getAllByRole('listitem');
        await within(first).findByText('News');
        const line = first.querySelector('[data-cell-description]')!.parentElement!;
        expect(textOf(line)).toBe('Section: News Why it matters');
        expect(within(first).getByRole('link', { name: 'Rust in production' })).toBeTruthy();
        const terms = (card: HTMLElement) =>
            within(card)
                .getAllByRole('term')
                .map((term) => textOf(term));
        expect(terms(first)).toEqual(['Author']);
        const facts = within(first).getByRole('term').closest('dl')!.parentElement!;
        expect(facts.contains(within(first).getByRole('button', { name: 'Publish' }))).toBe(true);
        // The facts flow around the action, so that a line under it keeps the card's whole width.
        const action = facts.firstElementChild!;
        expect(action.classList).toContain('float-end');
        expect(textOf(action)).toBe('Publish');
        expect(action.nextElementSibling!.classList).not.toContain('flex');
        // Without a line under its title, the swatch is a fact as any other.
        expect(terms(second)).toEqual(['Author', 'Section']);
    });

    it("wraps a card's date and cuts its other facts", async () => {
        onPhone();
        await renderTable(
            undefined,
            {
                columns: [
                    { ...column('title', 'Title'), card: 'title' },
                    { ...column('created_at', 'Created at'), format: 'datetime', card: 'meta' },
                    { ...column('status', 'Status'), card: 'meta' },
                ],
            } as Partial<Resource['table']>,
            {
                records: {
                    ...records,
                    data: [{ ...data[0], created_at: '2026-12-30T11:00:00Z' }],
                } as unknown as Records,
            },
        );
        const [card] = within(await screen.findByRole('list', { name: 'Posts' })).getAllByRole('listitem');
        const [date, status] = within(card).getAllByRole('definition');
        expect(date.querySelector('time')).toBeTruthy();
        expect(date.querySelector('.truncate')).toBeNull();
        expect(status.querySelector('.truncate')).toBeTruthy();
    });

    it('leaves a blank value off a card, unless its column stands something in for it', async () => {
        onPhone();
        await renderTable(
            undefined,
            {
                columns: [
                    { ...column('title', 'Title'), card: 'title' },
                    { ...column('sent', 'Sent'), card: 'meta' },
                    { ...column('views', 'Views'), card: 'meta', placeholder: 'Not counted' },
                    { ...column('likes', 'Likes'), card: 'meta', default: 0 },
                ],
            } as Partial<Resource['table']>,
            { records: { ...records, data: [data[0]] } as unknown as Records },
        );
        const card = within(await screen.findByRole('list', { name: 'Posts' })).getByRole('listitem');
        expect(
            within(card)
                .getAllByRole('term')
                .map((term) => textOf(term)),
        ).toEqual(['Views', 'Likes']);
    });

    it('titles a card with its only column once, though the column is its badge', async () => {
        onPhone();
        await renderTable(undefined, { columns: [{ ...column('title', 'Title'), card: 'badge' }] } as Partial<
            Resource['table']
        >);
        const cards = within(await screen.findByRole('list', { name: 'Posts' })).getAllByRole('listitem');
        expect(within(cards[0]).getAllByText('Rust in production')).toHaveLength(1);
    });

    it('keeps a phone’s Filters button and its count beside the search, and opens the sort from an icon', async () => {
        onPhone();
        await renderTable(
            undefined,
            {
                searchable: true,
                columns: [{ ...column('title', 'Title'), sortable: true }, column('status', 'Status')],
                filters: [{ component: 'TernaryFilter', name: 'featured', label: 'Featured' }],
            } as Partial<Resource['table']>,
            { query: { ...query, filters: { featured: '1' } } },
        );
        expect(await screen.findByRole('button', { name: 'Filters 1' })).not.toBeNull();
        const display = screen.getByRole('button', { name: t('table.display') });
        expect(within(display).getByText(t('table.display')).className).toBe('@max-md/list:sr-only');
        // jsdom has no Web Animations, with which the sheet dims the page behind it as it rises.
        const animation = { finished: Promise.resolve(), currentTime: 0 };
        for (const method of ['cancel', 'pause', 'play', 'finish', 'addEventListener', 'removeEventListener'])
            Object.assign(animation, { [method]: () => {} });
        Element.prototype.animate = () => animation as unknown as Animation;
        try {
            await fireEvent.click(display);
            const sheet = await screen.findByRole('dialog', { name: t('table.display') });
            expect(sheet.dataset.presentation).toBe('sheet');
            expect(await within(sheet).findByRole('combobox', { name: t('table.sort.label') })).not.toBeNull();
        } finally {
            delete (Element.prototype as Partial<Element>).animate;
        }
    });

    it('keeps the table on a phone for a table without stacking', async () => {
        onPhone();
        await renderTable(undefined, { withoutStackedOnMobile: true });
        expect(screen.getByRole('table')).not.toBeNull();
    });
});

describe('table options', () => {
    it('heads the table, groups its columns and tints the rows that the server colors', async () => {
        const table = await renderTable(undefined, {
            heading: 'Moderation',
            description: 'What waits for a moderator.',
            columnGroups: [{ label: 'Publishing', columns: ['status'] }],
            striped: true,
        });
        expect(screen.getByRole('heading', { name: 'Moderation' })).not.toBeNull();
        expect(screen.getByText('What waits for a moderator.')).not.toBeNull();
        expect(within(table).getByRole('columnheader', { name: 'Publishing' }).getAttribute('colspan')).toBe('1');
        // A column outside a group heads both rows, so the groups' row draws no empty cell over it.
        const [groups, labels] = within(table).getAllByRole('row');
        expect(groups.querySelector('td')).toBeNull();
        const spanning = within(groups).getByRole('columnheader', { name: 'Title' });
        expect(spanning.getAttribute('rowspan')).toBe('2');
        expect(spanning.classList, 'it stands in the middle of them').toContain('align-middle');
        expect(
            within(labels)
                .getAllByRole('columnheader')
                .map((head) => textOf(head)),
        ).toEqual(['Status']);
        cleanup();

        // Without a group that shows, the header is one row.
        const ungrouped = await renderTable(undefined, {
            columnGroups: [{ label: 'Publishing', columns: ['published_at'] }],
        });
        expect(ungrouped.querySelectorAll('thead tr')).toHaveLength(1);
        expect(within(ungrouped).queryByRole('columnheader', { name: 'Publishing' })).toBeNull();
        cleanup();

        data[1].$color = 'danger';
        try {
            const rows = within(await renderTable())
                .getAllByRole('row')
                .slice(1);
            expect(rows[1].className).toContain('color-danger');
            expect(rows[0].className).not.toContain('color-danger');
        } finally {
            delete data[1].$color;
        }
    });

    it('expands a row to its expansion, whose entries load from the record as it expands', async () => {
        const request = vi.fn().mockResolvedValue({
            data: JSON.stringify({ values: { body: 'The whole comment' }, urls: {} }),
        });
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const table = await renderTable(undefined, {
            expansion: { components: [{ component: 'TextEntry', name: 'body', label: 'Comment' }] },
        } as unknown as Partial<Resource['table']>);
        const toggle = await within(table).findByRole('button', { name: 'Show more of Rust in production' });
        await fireEvent.click(toggle);
        await tick();
        expect(toggle.getAttribute('aria-expanded')).toBe('true');
        expect(await screen.findByText('The whole comment')).not.toBeNull();
        expect(request).toHaveBeenCalledWith(expect.objectContaining({ url: '/admin/posts/1/expansion' }));
    });

    it('selects a row on a click, for a table whose rows select', async () => {
        const [first] = within(await renderTable(undefined, { recordClick: 'select' }))
            .getAllByRole('row')
            .slice(1);
        await fireEvent.click(within(first).getByText('published'));
        expect(first.dataset.state).toBe('selected');
    });

    it('leads a simple resource’s rows to the list’s modal rather than the edit page', async () => {
        const table = await renderTable(
            undefined,
            {},
            {
                editInModal: { url: (record) => `/admin/posts?edit=${record.id}`, only: ['recordModal'] },
            },
        );
        const [first] = within(table).getAllByRole('row').slice(1);
        expect(pathOf(within(first).getByRole('link', { name: 'Rust in production' }))).toBe('/admin/posts?edit=1');
    });

    it("pins the record's title column where it has no link of its own, and links the row from the next", async () => {
        const table = await renderTable(undefined, {
            columns: [{ ...column('title', 'Title'), copyable: true }, column('status', 'Status')],
        } as Partial<Resource['table']>);
        const heads = within(table).getAllByRole('columnheader');
        expect(heads.map((head) => textOf(head)).slice(1, 3)).toEqual(['Title', 'Status']);
        expect(heads[1].dataset.pinned).toBe('start');
        const [first] = within(table).getAllByRole('row').slice(1);
        expect(textOf(first.querySelector('[data-row-link]'))).toBe('published');
    });

    it('keeps a row’s link in its next column where its title links to a URL of its own', async () => {
        const linked = [{ ...data[0], $cells: { title: { url: 'https://partners.example/rust' } } }, data[1]];
        const table = await renderTable(undefined, {}, { records: { ...records, data: linked } as unknown as Records });
        const [first, second] = within(table).getAllByRole('row').slice(1);
        const link = within(first).getByRole('link', { name: 'Rust in production' });
        expect(link.getAttribute('href')).toBe('https://partners.example/rust');
        // A line of text high, its target reaches past it, since a press beside it follows the row's own link.
        expect([...link.classList]).toEqual(expect.arrayContaining(['relative', 'hit-area']));
        expect(textOf(first.querySelector('[data-row-link]'))).toBe('published');
        expect(textOf(second.querySelector('[data-row-link]'))).toBe('Draft: async traits');
    });

    it('keeps a row’s link in a cell whose URL has a scheme that the panel doesn’t link to', async () => {
        const linked = [{ ...data[0], $cells: { title: { url: 'ftp://partners.example/rust' } } }, data[1]];
        const table = await renderTable(undefined, {}, { records: { ...records, data: linked } as unknown as Records });
        const [first] = within(table).getAllByRole('row').slice(1);
        expect(textOf(first.querySelector('[data-row-link]'))).toBe('Rust in production');
        expect(first.querySelector('a[href^="ftp:"]')).toBeNull();
    });

    it('runs a column’s action from its value, which holds no link', async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const table = await renderTable(
            undefined,
            {
                columns: [column('title', 'Title'), { ...column('status', 'Status'), action: 'approve' }],
                recordActions: [{ type: 'action', name: 'approve', label: 'Approve', requiresConfirmation: false }],
            } as unknown as Partial<Resource['table']>,
            { recordActions: { '1': { approve: {} }, '2': {} } },
        );
        const [first, second] = within(table).getAllByRole('row').slice(1);
        await fireEvent.click(within(first).getByRole('button', { name: 'published: Approve' }));
        expect(post).toHaveBeenCalledWith('/admin/posts/1/actions/approve', {}, expect.anything());
        expect(within(second).queryByRole('button', { name: /Approve/ })).toBeNull();
    });

    it('offers the actions that the empty state names', async () => {
        const headerActions = [
            { type: 'action', name: 'sync', label: 'Sync partner feed', requiresConfirmation: false },
            { type: 'action', name: 'other', label: 'Other', requiresConfirmation: false },
        ] as unknown as DataTableProps['headerActions'];
        await render(() =>
            part(DataTable, {
                resource: resource(undefined, { emptyStateActions: ['sync'] }),
                records: { ...records, data: [], total: 0, from: null, to: null } as unknown as Records,
                can: {},
                query,
                headerActions,
                toolbarStates: { sync: {}, other: {} },
            }),
        );
        expect(await screen.findByRole('button', { name: 'Sync partner feed' })).not.toBeNull();
        expect(screen.queryByRole('button', { name: 'Other' })).toBeNull();
    });
});

describe('filters', () => {
    const stage = {
        component: 'SelectFilter',
        name: 'stage',
        label: 'Stage',
        multiple: true,
        options: { pitch: 'Pitch', ready: 'Ready', published: 'Published' },
    };
    const featured = { component: 'TernaryFilter', name: 'featured', label: 'Featured' };

    // The popover's trigger takes the place of the button once its chunk loads.
    async function openFilters() {
        await fireEvent.click(await screen.findByRole('button', { name: /^Filters/, expanded: false }));
        return screen.getByRole('dialog', { name: t('table.filters.label') });
    }

    it('heads the dropdown of filters, with a Reset while a filter filters the table', async () => {
        await renderTable(
            undefined,
            { filters: [stage, featured], filtersLayout: 'dropdown' } as Partial<Resource['table']>,
            {
                query: { ...query, filters: { stage: ['pitch', 'ready'] } },
            },
        );
        const dialog = await openFilters();
        expect(within(dialog).getByRole('heading', { name: t('table.filters.label') })).not.toBeNull();
        expect(textOf(within(dialog).getByRole('combobox', { name: 'Stage' }))).toContain('2 selected');
        await fireEvent.click(within(dialog).getByRole('button', { name: t('table.filters.reset') }));
        expect(router.get).toHaveBeenCalled();
    });

    it.each(['sheet', 'dialog'])('scrolls the filters alone in a %s, whose heading and Apply stay', async (shown) => {
        if (shown === 'sheet') onPhone();
        await renderTable(undefined, { filters: [stage, featured], filtersLayout: 'modal' } as Partial<
            Resource['table']
        >);
        await vi.dynamicImportSettled();
        await tick();
        await fireEvent.click(screen.getByRole('button', { name: /^Filters/ }));
        const dialog = await screen.findByRole('dialog', { name: t('table.filters.label') });
        expect(dialog.dataset.presentation).toBe(shown);
        const body = within(dialog).getByRole('combobox', { name: 'Stage' }).closest<HTMLElement>('.overflow-y-auto')!;
        expect(within(body).getByRole('combobox', { name: 'Stage' })).not.toBeNull();
        expect(within(body).queryByRole('heading')).toBeNull();
        expect(within(body).queryByRole('button', { name: t('table.filters.apply') })).toBeNull();
        expect(within(dialog).getByRole('button', { name: t('table.filters.apply') })).not.toBeNull();
    });

    it('lays the filters above the table in the columns that the table sets', async () => {
        await renderTable(undefined, {
            filters: [stage],
            filtersLayout: 'aboveContent',
            filtersFormColumns: { sm: 2, lg: 3 },
        } as Partial<Resource['table']>);
        const group = await screen.findByRole('group', { name: t('table.filters.label') });
        const grid = within(group).getByRole('combobox', { name: 'Stage' }).closest<HTMLElement>('[style]')!;
        expect(grid.style.getPropertyValue('--grid-columns-lg')).toBe('repeat(3, minmax(0, 1fr))');
        expect(textOf(within(group).getByRole('combobox', { name: 'Stage' }))).toContain(t('table.filters.all'));
    });

    const toggle = (name: string, label: string) => ({ component: 'QueryFilter', name, label });

    it('runs one list query for three changes of deferred filters, once Apply counts them', async () => {
        await renderTable(undefined, {
            filters: [toggle('mine', 'Mine'), toggle('long', 'Long reads'), toggle('old', 'Old')],
            filtersLayout: 'dropdown',
        } as Partial<Resource['table']>);
        const dialog = await openFilters();
        const apply = within(dialog).getByRole('button', { name: new RegExp(`^${t('table.filters.apply')}`) });
        for (const label of ['Mine', 'Long reads', 'Old']) await fireEvent.click(within(dialog).getByLabelText(label));
        expect(router.get).not.toHaveBeenCalled();
        expect(textOf(apply)).toContain('3');
        await fireEvent.click(apply);
        expect(router.get).toHaveBeenCalledTimes(1);
        expect(vi.mocked(router.get).mock.calls[0][1]).toMatchObject({
            'filter[mine]': '1',
            'filter[long]': '1',
            'filter[old]': '1',
        });
    });

    it('applies the filters beside the list as they change, unless the table defers them', async () => {
        await renderTable(undefined, { filters: [toggle('mine', 'Mine')], filtersLayout: 'beforeContent' } as Partial<
            Resource['table']
        >);
        expect(screen.getByRole('complementary', { name: t('table.filters.label') })).not.toBeNull();
        await fireEvent.click(await screen.findByLabelText('Mine'));
        expect(router.get).toHaveBeenCalledTimes(1);
        cleanup();
        vi.mocked(router.get).mockClear();

        await renderTable(undefined, {
            filters: [toggle('mine', 'Mine')],
            filtersLayout: 'beforeContent',
            deferFilters: true,
        } as Partial<Resource['table']>);
        await fireEvent.click(await screen.findByLabelText('Mine'));
        expect(router.get).not.toHaveBeenCalled();
        await fireEvent.click(screen.getByRole('button', { name: new RegExp(`^${t('table.filters.apply')}`) }));
        expect(router.get).toHaveBeenCalledTimes(1);
    });

    it('shows the filters always on, and the others as the user adds them', async () => {
        await renderTable(undefined, {
            filters: [{ ...toggle('mine', 'Mine'), alwaysOn: true }, toggle('old', 'Old')],
            filtersLayout: 'aboveContent',
        } as Partial<Resource['table']>);
        expect(await screen.findByLabelText('Mine')).not.toBeNull();
        expect(screen.queryByLabelText('Old')).toBeNull();
        await fireEvent.click(await screen.findByRole('button', { name: t('table.filters.add') }));
        await fireEvent.click(await screen.findByRole('menuitem', { name: 'Old' }));
        expect(screen.getByLabelText('Old')).not.toBeNull();
    });

    it('shows a custom filter’s own chips, which clear the field they name', async () => {
        await renderTable(
            undefined,
            {
                filters: [{ component: 'QueryFilter', name: 'reading_time', label: 'Reading time', form: {} }],
                filtersLayout: 'dropdown',
            } as Partial<Resource['table']>,
            {
                query: { ...query, filters: { reading_time: { min: '5', max: '10' } } },
                filterIndicators: {
                    reading_time: [{ label: 'From 5 min', removable: true, field: 'min' }, { label: 'Up to 10 min' }],
                },
            },
        );
        expect(await screen.findByText('Up to 10 min')).not.toBeNull();
        expect(screen.queryByRole('button', { name: 'Remove Up to 10 min' })).toBeNull();
        await fireEvent.click(screen.getByRole('button', { name: 'Remove From 5 min' }));
        expect(vi.mocked(router.get).mock.calls[0][1]).toMatchObject({ 'filter[reading_time]': { max: '10' } });
    });

    it('opens a filter from its chip, and applies what it chooses at once', async () => {
        const filtered = { query: { ...query, filters: { stage: ['pitch'] } } };
        await renderTable(undefined, { filters: [stage, featured] } as Partial<Resource['table']>, filtered);
        await fireEvent.click(await screen.findByRole('combobox', { name: 'Stage: Pitch' }));
        await fireEvent.click(await screen.findByRole('option', { name: 'Ready' }));
        expect(vi.mocked(router.get).mock.lastCall?.[1]).toMatchObject({ 'filter[stage]': ['pitch', 'ready'] });
    });

    it('adds a filter at the end of the chips, which opens by itself', async () => {
        const filters = [stage, featured, toggle('mine', 'Mine')];
        const filtered = { query: { ...query, filters: { stage: ['pitch'] } } };
        await renderTable(undefined, { filters } as Partial<Resource['table']>, filtered);
        const add = async (name: string) => {
            await fireEvent.click(await screen.findByRole('button', { name: t('table.filters.add') }));
            await fireEvent.click(await screen.findByRole('menuitem', { name }));
        };
        await add('Featured');
        await fireEvent.click(await screen.findByRole('option', { name: 'Yes' }));
        expect(vi.mocked(router.get).mock.lastCall?.[1]).toMatchObject({ 'filter[featured]': '1' });
        // Its chip waits for the list's answer.
        expect(screen.getByRole('combobox', { name: 'Featured' })).not.toBeNull();
        await add('Mine');
        expect(vi.mocked(router.get).mock.lastCall?.[1]).toMatchObject({ 'filter[mine]': '1' });
    });

    it('gives the focus back to Add filter when its menu closes with nothing added', async () => {
        const filtered = { query: { ...query, filters: { stage: ['pitch'] } } };
        await renderTable(undefined, { filters: [stage, featured] } as Partial<Resource['table']>, filtered);
        const add = await screen.findByRole('button', { name: t('table.filters.add') });
        add.focus();
        await fireEvent.click(add);
        const item = await screen.findByRole('menuitem', { name: 'Featured' });
        await waitFor(() => expect(screen.getByRole('menu').contains(document.activeElement)).toBe(true));
        await fireEvent.keyDown(item, { key: 'Escape' });
        await waitFor(() => expect(document.activeElement).toBe(add));
    });

    it('takes the focus into the popover of the filter that it adds', async () => {
        const reading = { component: 'QueryFilter', name: 'reading', label: 'Reading time', form: { components: [] } };
        const filtered = { query: { ...query, filters: { stage: ['pitch'] } } };
        await renderTable(undefined, { filters: [stage, reading] } as unknown as Partial<Resource['table']>, filtered);
        const add = await screen.findByRole('button', { name: t('table.filters.add') });
        add.focus();
        await fireEvent.click(add);
        await fireEvent.click(await screen.findByRole('menuitem', { name: 'Reading time' }));
        const popover = await screen.findByRole('dialog', { name: 'Reading time' });
        await waitFor(() => expect(popover.contains(document.activeElement)).toBe(true));
    });

    it('sends what a chip’s popover still waits for as it closes', async () => {
        const text = { component: 'TextInput', name: 'min', label: 'From' };
        const reading = {
            component: 'QueryFilter',
            name: 'reading',
            label: 'Reading time',
            form: { components: [text] },
        };
        const filtered = { query: { ...query, filters: { reading: { min: '5' } } } };
        await renderTable(undefined, { filters: [reading] } as unknown as Partial<Resource['table']>, filtered);
        const chip = await screen.findByRole('button', { name: 'Reading time' });
        await fireEvent.click(chip);
        await fireEvent.input(await screen.findByLabelText('From'), { target: { value: '7' } });
        await fireEvent.click(chip);
        await waitFor(() =>
            expect(vi.mocked(router.get).mock.lastCall?.[1]).toMatchObject({ 'filter[reading]': { min: '7' } }),
        );
    });

    it('shows no pagination under an empty first page', async () => {
        await renderTable(
            undefined,
            {},
            {
                records: { ...records, data: [], total: 0, from: null, to: null } as unknown as Records,
            },
        );
        expect(screen.queryByRole('navigation', { name: t('table.pagination.label') })).toBeNull();
    });
});

describe('the table’s query', () => {
    const sortable = [
        { ...column('title', 'Title'), sortable: true },
        { ...column('status', 'Status'), sortable: true },
    ];
    const visited = () => vi.mocked(router.get).mock.lastCall?.[1] as Record<string, unknown>;

    it('sorts by a header, and adds the next level with a shift-click, numbering each', async () => {
        const table = await renderTable(undefined, { columns: sortable } as Partial<Resource['table']>, {
            query: { ...query, sort: [{ name: 'title', descending: true }] },
        });
        await fireEvent.click(within(table).getByRole('button', { name: /^Status/ }), { shiftKey: true });
        expect(visited().sort).toBe('-title,status');
        await fireEvent.click(within(table).getByRole('button', { name: /^Status/ }));
        expect(visited().sort).toBe('status');
        cleanup();

        const sorted = await renderTable(undefined, { columns: sortable } as Partial<Resource['table']>, {
            query: {
                ...query,
                sort: [
                    { name: 'status', descending: false },
                    { name: 'title', descending: true },
                ],
            },
        });
        const [title, status] = within(sorted).getAllByRole('columnheader').slice(1, 3);
        expect(status.getAttribute('aria-sort')).toBe('ascending');
        expect(title.getAttribute('aria-sort')).toBe('none');
        expect(textOf(within(title).getByRole('button'))).toBe('Title 2');
    });

    it("ends an end-aligned header's label at its values' end, its arrows before it", async () => {
        const columns = [
            { ...column('title', 'Title'), sortable: true },
            { ...column('status', 'Status'), sortable: true, alignment: 'end' },
        ];
        const table = await renderTable(undefined, { columns } as Partial<Resource['table']>);
        const [, title, status] = within(table).getAllByRole('columnheader');
        expect(within(status).getByRole('button').className.split(' ')).toEqual(
            expect.arrayContaining(['-me-1.75', 'flex-row-reverse']),
        );
        expect(within(title).getByRole('button').className.split(' ')).not.toContain('flex-row-reverse');
    });

    it('marks the first level of the order in a column that does not sort, and numbers the second after it', async () => {
        const columns = [{ ...column('title', 'Title'), sortable: true }, column('stage', 'Stage')];
        const sort = [
            { name: 'stage', descending: true },
            { name: 'title', descending: false },
        ];
        const table = await renderTable(undefined, { columns } as Partial<Resource['table']>, {
            query: { ...query, sort },
        });
        const [title, stage] = within(table).getAllByRole('columnheader').slice(1, 3);
        expect(stage.getAttribute('aria-sort')).toBe('descending');
        expect(textOf(stage)).toBe('Stage 1');
        expect(within(stage).queryByRole('button')).toBeNull();
        expect(title.getAttribute('aria-sort')).toBe('none');
        expect(textOf(title)).toBe('Title 2');
    });

    it('numbers a second level though the column of the first is hidden', async () => {
        const table = await renderTable(undefined, { columns: sortable } as Partial<Resource['table']>, {
            query: {
                ...query,
                sort: [
                    { name: 'stage', descending: false },
                    { name: 'title', descending: true },
                ],
            },
        });
        expect(textOf(within(table).getAllByRole('columnheader')[1])).toBe('Title 2');
    });

    it('runs the rows of a grouped page under their groups’ rows, which collapse them', async () => {
        const table = await renderTable(
            undefined,
            { groups: [{ name: 'status', label: 'Status', collapsible: true }] } as Partial<Resource['table']>,
            {
                query: { ...query, group: { name: 'status', descending: false } },
                groups: [
                    { key: 'published', title: 'Published', start: 0, count: 1 },
                    { key: 'draft', title: 'Draft', start: 1, count: 1 },
                ],
            },
        );
        const draft = await within(table).findByRole('button', { name: 'Draft' });
        expect(
            within(table)
                .getAllByRole('row')
                .map((row) => textOf(row)),
        ).toEqual([
            expect.anything(),
            'Published',
            expect.stringContaining('Rust in production'),
            'Draft',
            expect.stringContaining('Draft: async traits'),
        ]);
        expect(draft.getAttribute('aria-expanded')).toBe('true');
        await fireEvent.click(draft);
        expect(draft.getAttribute('aria-expanded')).toBe('false');
        expect(within(table).queryByText('Draft: async traits')).toBeNull();
        expect(within(table).getByText('Rust in production')).not.toBeNull();
    });

    it.each([
        [undefined, 2],
        ['Moderation', 3],
    ])('heads a phone’s groups a level under the heading above them, %s', async (heading, level) => {
        onPhone();
        await renderTable(undefined, { heading } as Partial<Resource['table']>, {
            query: { ...query, group: { name: 'status', descending: false } },
            groups: [{ key: 'published', title: 'Published', start: 0, count: 2 }],
        });
        expect(await screen.findByRole('heading', { name: 'Published', level })).not.toBeNull();
    });

    it('starts groups folded that ask for it, until their row opens them', async () => {
        const table = await renderTable(
            undefined,
            { groups: [{ name: 'status', label: 'Status', collapsible: true, collapsed: true }] } as Partial<
                Resource['table']
            >,
            {
                query: { ...query, group: { name: 'status', descending: false } },
                groups: [
                    { key: 'published', title: 'Published', start: 0, count: 1 },
                    { key: 'draft', title: 'Draft', start: 1, count: 1 },
                ],
            },
        );
        const draft = await within(table).findByRole('button', { name: 'Draft' });
        expect(draft.getAttribute('aria-expanded')).toBe('false');
        expect(within(table).queryByText('Rust in production')).toBeNull();
        await fireEvent.click(draft);
        expect(draft.getAttribute('aria-expanded')).toBe('true');
        expect(within(table).getByText('Draft: async traits')).not.toBeNull();
        expect(within(table).queryByText('Rust in production')).toBeNull();
    });

    it('groups by nothing with an empty group, which turns a default group off', async () => {
        await renderTable(
            undefined,
            {
                groups: [{ name: 'status', label: 'Status' }],
                defaultGroup: { column: 'status', descending: false },
            } as Partial<Resource['table']>,
            { query: { ...query, group: { name: 'status', descending: false } } },
        );
        await fireEvent.click(screen.getByRole('button', { name: t('table.display') }));
        // B6: the select is named by its visible label.
        const select = await screen.findByRole('combobox', { name: t('table.group.label') });
        expect(screen.getByText(t('table.group.label')).getAttribute('for')).toBe(select.id);
        await fireEvent.click(select);
        await fireEvent.click(screen.getByRole('option', { name: t('table.group.none') }));
        expect(visited().group).toBe('');
    });

    it('names the searched columns, and searches a column on its own once the input is still', async () => {
        vi.useFakeTimers();
        try {
            await renderTable(
                undefined,
                {
                    searchable: true,
                    searchLabels: ['Title', 'Status'],
                    searchDebounce: 200,
                    columns: [
                        column('title', 'Title'),
                        { ...column('status', 'Status'), searchableIndividually: true },
                    ],
                } as Partial<Resource['table']>,
                { query: { ...query, search: 'rust' } },
            );
            expect(screen.getByRole('textbox', { name: t('table.search') }).getAttribute('placeholder')).toBe(
                'Search Title or Status',
            );
            await fireEvent.input(screen.getByRole('textbox', { name: 'Search Status' }), {
                target: { value: 'draft' },
            });
            vi.advanceTimersByTime(200);
            await tick();
            expect(visited()).toMatchObject({ search: 'rust', 'search_columns[status]': 'draft' });
        } finally {
            if (vi.isFakeTimers()) vi.runOnlyPendingTimers();
            vi.useRealTimers();
        }
    });

    it('focuses the search with "/", and clears it with Escape or its button', async () => {
        await renderTable(undefined, { searchable: true }, { query: { ...query, search: 'rust' } });
        const search = screen.getByRole<HTMLInputElement>('textbox', { name: t('table.search') });
        await fireEvent.keyDown(document.body, { key: '/', code: 'Slash' });
        expect(document.activeElement).toBe(search);
        await fireEvent.keyDown(search, { key: 'Escape' });
        expect(search.value).toBe('');
        expect(vi.mocked(router.get).mock.lastCall?.[1]).not.toHaveProperty('search');
        expect(screen.queryByRole('button', { name: t('table.clear_search') })).toBeNull();

        await fireEvent.input(search, { target: { value: 'go' } });
        await fireEvent.click(screen.getByRole('button', { name: t('table.clear_search') }));
        expect(search.value).toBe('');
        expect(document.activeElement).toBe(search);
    });

    it('searches as the input loses the focus, for a table that waits for it', async () => {
        await renderTable(undefined, { searchable: true, searchOnBlur: true } as Partial<Resource['table']>);
        const input = screen.getByRole('textbox', { name: t('table.search') });
        await fireEvent.input(input, { target: { value: 'async' } });
        expect(router.get).not.toHaveBeenCalled();
        await fireEvent.blur(input);
        expect(visited().search).toBe('async');
    });
});

describe('pages and selection', () => {
    const visited = () => vi.mocked(router.get).mock.lastCall?.[1] as Record<string, unknown>;
    const pager = () => screen.getByRole('navigation', { name: t('table.pagination.label') });
    const link = (page: number | null) => ({ url: null, label: page ? String(page) : '...', page, active: page === 3 });

    it('leads to the first and the last pages, and to a typed page when the links leave pages out', async () => {
        await renderTable(
            undefined,
            { extremePaginationLinks: true },
            {
                records: {
                    ...records,
                    current_page: 3,
                    last_page: 9,
                    total: 90,
                    links: [link(null), link(1), link(2), link(3), link(4), link(null), link(9), link(null)],
                } as unknown as Records,
            },
        );
        await fireEvent.click(within(pager()).getByRole('button', { name: t('table.pagination.last') }));
        expect(visited().page).toBe(9);
        await fireEvent.click(within(pager()).getByRole('button', { name: t('table.pagination.first') }));
        expect(visited().page).toBe(1);
        const jump = within(pager()).getByRole('spinbutton', { name: t('table.pagination.jump') });
        await fireEvent.input(jump, { target: { value: '12' } });
        await fireEvent.keyDown(jump, { key: 'Enter' });
        expect(visited().page).toBe(1);
        await fireEvent.input(jump, { target: { value: '6' } });
        await fireEvent.keyDown(jump, { key: 'Enter' });
        expect(visited().page).toBe(6);
    });

    it('shows one page without a pager for a table without pagination', async () => {
        await renderTable(
            undefined,
            { withoutPagination: true, paginationPageOptions: [1000] },
            {
                records: {
                    data,
                    current_page: 1,
                    per_page: 1000,
                    from: 1,
                    to: 2,
                    next_page_url: null,
                    prev_page_url: null,
                } as unknown as Records,
            },
        );
        expect(screen.queryByRole('navigation', { name: t('table.pagination.label') })).toBeNull();
        expect(screen.getByText('2 posts')).toBeTruthy();
    });

    it('offers no Previous and Next on the only page', async () => {
        await renderTable();
        expect(screen.queryByRole('navigation', { name: t('table.pagination.label') })).toBeNull();
    });

    it('selects the rows between the last one clicked and a shift-clicked one', async () => {
        const three = [...data, { id: 3, title: 'Zero-cost futures', status: 'draft' }];
        const keys = three.map((record) => String(record.id));
        await render(() =>
            part(DataTable, {
                resource: resource(),
                records: { ...records, data: three, total: 3, to: 3 } as unknown as Records,
                can: Object.fromEntries(keys.map((key) => [key, ['view']])) as RecordAbilities,
                bulkActions: Object.fromEntries(keys.map((key) => [key, ['delete']])),
                query,
            }),
        );
        const rows = within(screen.getByRole('table')).getAllByRole('row').slice(1);
        await fireEvent.click(within(rows[0]).getByRole('checkbox'));
        await fireEvent.click(within(rows[2]).getByRole('checkbox'), { shiftKey: true });
        expect(rows.map((row) => row.dataset.state)).toEqual(['selected', 'selected', 'selected']);
        await fireEvent.click(within(rows[1]).getByRole('checkbox'));
        await fireEvent.click(within(rows[0]).getByRole('checkbox'), { shiftKey: true });
        expect(rows.map((row) => row.dataset.state)).toEqual([undefined, undefined, 'selected']);
    });

    it('counts every matching record but the rows deselected after selecting them all', async () => {
        const table = await renderTable(
            undefined,
            { maxSelectableRecords: 1000 },
            { records: { ...records, total: 40, last_page: 4 } as unknown as Records },
        );
        await fireEvent.click(within(table).getAllByRole('checkbox')[0]);
        await fireEvent.click(await screen.findByRole('button', { name: 'Select all 40' }));
        const bar = screen.getByRole('region', { name: 'Selected posts' });
        expect(within(bar).getByText('All 40 posts selected')).not.toBeNull();
        await fireEvent.click(within(within(table).getAllByRole('row')[1]).getByRole('checkbox'));
        expect(within(bar).getByText('39 of 40 posts selected')).not.toBeNull();
    });

    it('asks to type the count before a permanent delete of every matching record, and of no fewer', async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const destroy = {
            type: 'action',
            name: 'delete',
            label: 'Delete',
            isBuiltin: true,
            requiresConfirmation: true,
            color: 'danger',
        };
        const table = await renderTable(
            undefined,
            { maxSelectableRecords: 5000, toolbarActions: [destroy] } as unknown as Partial<Resource['table']>,
            { records: { ...records, total: 1204, last_page: 121 } as unknown as Records },
        );
        const confirm = async () => {
            await fireEvent.click(await screen.findByRole('button', { name: t('table.selection.delete') }));
            return within(await screen.findByRole('alertdialog'));
        };
        await fireEvent.click(within(table).getAllByRole('checkbox')[0]);
        const few = await confirm();
        expect(few.queryByRole('textbox')).toBeNull();
        expect(few.getByRole('button', { name: 'Delete 2 posts' })).toHaveProperty('disabled', false);
        await fireEvent.click(few.getByRole('button', { name: 'Cancel' }));
        await waitFor(() => expect(screen.queryByRole('alertdialog')).toBeNull());

        await fireEvent.click(await screen.findByRole('button', { name: 'Select all 1204' }));
        const all = await confirm();
        const input = all.getByRole('textbox', { name: 'Type 1,204 to confirm' });
        const submit = all.getByRole('button', { name: 'Delete 1204 posts' });
        expect(submit).toHaveProperty('disabled', true);
        await fireEvent.submit(input);
        expect(post).not.toHaveBeenCalled();
        await fireEvent.input(input, { target: { value: '1,204' } });
        expect(submit).toHaveProperty('disabled', false);
        await fireEvent.submit(input);
        expect(post).toHaveBeenCalledOnce();
    });

    it('lets the viewer pause the polling, which the browser keeps', async () => {
        await renderTable(undefined, { pollingInterval: 30_000, pollingToggle: true });
        const pause = await screen.findByRole('button', { name: t('table.polling.pause') });
        // U10: the icon is named, and tooltipped, by what it does.
        const tooltips = screen.getAllByRole('tooltip', { hidden: true }).map((tooltip) => textOf(tooltip));
        expect(tooltips).toContain(t('table.polling.pause'));
        await fireEvent.click(pause);
        expect(localStorage.getItem('halogen:polling:guest:/admin/posts')).toBe('paused');
        cleanup();

        await renderTable(undefined, { pollingInterval: 30_000, pollingToggle: true });
        await fireEvent.click(await screen.findByRole('button', { name: t('table.polling.resume') }));
        expect(localStorage.getItem('halogen:polling:guest:/admin/posts')).toBeNull();
    });

    it('keeps the focus in a row of a list that scrolls infinitely as the rest of its code loads', async () => {
        const table = await renderTable(undefined, { infiniteScroll: true });
        const row = within(table).getAllByRole('row')[1];
        row.focus();
        await vi.dynamicImportSettled();
        await tick();
        expect(document.activeElement).toBe(row);
        expect(row.isConnected).toBe(true);
    });

    it('sorts a client-side table in the browser, showing the sort in the address alone', async () => {
        const replace = vi.spyOn(router, 'replace').mockImplementation(() => {});
        await renderTable(undefined, {
            clientSide: true,
            withoutPagination: true,
            columns: [{ ...column('title', 'Title'), sortable: true }],
        } as Partial<Resource['table']>);
        await vi.dynamicImportSettled();
        await tick();
        const table = await screen.findByRole('table');
        await fireEvent.click(within(table).getByRole('button', { name: /^Title/ }));
        expect(router.get).not.toHaveBeenCalled();
        expect(replace.mock.lastCall?.[0].url).toContain('sort=title');
    });
});

describe('the toolbar', () => {
    const visited = () => vi.mocked(router.get).mock.lastCall?.[1] as Record<string, unknown>;
    const sortable = [
        { ...column('title', 'Title'), sortable: true, toggleable: true },
        { ...column('status', 'Status'), sortable: true },
    ];

    // U1: the search and the toolbar's buttons share one row, and the Display button holds the rest.
    it('takes no room when it has nothing to show, as a list with no search, filters or sort', async () => {
        const row = () => document.querySelector<HTMLElement>('div.min-h-8.items-center.gap-2')!.parentElement!;
        await renderTable();
        await vi.dynamicImportSettled();
        await tick();
        expect(row().classList).toContain('hidden');
        cleanup();
        await renderTable(undefined, { searchable: true } as Partial<Resource['table']>);
        await vi.dynamicImportSettled();
        await tick();
        expect(row().classList).not.toContain('hidden');
        expect(screen.getByRole('textbox', { name: t('table.search') })).toBeTruthy();
    });

    it('keeps the search and a Display button on one row, which holds the sort, the group and the columns', async () => {
        await renderTable(undefined, {
            searchable: true,
            columns: sortable,
            groups: [{ name: 'status', label: 'Status' }],
        } as Partial<Resource['table']>);
        const search = screen.getByRole('textbox', { name: t('table.search') });
        const row = search.parentElement?.parentElement?.parentElement;
        const display = screen.getByRole('button', { name: t('table.display') });
        expect(display.parentElement?.parentElement).toBe(row);
        expect(row?.className).not.toContain('wrap');
        expect(screen.queryByRole('combobox', { name: t('table.sort.label') })).toBeNull();
        await fireEvent.click(display);
        const panel = await screen.findByRole('dialog', { name: t('table.display') });
        expect(await within(panel).findByRole('combobox', { name: t('table.sort.label') })).not.toBeNull();
        expect(within(panel).getByRole('combobox', { name: t('table.group.label') })).not.toBeNull();
        expect(within(panel).getByRole('list', { name: t('table.columns') })).not.toBeNull();
    });

    it('switches to the board or the calendar from the toolbar, or from Display in a narrow list', async () => {
        const table = { board: { column: 'status' }, columns: [column('title', 'Title')] };
        await renderTable(undefined, table as unknown as Partial<Resource['table']>);
        const group = await screen.findByRole('group', { name: t('table.list_layout.label') });
        expect(group.closest('.hidden')?.className).toContain('@2xl/list:block');
        expect(within(group).queryByRole('button', { name: t('table.list_layout.calendar') })).toBeNull();
        // Display holds nothing but the layout, so it leaves with it.
        expect(screen.getByRole('button', { name: t('table.display') }).className).toContain('@2xl/list:hidden');
        await fireEvent.click(within(group).getByRole('button', { name: t('table.list_layout.board') }));
        expect(visited().layout).toBe('board');
    });

    // B5: the sort select always shows the list's sort, its default included, and the default order sorts by default.
    it('shows the sort that the list has in the Sort by select, the default order included', async () => {
        const defaults = {
            columns: sortable,
            defaultSort: { column: 'status', descending: false },
            defaultSortThen: [{ column: 'title', descending: true }],
        } as Partial<Resource['table']>;
        const sortBy = async () => {
            await fireEvent.click(screen.getByRole('button', { name: t('table.display') }));
            return screen.findByRole('combobox', { name: t('table.sort.label') });
        };
        const levels = [
            { name: 'status', descending: false },
            { name: 'title', descending: true },
        ];
        await renderTable(undefined, defaults, { query: { ...query, sort: levels } });
        expect(textOf(await sortBy())).toBe('Default (Status, then Title)');
        cleanup();

        await renderTable(undefined, defaults, { query: { ...query, sort: [levels[1]] } });
        expect(textOf(await sortBy())).toBe('Title, descending');
        cleanup();

        await renderTable(undefined, defaults, {
            query: { ...query, sort: [levels[1], { name: 'status', descending: true }] },
        });
        const select = await sortBy();
        expect(textOf(select)).toBe('Title, descending, then Status, descending');
        await fireEvent.click(select);
        await fireEvent.click(screen.getByRole('option', { name: 'Default (Status, then Title)' }));
        expect(visited().sort).toBeUndefined();
    });

    // U3: the filters sit behind a trigger by default, and a layout beside the list takes the trigger's place only
    // where the list's region holds both.
    it('puts the filters behind a trigger, and beside the list only from the container size that holds both', async () => {
        const featured = { component: 'TernaryFilter', name: 'featured', label: 'Featured' };
        await renderTable(undefined, { filters: [featured] } as Partial<Resource['table']>);
        expect(screen.getByRole('button', { name: /^Filters/ })).not.toBeNull();
        expect(screen.queryByRole('group', { name: t('table.filters.label') })).toBeNull();
        cleanup();

        await renderTable(undefined, { filters: [featured], filtersLayout: 'aboveContent' } as Partial<
            Resource['table']
        >);
        const panel = await screen.findByRole('group', { name: t('table.filters.label') });
        expect(panel.parentElement?.className).toBe('@max-3xl/list:hidden');
        const trigger = screen.getByRole('button', { name: /^Filters/ });
        expect(trigger.parentElement?.className).toContain('@3xl/list:hidden');
        expect(screen.getByRole('table').closest('[data-halogen-table]')?.className).toContain('@container/list');
    });

    // U13: the aside becomes the trigger in a region too narrow for both.
    it('turns the filters’ aside into the trigger in a region too narrow for both', async () => {
        const featured = { component: 'TernaryFilter', name: 'featured', label: 'Featured' };
        await renderTable(undefined, { filters: [featured], filtersLayout: 'beforeContent' } as Partial<
            Resource['table']
        >);
        const aside = screen.getByRole('complementary', { name: t('table.filters.label') });
        expect(aside.className).toContain('hidden');
        expect(aside.className).toContain('@4xl/list:block');
        expect(aside.className).toContain('w-80');
        const trigger = screen.getByRole('button', { name: /^Filters/ });
        expect(trigger.parentElement?.className).toContain('@4xl/list:hidden');
    });
});

describe('what a list lines up', () => {
    const colored = { recordColor: undefined } as Partial<Resource['table']>;
    const featured = { component: 'TernaryFilter', name: 'featured', label: 'Featured' };

    it('draws no shadow past a pinned column that ends the table, which would make it scroll', async () => {
        const only = { columns: [column('title', 'Title')], recordActions: [] } as Partial<Resource['table']>;
        const heads = within(await renderTable(undefined, only)).getAllByRole('columnheader');
        expect(heads.map((head) => head.dataset.pinned)).toEqual(['start', 'start']);
        expect(heads.map((head) => head.dataset.pinEdge ?? null)).toEqual([null, null]);
        expect(heads.at(-1)!.className).not.toContain('after:start-full');
    });

    it("draws a row's own colour once, over a pinned cell's opaque surface", async () => {
        const [plain, tinted] = [records.data[0], { ...records.data[1], $color: 'danger' }];
        const table = await renderTable(undefined, colored, {
            records: { ...records, data: [plain, tinted] } as Records,
        });
        const row = within(table).getAllByRole('row')[2];
        expect(row.classList).toContain('bg-(--tone)/10');
        for (const cell of row.querySelectorAll('[data-pinned]')) {
            expect(cell.classList).toContain('bg-card');
            expect(cell.classList).not.toContain('bg-(--tone)/10');
            expect(cell.classList).toContain('from-(--tone)/10');
        }
    });

    it('gives the heading of the handles the surface of the others', async () => {
        const table = await renderTable(undefined, { reorderable: true, withoutPagination: true } as Partial<
            Resource['table']
        >);
        await fireEvent.click(screen.getByRole('button', { name: t('table.reorder.enable') }));
        await within(table).findByRole('button', { name: 'Reorder Rust in production' });
        for (const head of within(table).getAllByRole('columnheader')) {
            expect(head.classList, head.textContent!).toContain('bg-card-muted');
        }
    });

    it("starts a column under a group where its cells start, not at the card's edge", async () => {
        const groups = { columnGroups: [{ label: 'About', columns: ['title', 'status'] }] } as Partial<
            Resource['table']
        >;
        const title = within(await renderTable(undefined, groups)).getByRole('columnheader', { name: 'Title' });
        expect(title.parentElement!.firstElementChild).toBe(title);
        expect(title.classList).toContain('first:ps-(--cell-padding)');
    });

    it('starts a centred column under a group where its icons do in a tight table', async () => {
        const table = {
            columns: [{ ...column('status', 'Status'), alignment: 'center' }, column('title', 'Title')],
            columnGroups: [{ label: 'About', columns: ['status', 'title'] }],
        } as unknown as Partial<Resource['table']>;
        const status = within(await renderTable(undefined, table)).getByRole('columnheader', { name: 'Status' });
        const starts = [...status.classList].filter((name) => /^(first:)?in-data-tight:ps-/.test(name));
        expect(starts.map((name) => name.replace('first:', ''))).toEqual([
            'in-data-tight:ps-1.75',
            'in-data-tight:ps-1.75',
        ]);
    });

    it('takes no room for a toolbar whose filters all stand beside the list', async () => {
        const toolbarOf = async (table: object) => {
            cleanup();
            await renderTable(undefined, { filters: [featured], ...table } as Partial<Resource['table']>);
            const trigger = await screen.findByRole('button', { name: /^Filters/ });
            return trigger.closest<HTMLElement>('.group\\/toolbar')!;
        };
        expect((await toolbarOf({ filtersLayout: 'aboveContent' })).className).toContain('@3xl/list:hidden');
        expect((await toolbarOf({ filtersLayout: 'beforeContent' })).className).toContain('@4xl/list:hidden');
        for (const shown of [{ filtersLayout: 'dropdown' }, { filtersLayout: 'aboveContent', searchable: true }]) {
            expect((await toolbarOf(shown)).className).not.toContain('xl/list:hidden');
        }
    });

    it('counts the records of its only page in a footer of any width, which would be empty without', async () => {
        await renderTable();
        expect(screen.getByText('2 posts').classList).not.toContain('hidden');
        cleanup();
        await renderTable(
            undefined,
            {},
            {
                records: { ...records, last_page: 2, total: 12, next_page_url: '/admin/posts?page=2' } as Records,
            },
        );
        expect(screen.getByText(/of 12/).classList).toContain('hidden');
    });

    it('shows the filters under the rows once the list holds both', async () => {
        await renderTable(undefined, { filters: [featured], filtersLayout: 'belowContent' } as Partial<
            Resource['table']
        >);
        const panel = await screen.findByRole('group', { name: t('table.filters.label') });
        for (let box = panel.parentElement!; !box.matches('[data-halogen-table]'); box = box.parentElement!) {
            expect(box.classList).not.toContain('hidden');
        }
    });

    it("shows an embedded list's actions above a narrow list, over no empty toolbar", async () => {
        const embedded = {
            namespace: 'posts',
            prop: 'posts',
            url: '/admin/staff/1/posts',
            recordUrl: () => '/admin/staff/1/posts/1',
            runnerFor: () => ({ run: () => {}, running: null }),
        } as unknown as DataTableProps['embedded'];
        await renderTable(undefined, {}, { embedded }, { actions: () => part('button', { type: 'button' }, 'Attach') });
        const [above, inside] = screen.getAllByRole('button', { name: 'Attach' });
        expect(above.parentElement!.className).toBe('@xl/list:hidden');
        expect(inside.closest<HTMLElement>('.group\\/toolbar')!.className).toMatch(/hidden @xl\/list:grid/);
    });

    it("keeps a card's avatar, its list and its images as boxes, and its other text as lines", async () => {
        onPhone();
        const tags = { ...column('title', 'Title'), card: 'title', avatar: true };
        await renderTable(undefined, { columns: [tags] } as Partial<Resource['table']>);
        const cards = within(await screen.findByRole('list', { name: 'Posts' })).getAllByRole('listitem');
        const title = cards[0].querySelector('[data-column="title"]')!;
        const [rule] = /\[&_span:not[^ ]+inline/.exec(title.className)!;
        const selector = rule.slice('[&_'.length, rule.lastIndexOf(']:inline')).replaceAll('_', ' ');
        const avatar = title.querySelector('[data-slot=avatar]')!;
        const inline = [...title.querySelectorAll(selector)];
        expect(inline).not.toContain(avatar);
        expect(inline).not.toContain(avatar.parentElement);
        expect(inline).not.toContain(avatar.firstElementChild);
        expect(inline.length).toBeGreaterThan(0);

        cleanup();
        const covers = { ...column('covers', 'Covers'), component: 'ImageColumn', stacked: true, card: 'title' };
        await renderTable(undefined, { columns: [covers] } as Partial<Resource['table']>, {
            records: { ...records, data: [{ ...data[0], covers: ['/a.png', '/b.png'] }] } as unknown as Records,
        });
        const images = (await screen.findByRole('list', { name: 'Posts' })).querySelector('[data-cell-values]')!;
        expect(images.querySelectorAll('img')).toHaveLength(2);
        expect(images.matches(selector)).toBe(false);
    });

    it("keeps a card's checkbox on the middle of a control that starts the card", async () => {
        onPhone();
        const box = async (card: object) => {
            cleanup();
            await renderTable(undefined, { columns: [{ ...column('status', 'Status'), ...card }] } as Partial<
                Resource['table']
            >);
            const list = await screen.findByRole('list', { name: 'Posts' });
            return within(list).getAllByRole('checkbox')[0].parentElement!.classList;
        };
        const select = { component: 'SelectColumn', options: [{ value: 'draft', label: 'Draft' }] };
        expect(await box({ ...select, card: 'title' })).toContain('pointer-coarse:pt-3.5');
        expect(await box({ ...select, card: 'meta' })).toContain('pointer-coarse:pt-3.5');
        expect(await box({ card: 'title' })).not.toContain('pointer-coarse:pt-3.5');
    });
});

describe('saved views', () => {
    // The browser keeps the layout that the view gave, which no other test's table should read.
    afterEach(() => localStorage.clear());

    it('lays the columns out as the user’s default view does, which a visit without a query opens', async () => {
        const layout = {
            columnVisibility: { status: false },
            columnOrder: [],
            pinned: [],
            columnSizing: {},
            density: 'compact' as const,
        };
        const savedViews = {
            views: [
                {
                    id: '1',
                    name: 'Titles',
                    state: { query: '', layout },
                    shared: false,
                    isDefault: true,
                    isOwn: true,
                },
            ],
            canShare: false,
        };
        const columns = [column('title', 'Title'), { ...column('status', 'Status'), toggleable: true }];
        const table = await renderTable(undefined, { columns }, { savedViews, url: '/admin/posts' });
        await waitFor(() => expect(within(table).queryByRole('columnheader', { name: 'Status' })).toBeNull());
    });
});

describe('the query that the browser remembers', () => {
    const KEY = 'halogen:list:guest:/admin/posts';
    const arriveAt = (url: string) => window.history.replaceState(null, '', url);
    let visits: () => unknown[];
    beforeEach(() => {
        const visit = vi.spyOn(router, 'visit').mockImplementation(() => {});
        visits = () => visit.mock.calls.map(([url]) => url);
    });
    afterEach(() => {
        localStorage.clear();
        arriveAt('/');
    });

    const defaultView = (search: string) => ({
        views: [
            {
                id: '1',
                name: 'Drafts',
                state: { query: search, layout: null },
                shared: false,
                isDefault: true,
                isOwn: true,
            },
        ],
        canShare: false,
    });

    it('is the last one the list showed, without a visit for a link that carried it', async () => {
        localStorage.setItem(KEY, 'search=rust');
        arriveAt('/admin/posts?search=rust');
        await renderTable();
        expect(visits()).toEqual([]);
        expect(localStorage.getItem(KEY)).toBe('search=rust');
        cleanup();

        arriveAt('/admin/posts?tab=drafts');
        await renderTable();
        expect(visits()).toEqual([]);
        expect(localStorage.getItem(KEY)).toBe('tab=drafts');
    });

    it('comes back after a redirect to the bare list, once', async () => {
        localStorage.setItem(KEY, 'search=rust');
        arriveAt('/admin/posts');
        await renderTable();
        expect(visits()).toEqual(['/admin/posts?search=rust']);
        expect(localStorage.getItem(KEY)).toBe('search=rust');
    });

    it('is forgotten as the user clears it, and by a list that keeps none', async () => {
        const at = (query: TableQuery, table: Partial<Resource['table']> = {}) =>
            part(DataTable, { resource: resource(undefined, table), records, can: {}, query });
        arriveAt('/admin/posts?search=rust');
        const { rerender } = await render(() => at(query));
        expect(localStorage.getItem(KEY)).toBe('search=rust');
        arriveAt('/admin/posts');
        await rerender(() => at({ ...query }));
        expect(visits()).toEqual([]);
        expect(localStorage.getItem(KEY)).toBeNull();
        cleanup();

        localStorage.setItem(KEY, 'search=ada%40example.com');
        await render(() => at(query, { withoutQueryPersistence: true }));
        expect(visits()).toEqual([]);
        expect(localStorage.getItem(KEY)).toBeNull();
    });

    it("gives way to the user's default view, which the server opens the bare list with", async () => {
        const { rerender } = await render(() => part(DataTable, { resource: resource(), records, can: {}, query }));
        arriveAt('/admin/posts?search=rust');
        await rerender(() => part(DataTable, { resource: resource(), records, can: {}, query: { ...query } }));
        expect(localStorage.getItem(KEY)).toBe('search=rust');
        const savedViews = defaultView('tab=drafts');
        await rerender(() => part(DataTable, { resource: resource(), records, can: {}, query, savedViews }));
        expect(localStorage.getItem(KEY)).toBeNull();
        expect(visits()).toEqual([]);
        cleanup();

        // Saved in another browser, so this one's link still carried its last query.
        localStorage.setItem(KEY, 'search=rust');
        await renderTable(undefined, {}, { savedViews });
        expect(visits()).toEqual(['/admin/posts']);
        expect(localStorage.getItem(KEY)).toBeNull();
    });
});

describe('the selection as the assistant shares it', () => {
    it('offers a list’s selection while it has records, which a message reads as a bulk action sends it', async () => {
        const table = await renderTable();
        const offered = () => contextOffers().filter((offer) => offer.type === 'selection');
        expect(offered()).toEqual([]);
        await fireEvent.click(within(within(table).getAllByRole('row')[1]).getByRole('checkbox'));
        await waitFor(() => expect(offered().map((offer) => offer.label)).toEqual(['Selected posts']));
        await fireEvent.click(within(within(table).getAllByRole('row')[2]).getByRole('checkbox'));
        expect(offered()[0].read()).toEqual({
            type: 'selection',
            resource: 'posts',
            selection: { keys: ['1', '2'] },
            query: '',
        });
        await fireEvent.click(screen.getByRole('button', { name: t('table.selection.clear') }));
        await waitFor(() => expect(offered()).toEqual([]));
    });

    it('offers none of a table that another page embeds', async () => {
        const runner = { run: () => {}, running: null };
        const embedded = {
            namespace: 'posts',
            prop: 'posts',
            recordUrl: () => '/admin/posts/1',
            runnerFor: () => runner,
            url: '/admin/staff/1/posts',
            runner,
        } as unknown as DataTableProps['embedded'];
        const table = await renderTable(undefined, {}, { embedded });
        await fireEvent.click(within(within(table).getAllByRole('row')[1]).getByRole('checkbox'));
        await screen.findByRole('region', { name: 'Selected posts' });
        expect(contextOffers()).toEqual([]);
    });
});

describe('the selection bar', () => {
    // B4, U4: the bulk actions show only once records are selected, over the table's header, and the toolbar stays.
    it('covers the table’s header while records are selected, and leaves the toolbar in place', async () => {
        const table = await renderTable(undefined, { searchable: true });
        await vi.dynamicImportSettled();
        await tick();
        expect(screen.queryByRole('button', { name: 'Delete' })).toBeNull();
        expect(document.querySelector('.invisible')).toBeNull();
        const search = screen.getByRole('textbox', { name: t('table.search') });

        await fireEvent.click(within(within(table).getAllByRole('row')[1]).getByRole('checkbox'));
        const bar = await screen.findByRole('region', { name: 'Selected posts' });
        const frame = table.closest('[data-halogen-density]');
        expect(frame?.contains(bar)).toBe(true);
        expect(table.contains(bar), 'beside the table, whose rows and cells it is none of').toBe(false);
        expect(within(bar).getByText('1 selected')).not.toBeNull();
        expect(within(bar).getByRole('button', { name: 'Delete' })).not.toBeNull();
        expect(screen.getByRole('textbox', { name: t('table.search') })).toBe(search);

        await fireEvent.click(within(bar).getByRole('button', { name: t('table.selection.clear') }));
        expect(screen.queryByRole('region', { name: 'Selected posts' })).toBeNull();
        expect(document.activeElement).toBe(screen.getByRole('checkbox', { name: t('table.selection.select_page') }));
    });

    it('keeps the columns’ names under it, whose sort buttons the focus skips meanwhile', async () => {
        const table = await renderTable(undefined, {
            columns: [{ ...column('title', 'Title'), sortable: true }, column('status', 'Status')],
        } as Partial<Resource['table']>);
        const sort = () => within(table).getByRole('button', { name: 'Title' });
        expect(sort().tabIndex).toBe(0);
        await fireEvent.click(within(within(table).getAllByRole('row')[1]).getByRole('checkbox'));
        await screen.findByRole('region', { name: 'Selected posts' });
        expect(sort().tabIndex).toBe(-1);
        expect(within(table).getByRole('columnheader', { name: 'Title' })).not.toBeNull();
    });

    it('clears with Escape from a row, whose focus stays, and leaves a field its own', async () => {
        const table = await renderTable(undefined, { searchable: true });
        const checkbox = within(within(table).getAllByRole('row')[1]).getByRole('checkbox');
        checkbox.focus();
        await fireEvent.click(checkbox);
        await screen.findByRole('region', { name: 'Selected posts' });
        await fireEvent.keyDown(screen.getByRole('textbox', { name: t('table.search') }), { key: 'Escape' });
        expect(screen.queryByRole('region', { name: 'Selected posts' })).not.toBeNull();
        await fireEvent.keyDown(checkbox, { key: 'Escape' });
        expect(screen.queryByRole('region', { name: 'Selected posts' })).toBeNull();
        expect(document.activeElement).toBe(checkbox);
    });

    it('clears with Escape from a card of a board', async () => {
        await renderTable(
            undefined,
            { board: { column: 'status' } },
            { query: { ...query, layout: 'board' }, boardColumns: [{ value: 'draft', label: 'Draft', total: 2 }] },
        );
        await screen.findByText('Draft');
        expect(screen.getByRole('heading', { name: /Draft/, level: 2 })).toBeTruthy();
        const checkbox = screen.getByRole('checkbox', { name: 'Select Draft: async traits' });
        await fireEvent.click(checkbox);
        await screen.findByRole('region', { name: 'Selected posts' });
        await fireEvent.keyDown(checkbox, { key: 'Escape' });
        expect(screen.queryByRole('region', { name: 'Selected posts' })).toBeNull();
    });

    it("offers the board's cards from its bar, which no checkbox selects at once", async () => {
        const boardColumns = ['draft', 'published'].map((value) => ({ value, label: value, total: 1 }));
        await renderTable(
            undefined,
            { board: { column: 'status' }, selectable: true },
            { query: { ...query, layout: 'board' }, boardColumns },
        );
        await fireEvent.click(await screen.findByRole('checkbox', { name: 'Select Draft: async traits' }));
        expect(screen.queryByRole('checkbox', { name: t('table.selection.select_page') })).toBeNull();
        const bar = await screen.findByRole('region', { name: 'Selected posts' });
        await fireEvent.click(within(bar).getByRole('button', { name: 'Select the 2 shown' }));
        expect(screen.getAllByRole('checkbox', { checked: true })).toHaveLength(2);
    });

    // User report: the Comments' Pending tab, which holds no deleted comment, offered to restore and delete for good.
    it('offers the built-in restore and delete for good only while a record of the page allows them', async () => {
        const trash = {
            toolbarActions: [
                ['delete', 'Delete'],
                ['restore', 'Restore'],
                ['force-delete', 'Delete permanently'],
            ].map(([name, label]) => ({
                type: 'action',
                name,
                label,
                isBuiltin: true,
            })),
        } as unknown as Partial<Resource['table']>;
        const names = [t('table.selection.delete'), t('table.selection.restore'), t('table.selection.force_delete')];
        const offered = () => names.filter((name) => screen.queryByRole('button', { name, hidden: true }) !== null);
        const table = await renderTable(undefined, trash, { bulkActions: { '1': ['delete'], '2': ['delete'] } });
        await fireEvent.click(within(within(table).getAllByRole('row')[1]).getByRole('checkbox'));
        await screen.findByRole('region', { name: 'Selected posts' });
        expect(offered()).toEqual([names[0]]);
        cleanup();

        const mixed = await renderTable(undefined, trash, {
            bulkActions: { '1': ['delete'], '2': ['restore', 'force-delete'] },
        });
        await fireEvent.click(within(within(mixed).getAllByRole('row')[1]).getByRole('checkbox'));
        await screen.findByRole('region', { name: 'Selected posts' });
        expect(offered()).toEqual(names);
    });

    // A column's own search sits below the toolbar's row, so it stays, and the rows stay where they are.
    it('leaves the columns’ own searches in place while records are selected', async () => {
        const table = await renderTable(undefined, {
            searchable: true,
            columns: [column('title', 'Title'), { ...column('status', 'Status'), searchableIndividually: true }],
        } as Partial<Resource['table']>);
        await vi.dynamicImportSettled();
        await tick();
        await fireEvent.click(within(within(table).getAllByRole('row')[1]).getByRole('checkbox'));
        await screen.findByRole('region', { name: 'Selected posts' });
        expect(screen.getByRole('textbox', { name: 'Search Status' })).not.toBeNull();
    });
});

describe('the rows’ actions and measures', () => {
    // U5: an action with an icon shows the icon alone in a narrow table, named and tooltipped by its label.
    it('shows a row action’s icon alone below the table’s size for labels, named and tooltipped by its label', async () => {
        const table = await renderTable(
            undefined,
            {
                recordActions: [
                    {
                        type: 'action',
                        name: 'feature',
                        label: 'Feature',
                        icon: 'pin',
                        requiresConfirmation: false,
                    },
                ],
            } as unknown as Partial<Resource['table']>,
            { recordActions: { '1': { feature: {} }, '2': { feature: {} } } },
        );
        const [first] = within(table).getAllByRole('row').slice(1);
        const button = within(first).getByRole('button', { name: 'Feature' });
        expect(button.getAttribute('aria-label')).toBe('Feature');
        expect(within(button).getByText('Feature').className).toBe('hidden @4xl:inline');
        expect(textOf(document.getElementById(button.getAttribute('aria-describedby') ?? ''))).toBe('Feature');
    });

    // B1: the list's table stays mounted as its tabs' code loads, measured where its pinned columns stick.
    it('keeps the table of a tabbed list mounted, and measured, as the tabs load', async () => {
        const table = await renderTable(undefined, {
            tabs: [
                { name: 'all', label: 'All' },
                { name: 'drafts', label: 'Drafts' },
            ],
        } as Partial<Resource['table']>);
        await vi.dynamicImportSettled();
        await tick();
        expect(table.isConnected).toBe(true);
        expect(screen.getByRole('tab', { name: 'All' }).getAttribute('aria-selected')).toBe('true');
        expect(screen.getByRole('tabpanel', { name: 'All' }).contains(table)).toBe(true);
        expect(table.parentElement?.style.getPropertyValue('--pin-start-1')).toBe('0px');
    });

    it("opens the tab that the query's `tab` names", async () => {
        await renderTable(
            undefined,
            {
                tabs: [
                    { name: 'all', label: 'All' },
                    { name: 'drafts', label: 'Drafts' },
                ],
            } as Partial<Resource['table']>,
            { query: { ...query, tab: 'drafts' } },
        );
        await vi.dynamicImportSettled();
        await tick();
        expect(screen.getByRole('tab', { name: 'Drafts' }).getAttribute('aria-selected')).toBe('true');
    });

    it('marks the tab and the sort of a visit from the click, before its records come', async () => {
        await renderTable(undefined, {
            tabs: [
                { name: 'all', label: 'All' },
                { name: 'drafts', label: 'Drafts' },
            ],
            columns: [{ ...column('title', 'Title'), sortable: true }],
        } as Partial<Resource['table']>);
        await vi.dynamicImportSettled();
        await tick();
        const visit = () => vi.mocked(router.get).mock.lastCall![2] as { onStart: () => void; onFinish: () => void };
        const isSelected = (name: string) => screen.getByRole('tab', { name }).getAttribute('aria-selected');

        await fireEvent.click(screen.getByRole('tab', { name: 'Drafts' }));
        visit().onStart();
        await tick();
        expect([isSelected('All'), isSelected('Drafts')]).toEqual(['false', 'true']);
        visit().onFinish();
        await tick();
        expect([isSelected('All'), isSelected('Drafts')], 'the visit failed').toEqual(['true', 'false']);

        await fireEvent.click(screen.getByRole('button', { name: 'Title' }));
        visit().onStart();
        await tick();
        const header = () => screen.getByRole('columnheader', { name: /Title/ }).getAttribute('aria-sort');
        expect(header()).toBe('ascending');
        visit().onFinish();
        await tick();
        expect(header()).toBe('none');
    });

    // Every cell inherits an offset, so each write styles and lays out the whole table again.
    it('writes no offset while the pinned columns render where they stick', async () => {
        vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockReturnValue(new DOMRect(0, 0, 40, 40));
        const table = await renderTable();
        expect(getComputedStyle(within(table).getAllByRole('columnheader')[1]).insetInlineStart).toBe('40px');
        expect(table.parentElement!.hasAttribute('style')).toBe(false);
    });

    // B15: the scroller's own size measures the pinned columns again, as a table resized after it mounted needs.
    it('measures the pinned columns again in the frame after the scroller resizes', async () => {
        const observers: { callback: ResizeObserverCallback; elements: Element[] }[] = [];
        vi.stubGlobal(
            'ResizeObserver',
            class {
                elements: Element[] = [];
                constructor(callback: ResizeObserverCallback) {
                    observers.push({ callback, elements: this.elements });
                }
                observe(element: Element) {
                    this.elements.push(element);
                }
                unobserve() {}
                disconnect() {}
            },
        );
        try {
            const scroller = (await renderTable()).parentElement!;
            expect(scroller.style.getPropertyValue('--pin-start-1')).toBe('0px');
            vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockReturnValue({
                width: 40,
            } as DOMRect);
            for (const observer of observers.filter(({ elements }) => elements.includes(scroller)))
                observer.callback([], observer as unknown as ResizeObserver);
            await tick();
            expect(scroller.style.getPropertyValue('--pin-start-1')).toBe('0px');
            await new Promise(requestAnimationFrame);
            expect(scroller.style.getPropertyValue('--pin-start-1')).toBe('40px');
        } finally {
            vi.unstubAllGlobals();
        }
    });
});

describe('the footer', () => {
    // U12: the footer lays itself out by its own width, on one row.
    it('lays the pager out by its own width, the range and the numbered pages showing as it has room', async () => {
        const link = (page: number | null) => ({
            url: null,
            label: String(page),
            page,
            active: page === 1,
        });
        await renderTable(undefined, {}, {
            records: {
                ...records,
                total: 30,
                last_page: 3,
                links: [link(null), link(1), link(2), link(3), link(null)],
            },
        } as unknown as Partial<DataTableProps>);
        const pager = screen.getByRole('navigation', { name: t('table.pagination.label') });
        const footer = pager.closest('.\\@container');
        expect(footer).not.toBeNull();
        expect(footer?.firstElementChild?.className).toContain('whitespace-nowrap');
        expect(screen.getByText('1 to 2 of 30').className).toContain('@xl:block');
        expect(screen.getByText('Page 1 of 3').className).toContain('@5xl:hidden');
        expect(within(pager).getByRole('button', { name: 'Page 2' }).closest('li')?.className).toContain('@5xl:block');
    });

    it('draws the summary rows only while a column that summarizes shows', async () => {
        const fee = {
            ...column('fee', 'Fee'),
            toggleable: true,
            summarizers: [{ kind: 'sum', label: 'Fees' }],
        };
        const summaries = { page: { fee: { sum: 30 } }, all: { fee: { sum: 90 } } };
        for (const [hidden, shown] of [
            [true, false],
            [false, true],
        ] as const) {
            await renderTable(
                undefined,
                { columns: [column('title', 'Title'), { ...fee, toggledHiddenByDefault: hidden }] } as Partial<
                    Resource['table']
                >,
                { summaries } as Partial<DataTableProps>,
            );
            await vi.dynamicImportSettled();
            await tick();
            // The footer's code loads after the rows, so it has loaded before a check that it stays away.
            await vi.dynamicImportSettled();
            await tick();
            expect(screen.queryAllByRole('rowheader', { name: 'All posts' })).toHaveLength(shown ? 1 : 0);
            expect(screen.queryAllByRole('rowheader', { name: 'This page' })).toHaveLength(shown ? 1 : 0);
            // The table keeps its layout in the browser, which would hide the column again.
            cleanup();
            localStorage.clear();
        }
    });

    it('lines each summary up under its column, after the actions that lead the rows', async () => {
        const fee = { ...column('fee', 'Fee'), summarizers: [{ kind: 'sum', label: 'Fees' }] };
        const summaries = { all: { fee: { sum: 90 } } };
        await renderTable(
            'beforeColumns',
            { columns: [column('title', 'Title'), fee] } as Partial<Resource['table']>,
            { summaries } as Partial<DataTableProps>,
        );
        await vi.dynamicImportSettled();
        await tick();
        await vi.dynamicImportSettled();
        await tick();
        const heads = screen.getAllByRole('columnheader');
        const footer = screen.getByRole('rowheader', { name: 'All posts' }).closest('tr') as HTMLElement;
        const cells = [...footer.children] as HTMLTableCellElement[];
        const spanned = cells.reduce((count, cell) => count + cell.colSpan, 0);
        expect(spanned).toBe(heads.length);
        // The actions and the selection keep their own cells, and the heading spans the columns before Fee, which holds
        // the sum.
        const heading = cells.findIndex((cell) => cell.tagName === 'TH');
        expect(heading).toBe(heads.findIndex((head) => textOf(head) === 'Title'));
        expect(cells[heading].colSpan).toBe(1);
        expect(textOf(cells[heading + 1])).toContain('Fees');
    });

    // B7: a client-side table's summary counts the rows that its search in the browser leaves.
    it('counts the rows that a client-side table shows in its summary', async () => {
        await renderTable(
            undefined,
            { clientSide: true, columns: [{ ...column('title', 'Title'), searchable: true }] } as Partial<
                Resource['table']
            >,
            { query: { ...query, search: 'Rust' } },
        );
        await vi.dynamicImportSettled();
        await tick();
        expect(within(await screen.findByRole('table')).getAllByRole('row')).toHaveLength(2);
        expect(screen.getByText('1 post')).not.toBeNull();
    });

    // T26.7: the browser sums up the records that its search leaves, of every match while the list holds them all, and
    // of its batch alone when there are more.
    it('sums up the records that a client-side table holds after its search in the browser', async () => {
        const capacity = { ...column('capacity', 'Capacity'), summarizers: [{ kind: 'sum', label: 'Seats' }] };
        const held = {
            ...records,
            data: [
                { id: 1, title: 'Hanoi hall', capacity: 120 },
                { id: 2, title: 'Saigon loft', capacity: 40 },
                { id: 3, title: 'Hanoi garage', capacity: 30 },
            ],
        } as unknown as Records;
        const table = {
            clientSide: true,
            columns: [{ ...column('title', 'Title'), searchable: true }, capacity],
        } as Partial<Resource['table']>;
        await renderTable(undefined, table, { records: held, query: { ...query, search: 'hanoi' } });
        await vi.dynamicImportSettled();
        await tick();
        await vi.dynamicImportSettled();
        await tick();
        const all = (await screen.findByRole('rowheader', { name: 'All posts' })).closest('tr') as HTMLElement;
        expect(textOf(all)).toContain('150');
        expect(screen.queryByRole('rowheader', { name: 'This page' })).toBeNull();
        cleanup();

        await renderTable(undefined, table, {
            records: { ...held, next_page_url: '/admin/posts?page=2' } as unknown as Records,
            query,
        });
        await vi.dynamicImportSettled();
        await tick();
        await vi.dynamicImportSettled();
        await tick();
        const page = (await screen.findByRole('rowheader', { name: 'This page' })).closest('tr') as HTMLElement;
        expect(textOf(page)).toContain('190');
        expect(screen.queryByRole('rowheader', { name: 'All posts' })).toBeNull();
    });

    // T49.7: the table is built once, with the features that search in the browser, which fold accents as the server.
    it("searches a client-side table from its first paint, as the server's search folds accents", async () => {
        await renderTable(
            undefined,
            { clientSide: true, columns: [{ ...column('title', 'Title'), searchable: true }] } as Partial<
                Resource['table']
            >,
            {
                records: {
                    ...records,
                    data: [
                        { id: 1, title: 'Hà Nội meetup' },
                        { id: 2, title: 'Rust night' },
                    ],
                } as unknown as Records,
                query: { ...query, search: 'ha noi' },
            },
        );
        await tick();
        expect(screen.queryByText('Rust night'), 'no paint shows a record that the search leaves out').toBeNull();
        await vi.dynamicImportSettled();
        await tick();
        const rows = within(await screen.findByRole('table')).getAllByRole('row');
        expect(rows).toHaveLength(2);
        expect(within(rows[1]!).getByText('Hà Nội meetup')).not.toBeNull();
    });
});

describe('a table too narrow for its columns', () => {
    const publish = { type: 'action', name: 'publish', label: 'Publish' };
    const edit = { type: 'action', name: 'edit', label: 'Edit' };
    const box = () => screen.getByRole('table').parentElement!;
    const measure = async () => (await box()).style.getPropertyValue('--title-measure');
    const isTight = () => screen.getByRole('table').hasAttribute('data-tight');
    // Its titles take 300 px and may give up 28, and the gaps 80.
    const renderIn = (width: number, needed: number) => {
        vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(width);
        vi.spyOn(HTMLElement.prototype, 'offsetWidth', 'get').mockReturnValue(300);
        vi.spyOn(HTMLElement.prototype, 'scrollWidth', 'get').mockImplementation(function (this: HTMLElement) {
            const title = Number.parseFloat(this.style?.getPropertyValue('--title-measure') || '300');
            return needed - (300 - title) - (this.querySelector('table[data-tight]') ? 80 : 0);
        });
    };
    const renderNarrow = async (width: number, needed: number) => {
        renderIn(width, needed);
        await renderTable(
            undefined,
            { recordActions: [publish, edit] } as unknown as Partial<Resource['table']>,
            {
                recordActions: { 1: { publish: {}, edit: {} }, 2: { publish: {}, edit: {} } },
            } as Partial<DataTableProps>,
        );
    };

    // The list's box at a window of 1440, 1300 and 1024 with the sidebar open.
    it.each([1126, 986, 710])("keeps a row's visible action beside its menu in %i px", async (width) => {
        await renderNarrow(width, 1180);
        expect(screen.getAllByRole('button', { name: 'Publish' })).toHaveLength(2);
        const [menu] = screen.getAllByRole('button', { name: /^Open actions for / });
        await fireEvent.click(menu);
        expect(await screen.findByRole('menuitem', { name: 'Edit' })).toBeTruthy();
        expect(screen.queryByRole('menuitem', { name: 'Publish' })).toBeNull();
    });

    it('leaves a table that fits as it is', async () => {
        await renderNarrow(1180, 1180);
        expect(await measure()).toBe('');
        expect(isTight()).toBe(false);
    });

    it('takes from the gaps first, then from the titles down to a readable width, and then scrolls', async () => {
        await renderNarrow(1126, 1180);
        expect(await measure()).toBe('');
        expect(isTight()).toBe(true);
        cleanup();
        await renderNarrow(1090, 1180);
        expect(await measure()).toBe('290px');
        cleanup();
        await renderNarrow(710, 1180);
        expect(await measure()).toBe('272px');
        expect((await box()).scrollWidth).toBeGreaterThan((await box()).clientWidth);
        const cell = screen.getAllByRole('button', { name: 'Publish' })[0]!.closest('td')!;
        expect(cell.dataset.pinned).toBe('end');
    });

    // A cell's control or value may come after the paint.
    it('stays as it is while a cell grows, and fits anew as the box changes', async () => {
        onTestFinished(() => void vi.unstubAllGlobals());
        const resized: (() => void)[] = [];
        vi.stubGlobal(
            'ResizeObserver',
            class {
                constructor(callback: () => void) {
                    resized.push(callback);
                }
                observe() {}
                disconnect() {}
            },
        );
        const resize = async (width: number, needed: number) => {
            renderIn(width, needed);
            resized.forEach((callback) => callback());
            await tick();
        };
        await renderNarrow(1180, 1180);
        await resize(1180, 1200);
        expect(isTight()).toBe(false);
        await resize(1110, 1200);
        expect(isTight()).toBe(true);
        expect(await measure()).toBe('290px');
        await resize(1200, 1200);
        expect(isTight()).toBe(false);
        expect(await measure()).toBe('');
    });
});

describe('the summaries of a group', () => {
    const summed = (name: string, label: string) => ({ ...column(name, label), summarizers: [{ kind: 'count' }] });
    const renderGroups = async (columns: unknown[], summaries: object, collapsed = false) => {
        await renderTable(
            undefined,
            { columns, groups: [{ name: 'status', label: 'Status', collapsible: true, collapsed }] } as Partial<
                Resource['table']
            >,
            {
                groups: [{ key: 'draft', title: 'Draft', start: 0, count: 2, summaries }],
                query: { ...query, group: { name: 'status', descending: false } },
            } as Partial<DataTableProps>,
        );
        await vi.dynamicImportSettled();
        await tick();
        return screen.getByText('Draft', { selector: '[data-group-row] *' }).closest('tr')!;
    };

    it("end the group's heading when a single column sums up, and take a row of their own otherwise", async () => {
        const heading = await renderGroups([summed('title', 'Title')], { title: { count: 2 } });
        expect(textOf(within(heading).getByRole('definition'))).toBe('2');
        expect(screen.queryByRole('rowheader', { name: 'Draft' })).toBeNull();
        cleanup();

        const plain = await renderGroups([column('id', 'ID'), summed('title', 'Title'), summed('status', 'Status')], {
            title: { count: 2 },
            status: { count: 2 },
        });
        expect(within(plain).queryByRole('definition')).toBeNull();
        expect(screen.getByRole('rowheader', { name: 'Draft' })).toBeTruthy();
    });

    it("are all in a collapsed group's heading, which is all that shows of it", async () => {
        const columns = [column('id', 'ID'), summed('title', 'Title'), summed('status', 'Status')];
        const heading = await renderGroups(columns, { title: { count: 2 }, status: { count: 3 } }, true);
        expect(
            within(heading)
                .getAllByRole('definition')
                .map((value) => textOf(value)),
        ).toEqual(['2', '3']);
        expect(
            within(heading)
                .getAllByRole('term')
                .map((term) => textOf(term)),
        ).toEqual(['Title (Count)', 'Status (Count)']);
        expect(screen.queryByRole('rowheader', { name: 'Draft' })).toBeNull();
    });
});

describe('the empty state', () => {
    it('names the tab that holds no records, unless it is the one that the list opens on', async () => {
        const none = { ...records, data: [], total: 0, from: null, to: null } as unknown as Records;
        const tabs = {
            tabs: [
                { name: 'all', label: 'All' },
                { name: 'drafts', label: 'Drafts' },
            ],
        } as Partial<Resource['table']>;
        await renderTable(undefined, tabs, { records: none, query: { ...query, tab: 'drafts' } });
        await vi.dynamicImportSettled();
        await tick();
        expect(await screen.findByText('No posts in Drafts')).toBeTruthy();
        cleanup();
        await renderTable(undefined, tabs, { records: none });
        expect(await screen.findByText('No posts')).toBeTruthy();
    });

    it('says that the list holds none with its filters at their defaults', async () => {
        const none = { ...records, data: [], total: 0, from: null, to: null } as unknown as Records;
        const status = { component: 'SelectFilter', name: 'status', label: 'Status', options: { ready: 'Ready' } };
        const filters = [{ ...status, default: 'ready' }] as Resource['table']['filters'];
        await renderTable(undefined, { filters }, { records: none, query: { ...query, filters: { status: 'ready' } } });
        expect(await screen.findByText('No posts')).toBeTruthy();
    });

    it('stands under the columns’ header after a search that found nothing, and offers to clear it', async () => {
        const onGet = vi.spyOn(router, 'get').mockImplementation(() => {});
        await renderTable(
            undefined,
            {},
            {
                records: { ...records, data: [], total: 0, from: null, to: null } as unknown as Records,
                query: { ...query, search: 'nothing' },
            },
        );
        await vi.dynamicImportSettled();
        await tick();
        const table = screen.getByRole('table');
        expect(within(table).getByRole('columnheader', { name: 'Title' })).toBeTruthy();
        expect(screen.getByText('No posts match')).toBeTruthy();
        await fireEvent.click(screen.getByRole('button', { name: 'Clear search and filters' }));
        expect(onGet).toHaveBeenCalled();
    });
});

describe('editable cells', () => {
    const featured = { ...column('featured', 'Featured'), component: 'ToggleColumn' };
    const rows = {
        ...records,
        data: [
            { id: 1, title: 'Rust in production', featured: false },
            { id: 2, title: 'Draft: async traits', featured: false, $cells: { featured: { disabled: true } } },
        ],
    } as unknown as Records;

    it('disables the control of a cell that its row disables', async () => {
        await renderTable(undefined, { columns: [column('title', 'Title'), featured] }, { records: rows });
        const switches = await screen.findAllByRole('switch', { name: 'Featured' });
        expect(switches.map((control) => control.hasAttribute('data-disabled'))).toEqual([false, true]);
    });

    it('reloads the written row alone on a list that scrolls infinitely, under the URL the page shows', async () => {
        const patch = vi.spyOn(router, 'patch').mockImplementation(() => {});
        await renderTable(
            undefined,
            { columns: [column('title', 'Title'), featured], infiniteScroll: true },
            { records: rows },
        );
        const [first] = await screen.findAllByRole('switch', { name: 'Featured' });
        await fireEvent.click(first);
        await waitFor(() => expect(patch).toHaveBeenCalledOnce());
        const [url, body, options] = patch.mock.calls[0]!;
        expect(url).toMatch(/\/1\/columns\/featured$/);
        expect(body).toMatchObject({ value: true });
        expect(options).toMatchObject({ only: ROW_PROPS, preserveUrl: true });
    });

    it('reloads the page after a write on a list with pages', async () => {
        const patch = vi.spyOn(router, 'patch').mockImplementation(() => {});
        await renderTable(undefined, { columns: [column('title', 'Title'), featured] }, { records: rows });
        const [first] = await screen.findAllByRole('switch', { name: 'Featured' });
        await fireEvent.click(first);
        await waitFor(() => expect(patch).toHaveBeenCalledOnce());
        expect(patch.mock.calls[0]![2]).not.toHaveProperty('only');
        expect(patch.mock.calls[0]![2]).not.toHaveProperty('preserveUrl');
    });
});

describe('a reorderable table', () => {
    const reorderable = { reorderable: true, withoutPagination: true } as Partial<Resource['table']>;

    it('moves its rows by their handles while the user reorders them, with what a row does on a click set aside', async () => {
        const table = await renderTable(undefined, reorderable);
        expect(within(table).queryByRole('button', { name: 'Reorder Rust in production' })).toBeNull();
        await fireEvent.click(screen.getByRole('button', { name: t('table.reorder.enable') }));

        expect(screen.getByRole('button', { name: t('table.reorder.disable') })).toBeTruthy();
        // The rows that move load as reordering starts.
        expect(await within(table).findByRole('button', { name: 'Reorder Rust in production' })).toBeTruthy();
        expect(within(table).queryAllByRole('checkbox')).toEqual([]);
        expect(within(table).queryByRole('link')).toBeNull();
        expect(within(table).queryByRole('button', { name: 'Edit' })).toBeNull();

        await fireEvent.click(screen.getByRole('button', { name: t('table.reorder.disable') }));
        expect(within(table).queryByRole('button', { name: 'Reorder Rust in production' })).toBeNull();
        expect(within(table).getAllByRole('checkbox').length).toBeGreaterThan(0);
    });

    it('stops reordering once a search leaves records out, and offers it again once the list shows them all', async () => {
        const props: Omit<DataTableProps, 'query'> = {
            resource: resource(undefined, reorderable),
            records,
            can: { '1': ['view', 'update'], '2': ['view', 'update'] },
        };
        const { rerender } = await render(() => part(DataTable, { ...props, query }));
        await fireEvent.click(screen.getByRole('button', { name: t('table.reorder.enable') }));
        expect(await screen.findByRole('button', { name: 'Reorder Rust in production' })).toBeTruthy();

        await rerender(() => part(DataTable, { ...props, query: { ...query, search: 'rust' } }));
        expect(screen.queryByRole('button', { name: 'Reorder Rust in production' })).toBeNull();
        expect(screen.getByRole('button', { name: t('table.reorder.enable') }).getAttribute('aria-disabled')).toBe(
            'true',
        );

        await rerender(() => part(DataTable, { ...props, query }));
        expect(screen.queryByRole('button', { name: 'Reorder Rust in production' })).toBeNull();
        expect(
            screen.getByRole('button', { name: t('table.reorder.enable') }).getAttribute('aria-disabled'),
        ).toBeNull();
    });

    it("reorders a client-side table in its default sort, which the server sends as the query's sort", async () => {
        const sections = {
            reorderable: true,
            clientSide: true,
            defaultSort: { column: 'position', descending: false },
        } as Partial<Resource['table']>;
        const sorted = { ...query, sort: [{ name: 'position', descending: false }] };
        await renderTable(undefined, sections, { query: sorted });
        const table = await screen.findByRole('table');
        const toggle = screen.getByRole('button', { name: t('table.reorder.enable') });
        expect(toggle.getAttribute('aria-disabled')).toBeNull();
        await fireEvent.click(toggle);
        expect(await within(table).findByRole('button', { name: 'Reorder Rust in production' })).toBeTruthy();

        cleanup();
        await renderTable(undefined, sections, { query: { ...query, sort: [{ name: 'title', descending: false }] } });
        await screen.findByRole('table');
        expect(screen.getByRole('button', { name: t('table.reorder.enable') }).getAttribute('aria-disabled')).toBe(
            'true',
        );
    });

    it('offers no reordering to a user whom the policy denies it', async () => {
        await renderTable(undefined, { withoutPagination: true });
        expect(screen.queryByRole('button', { name: t('table.reorder.enable') })).toBeNull();
    });
});

// P72 audits 1 and 5: a quiet table on the card's surface, whose current page is marked by more than a fill.
describe('the list’s quiet chrome', () => {
    const classes = (element: Element | null | undefined) => (element?.getAttribute('class') ?? '').split(' ');

    it('shows an unsorted column’s arrows on hover or focus alone, and a sorted column’s always', async () => {
        const columns = [
            { ...column('title', 'Title'), sortable: true },
            { ...column('status', 'Status'), sortable: true },
        ];
        const table = await renderTable(undefined, { columns } as Partial<Resource['table']>, {
            query: { ...query, sort: [{ name: 'status', descending: false }] },
        });
        const [, title, status] = within(table).getAllByRole('columnheader');
        const arrows = (header: HTMLElement) => classes(header.querySelector('svg'));
        expect(arrows(title)).toEqual(expect.arrayContaining(['opacity-0', 'group-hover/button:opacity-100']));
        expect(title.getAttribute('aria-sort')).toBe('none');
        expect(status.getAttribute('aria-sort')).toBe('ascending');
        expect(arrows(status)).not.toContain('opacity-0');
        expect(classes(within(status).getByRole('button'))).toContain('text-foreground');
        expect(classes(within(title).getByRole('button'))).not.toContain('text-foreground');
    });

    it('marks the current page alone', async () => {
        const link = (page: number | null) => ({ url: null, label: String(page), page, active: page === 2 });
        await renderTable(undefined, { extremePaginationLinks: true }, {
            records: {
                ...records,
                current_page: 2,
                total: 30,
                last_page: 3,
                links: [link(null), link(1), link(2), link(3), link(null)],
            },
        } as unknown as Partial<DataTableProps>);
        const pager = screen.getByRole('navigation', { name: t('table.pagination.label') });
        const names = within(pager)
            .getAllByRole('button')
            .map((button) => [textOf(button) || button.ariaLabel, button.getAttribute('aria-current')]);
        expect(names).toEqual([
            ['First', null],
            ['Previous', null],
            ['1', null],
            ['2', 'page'],
            ['3', null],
            ['Next', null],
            ['Last', null],
        ]);
    });

    it('offers no page size where the smallest already shows the whole list', async () => {
        const pages = { paginationPageOptions: [10, 25] } as Partial<Resource['table']>;
        const picker = () => screen.queryByRole('combobox', { name: t('table.pagination.per_page') });
        await renderTable(undefined, pages);
        expect(picker()).toBeNull();
        cleanup();
        await renderTable(undefined, pages, {
            records: { ...records, total: 30, last_page: 3 },
        } as unknown as Partial<DataTableProps>);
        expect(picker()).toBeTruthy();
    });

    it("cuts a search's placeholder with an ellipsis where its field is narrower", async () => {
        await renderTable(undefined, {
            searchable: true,
            columns: [column('title', 'Title'), { ...column('status', 'Status'), searchableIndividually: true }],
        } as Partial<Resource['table']>);
        for (const name of [t('table.search'), 'Search Status']) {
            expect(classes(screen.getByRole('textbox', { name }))).toContain('text-ellipsis');
        }
    });
});
