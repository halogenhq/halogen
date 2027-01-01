// @vitest-environment jsdom
import { beforeEach, describe, expect, it } from 'vitest';
import type { Column, RecordActionState, Records, Resource, ResourceRecord } from './contract.gen';
import {
    isRowClick,
    leadsToRecord,
    recordLinkColumn,
    rowLinkColumns,
    rowRules,
    rowTint,
    showsCards,
    type RowRulesOptions,
    type RowState,
    isShiftEvent,
    sameRow,
} from './table-rows';

const column = (name: string, rest: object = {}) => ({ component: 'TextColumn', name, label: name, ...rest }) as Column;
const record = (rest: object = {}) => ({ id: 1, ...rest }) as ResourceRecord;

function rules(table: object = {}, options: Partial<RowRulesOptions> = {}) {
    const resource = { slug: 'posts', recordRouteKeyName: 'id', table: { recordActions: [], ...table } };
    return rowRules({
        resource: resource as unknown as Resource,
        records: { data: [record(), record({ id: 2 })] } as unknown as Records,
        can: { '1': ['view', 'update'] },
        recordUrls: {},
        recordActions: {},
        bulkActions: {},
        base: '/admin/posts',
        panelPath: '/admin',
        expands: false,
        ...options,
    });
}

describe('rowRules', () => {
    it('leads each row where the user may go', () => {
        const { rowTarget, allows } = rules();
        expect(rowTarget(record())?.url).toBe('/admin/posts/1/edit');
        expect(rowTarget(record({ id: 2 }))).toBeNull();
        expect(allows(record({ id: 2 }), 'view')).toBe(false);
    });

    it('selects the records that a bulk action takes, or any beside an action that reads the selection', () => {
        const bulk = rules({}, { bulkActions: { '2': ['delete'] } });
        expect([bulk.isSelectable(record()), bulk.isSelectable(record({ id: 2 }))]).toEqual([false, true]);
        expect(bulk.selectable).toBe(true);
        expect(rules().selectable).toBe(false);

        const table = { selectable: true, recordActions: [{ name: 'merge', selectedRecordsField: 'ids' }] };
        const reader = rules(table, { recordActions: { '1': { merge: {} } } } as Partial<RowRulesOptions>);
        expect(reader.isSelectable(record({ id: 2 }))).toBe(true);
        expect(rules(table).selectable).toBe(false);
    });

    it("does more on a click than follow the link as the table's `recordClick` says", () => {
        expect(rules().clicks(record(), true)).toBe(false);
        const select = rules({ recordClick: 'select' });
        expect([select.clicks(record(), true), select.clicks(record(), false)]).toEqual([true, false]);
        expect(rules({ recordClick: 'expand' }, { expands: true }).clicks(record(), false)).toBe(true);
        const preview = { recordClick: 'preview' };
        expect(rules(preview).clicks(record(), false)).toBe(true);
        expect(rules(preview).clicks(record({ id: 2 }), false)).toBe(false);
        expect(rules(preview, { embedded: 'page' }).clicks(record(), false)).toBe(false);
    });

    it("runs the Edit action, or else the View action, on a click in a relation manager's row", () => {
        const table = { recordActions: [{ name: 'archive' }, { group: [{ name: 'view' }, { name: 'edit' }] }] };
        const manager = (
            states: Record<string, RecordActionState>,
            rest: object = {},
            options: Partial<RowRulesOptions> = {},
        ) =>
            rules({ ...table, ...rest }, { embedded: 'action', recordActions: { '1': states }, ...options }).rowAction(
                record(),
            );
        expect(manager({ view: {}, edit: {} })).toBe('edit');
        expect(manager({ view: {}, edit: { disabled: true } })).toBe('view');
        expect(manager({ archive: {} })).toBeNull();
        expect(manager({ view: {}, edit: {} }, { recordClick: 'preview' })).toBe('view');
        expect(manager({ edit: {} }, { recordClick: 'select' })).toBeNull();
        expect(manager({ edit: {} }, {}, { recordUrls: { '1': null } })).toBeNull();
        expect(manager({ edit: {} }, {}, { embedded: 'page' })).toBeNull();
    });
});

