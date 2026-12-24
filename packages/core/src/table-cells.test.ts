import { describe, expect, it } from 'vitest';
import type { Column, Resource, Table } from './contract.gen';
import { ariaSort, columnClass, groupSpans, tableColumns } from './table-cells';
import { defaultLayout } from './table-layout';

const column = (name: string, rest: object = {}) => ({ component: 'TextColumn', name, label: name, ...rest }) as Column;

function columnsOf(
    { columns = ['title', 'status', 'author'].map((name) => column(name)), ...table }: Partial<Table> = {},
    { layout = {}, narrow = false, expands = false, titleAttribute = 'title' as string | null } = {},
) {
    const resource = { table: { columns, ...table }, recordTitleAttribute: titleAttribute } as unknown as Resource;
    return tableColumns(resource, { layout: { ...defaultLayout(columns), ...layout }, narrow, expands });
}

describe('tableColumns', () => {
    it("shows the viewer's columns in their order", () => {
        const { shown } = columnsOf(
            {},
            { layout: { columnOrder: ['author', 'title', 'status'], columnVisibility: { status: false } } },
        );
        expect(shown.map(({ name }) => name)).toEqual(['author', 'title']);
    });

    it('keeps the selection, the title and the actions in view', () => {
        expect(columnsOf().pinning).toEqual({ start: ['select', 'title'], end: ['actions'] });
        expect(columnsOf({ recordActionsPosition: 'beforeColumns' }, { expands: true }).pinning).toEqual({
            start: ['select', 'expand', 'actions', 'title'],
            end: [],
        });
        expect(columnsOf({ recordActionsPosition: 'beforeCells' }).pinning.start).toEqual([
            'actions',
            'select',
            'title',
        ]);
    });

    it('scrolls the title along on a phone, and pins it once where the viewer pins it', () => {
        expect(columnsOf({}, { narrow: true })).toMatchObject({ recordTitle: 'title', title: undefined });
        expect(columnsOf({}, { layout: { pinned: ['status', 'title'] } }).pinning.start).toEqual([
            'select',
            'status',
            'title',
        ]);
    });

    it("keeps the title's place though another column holds the row's link", () => {
        const columns = [column('title', { copyable: true }), column('status')];
        expect(columnsOf({ columns })).toMatchObject({ links: ['status'], title: 'title' });
        expect(columnsOf({ columns }, { titleAttribute: null })).toMatchObject({
            recordTitle: undefined,
            title: 'status',
        });
    });
});

describe('groupSpans', () => {
    it("spans a group's columns side by side, and leaves the others apart", () => {
        const dates = { label: 'Dates', columns: ['created', 'updated'] };
        const spans = (ids: string[]) =>
            groupSpans(ids, [dates]).map(({ first, group, columns }) => [first, group?.label, columns]);
        expect(spans(['title', 'status', 'created', 'updated'])).toEqual([
            ['title', undefined, 1],
            ['status', undefined, 1],
            ['created', 'Dates', 2],
        ]);
        expect(spans(['created', 'title', 'updated'])).toEqual([
            ['created', 'Dates', 1],
            ['title', undefined, 1],
            ['updated', 'Dates', 1],
        ]);
    });
});

describe('columnClass', () => {
    it("holds the column's alignment, the width it shows from and its share", () => {
        expect(columnClass(column('title'))).toBeUndefined();
        expect(columnClass(column('title', { alignment: 'start', visibleFrom: 'md', grow: true }))).toBe(
            'text-start hidden @md:table-cell w-full',
        );
    });
});

describe('ariaSort', () => {
    it("names the direction in ARIA's words", () => {
        expect([ariaSort('asc'), ariaSort('desc'), ariaSort(false)]).toEqual(['ascending', 'descending', 'none']);
    });
});