describe('showsCards', () => {
    it('is for a phone, unless the table opts out, and for a layout of columns at every width', () => {
        const table = (rest: object) => ({ table: rest }) as Pick<Resource, 'table'>;
        expect([showsCards(table({}), true), showsCards(table({}), false)]).toEqual([true, false]);
        expect(showsCards(table({ withoutStackedOnMobile: true }), true)).toBe(false);
        expect(showsCards(table({ columnsLayout: [{}] }), false)).toBe(true);
    });
});

describe("a row's link", () => {
    it('prefers the title, then text, then a column that hides on a narrow table', () => {
        const columns = [
            column('late', { visibleFrom: 'lg' }),
            column('icon', { component: 'IconColumn' }),
            column('email', { copyable: true }),
            column('status'),
            column('title'),
        ];
        expect(rowLinkColumns(columns, 'title')).toEqual(['title', 'status', 'icon', 'late']);
    });

    it('leaves a cell with a safe URL of its own', () => {
        const linked = (url: string) => record({ $cells: { title: { url } } });
        expect(recordLinkColumn(['title', 'status'], linked('/admin/users/3'))).toBe('status');
        expect(recordLinkColumn(['title', 'status'], linked('javascript:alert(1)'))).toBe('title');
    });

    it('tells a cell that names a related record by its page or its card', () => {
        const author = (state: object) => record({ $cells: { author: state } });
        expect(leadsToRecord(author({ url: '/admin/users/3' }), column('author'), '/admin')).toBe(true);
        expect(leadsToRecord(author({ peek: '/peek' }), column('author'), '/admin')).toBe(true);
        expect(leadsToRecord(author({ url: '/authors/3' }), column('author'), '/admin')).toBe(false);
        expect(leadsToRecord(author({ peek: '/peek' }), column('author', { wrap: true }), '/admin')).toBe(false);
    });
});

describe('isRowClick', () => {
    beforeEach(() => {
        document.body.innerHTML = `
            <table><tbody><tr id="row">
                <td id="actions"><button id="menu"></button></td>
                <td data-column="title"><span id="text"></span><a id="link" href="/"></a></td>
                <td data-column="email"><i data-without-click><b id="email"></b></i></td>
            </tr></tbody></table>
            <div id="card"><p id="blank"></p></div>
            <div id="outside"></div>`;
    });

    const click = (row: string, target: string) =>
        isRowClick(document.getElementById(row)!, { type: 'click', target: document.getElementById(target) });

    it("takes a click on a column's cell, but not on a control in it or a cell that opts out", () => {
        expect(['text', 'link', 'email', 'actions', 'menu', 'outside'].map((id) => click('row', id))).toEqual([
            true,
            false,
            false,
            false,
            false,
            false,
        ]);
    });

    it("takes a click on a card's blank space", () => {
        expect(click('card', 'blank')).toBe(true);
    });
});

describe('rowTint', () => {
    it("draws the record's own colour over a stripe", () => {
        expect(rowTint(record(), 1, { striped: false })).toBeUndefined();
        expect([0, 1].map((index) => rowTint(record(), index, { striped: true }))).toEqual([undefined, 'bg-muted']);
        const danger = record({ $color: 'danger' });
        expect(rowTint(danger, 1, { striped: true })).not.toBe('bg-muted');
        expect(rowTint(danger, 1, { striped: true, surface: 'pinned' })).not.toBe(
            rowTint(danger, 1, { striped: true }),
        );
    });
});

it('tells two rows apart by what they hold, not by who made them', () => {
    const row = { key: '1', record: { title: 'A' } } as unknown as RowState;
    expect(sameRow(row, structuredClone(row))).toBe(true);
    expect(sameRow(row, { ...row, record: { title: 'B' } } as unknown as RowState)).toBe(false);
});

it('knows the click and the key that Shift goes with', () => {
    expect(isShiftEvent(new MouseEvent('click', { shiftKey: true }))).toBe(true);
    expect(isShiftEvent(new KeyboardEvent('keydown', { shiftKey: true }))).toBe(true);
    expect([isShiftEvent(new MouseEvent('click')), isShiftEvent(new Event('change')), isShiftEvent(undefined)]).toEqual(
        [false, false, false],
    );
});
