import { describe, expect, it, vi } from 'vitest';
import { bulkActionState, bulkExport, bulkRun, offeredBulkActions, selectionWords } from './bulk-run';
import type { Action, Records, Resource } from './contract.gen';
import type { Translator } from './i18n';
import type { Selection, SelectionSnapshot } from './table-selection';

const t: Translator = (key, replacements = {}) => [key, ...Object.values(replacements)].join('|');
const resource = {
    modelLabel: 'post',
    pluralModelLabel: 'posts',
    recordRouteKeyName: 'id',
    table: { columns: [], maxSelectableRecords: 100, toolbarActions: [] },
} as unknown as Resource;
const chosen = (changes: Partial<SelectionSnapshot> = {}): SelectionSnapshot => ({
    keys: new Set(['1', '2']),
    page: 'some',
    allMatching: false,
    except: [],
    ...changes,
});
const every = chosen({ allMatching: true, except: ['2'], page: 'all' });
const selection = () =>
    ({
        clear: vi.fn(),
        selectAll: vi.fn(),
        togglePage: vi.fn(),
        versions: () => ({ '1': 4 }),
    }) as unknown as Selection;
const run = (action: Partial<Action>, picked = chosen(), held = selection(), onDeselected = vi.fn()) =>
    bulkRun({ name: 'publish', label: 'Publish', ...action } as Action, picked, {
        selection: held,
        resource,
        total: 40,
        allowed: { '1': ['publish'], '2': [] },
        tableProp: undefined,
        t,
        locale: 'en',
        onDeselected,
    });

describe("a bulk action's run", () => {
    it('names the records that it runs on, one by the singular', () => {
        expect(run({}).heading).toBe('actions.modal.heading_records|Publish|table.records|2|posts');
        expect(run({}, chosen({ keys: new Set(['1']) })).heading).toContain('table.records|1|post');
        expect(run({}, every).heading).toContain('table.records|39|posts');
    });

    it('posts the versions that the action requires', () => {
        expect(run({}).selection).toEqual({ keys: ['1', '2'] });
        expect(run({ requiresVersion: true }).selection).toEqual({ keys: ['1', '2'], versions: { '1': 4 } });
    });

    it('patches the cells of its rows at once, but those of a column with HTML', () => {
        const columns = [
            { component: 'TextColumn', name: 'body', label: 'Body', html: true },
            { component: 'TextColumn', name: 'status', label: 'Status' },
        ];
        const { optimistic } = bulkRun(
            { name: 'publish', label: 'Publish', optimistic: { status: 'live', body: 'Hi' } } as unknown as Action,
            chosen(),
            {
                selection: selection(),
                resource: { ...resource, table: { ...resource.table, columns } } as unknown as Resource,
                total: 40,
                allowed: { '1': ['publish'], '2': [] },
                tableProp: undefined,
                t,
                locale: 'en',
                onDeselected: vi.fn(),
            },
        );
        const row = (id: number, status: string) => ({ id, status, body: '<b>Hello</b>' });
        expect(optimistic!({ records: { data: [row(1, 'draft'), row(2, 'draft')] } } as never)).toEqual({
            records: { data: [row(1, 'live'), row(2, 'draft')] },
        });
    });

    it('clears the selection after a success, for an action that asks for it', () => {
        const held = selection();
        const onDeselected = vi.fn();
        run({}, chosen(), held, onDeselected).onSuccess!();
        expect(held.clear).not.toHaveBeenCalled();
        run({ deselectRecordsAfterCompletion: true }, chosen(), held, onDeselected).onSuccess!();
        expect(held.clear).toHaveBeenCalledOnce();
        expect(onDeselected).toHaveBeenCalledOnce();
    });

    it('patches the selected rows that allow an optimistic action', () => {
        const { optimistic } = run({ optimistic: { status: 'live' } });
        const records = { data: [{ id: 1 }, { id: 2 }, { id: 3 }] };
        expect(optimistic!({ records } as never)).toEqual({
            records: { data: [{ id: 1, status: 'live' }, { id: 2 }, { id: 3 }] },
        });
    });

    it('words a built-in delete, and counts a confirmed one of every matching record', () => {
        const remove = { name: 'delete', label: 'Delete', requiresConfirmation: true };
        expect(run(remove)).toMatchObject({
            heading: 'table.bulk_delete.heading|table.records|2|posts',
            submit: 'table.bulk_delete.submit|table.records|2|posts',
            description: 'table.bulk_delete.description|posts',
        });
        expect(run(remove).countToType).toBeUndefined();
        expect(run(remove, every).countToType).toBe(39);
        expect(run({ ...remove, requiresConfirmation: false }, every).countToType).toBeUndefined();
    });

    it('gives the export the keys, or what every matching record leaves out', () => {
        const action = { name: 'export' } as Action;
        expect(bulkExport(action, chosen(), 40)).toEqual({ action, keys: ['1', '2'], count: 2 });
        expect(bulkExport(action, every, 40)).toEqual({ action, except: ['2'], count: 39 });
    });
});

describe("a selection's bar", () => {
    const words = (
        shown: SelectionSnapshot,
        changes: { offersPage?: boolean; table?: object; total?: number; actions?: Partial<Action>[] } = {},
    ) => {
        const { offersPage, table, total = 40 } = changes;
        const actions = (changes.actions ?? []) as Action[];
        const held = selection();
        const records = { data: [{ id: 1 }, { id: 2 }], total } as unknown as Records;
        const own = { ...resource, table: { ...resource.table, ...table } };
        return {
            held,
            ...selectionWords(held, shown, { resource: own, records, actions, offersPage, t, locale: 'en' }),
        };
    };

    it('counts the selection', () => {
        expect(words(chosen()).count).toBe('table.selection.count|2');
        expect(words(every).count).toBe('table.selection.all_matching_except|39|table.records|40|posts');
        expect(words({ ...every, except: [] }).count).toBe('table.selection.all_matching|table.records|40|posts');
    });

    it('offers every matching record over a whole page, where an action may run on that many', () => {
        const page = chosen({ page: 'all' });
        const { selectAll, held } = words(page);
        expect(selectAll!.label).toBe('table.selection.select_all|40');
        selectAll!.onSelect();
        expect(held.selectAll).toHaveBeenCalledOnce();
        expect(words(page, { total: 2 }).selectAll).toBeUndefined();
        expect(words(page, { total: 101 }).selectAll).toBeUndefined();
        expect(words(page, { table: { selectCurrentPageOnly: true } }).selectAll).toBeUndefined();
        expect(words(every).selectAll).toBeUndefined();
    });

    it('offers as many records as an action of the bar takes, and says which of the others take fewer', () => {
        const page = chosen({ page: 'all' });
        const archive = { name: 'archive', label: 'Archive', queued: true };
        expect(words(page, { total: 8000, actions: [archive] }).selectAll!.label).toContain('8000');
        expect(words(page, { total: 100_001, actions: [archive] }).selectAll).toBeUndefined();
        expect(
            words(page, { total: 8000, actions: [{ ...archive, requiresVersion: true }] }).selectAll,
        ).toBeUndefined();

        const all = chosen({ allMatching: true, page: 'all' });
        const state = (action: Partial<Action>, shown = all, total = 8000) =>
            bulkActionState(action as Action, shown, { resource, total, t });
        expect(state(archive)).toEqual({});
        expect(state({ name: 'export' })).toEqual({});
        expect(state({ name: 'publish' })).toEqual({ disabled: true, tooltip: 'table.selection.over_limit|100' });
        expect(state({ name: 'publish' }, all, 100)).toEqual({});
        expect(state({ name: 'publish' }, chosen())).toEqual({});
        expect(state({ ...archive, requiresVersion: true })).toEqual({
            disabled: true,
            tooltip: 'table.selection.rows_only',
        });
    });

    it("offers the page's records where no checkbox selects them", () => {
        expect(words(chosen()).selectAll).toBeUndefined();
        const { selectAll, held } = words(chosen(), { offersPage: true });
        expect(selectAll!.label).toBe('table.selection.select_shown|2');
        selectAll!.onSelect();
        expect(held.togglePage).toHaveBeenCalledWith(true);
    });

    it("holds the bulk actions that the page's records offer, the destructive last", () => {
        const toolbarActions = [
            { name: 'delete', label: 'Delete' },
            { name: 'import', label: 'Import', resourceAction: true },
            { label: 'More', group: [{ name: 'publish', label: 'Publish' }] },
            { name: 'force-delete', label: 'Delete forever' },
        ];
        const own = { ...resource, table: { ...resource.table, toolbarActions } } as unknown as Resource;
        const offered = offeredBulkActions(own, { '1': ['delete', 'publish'] });
        expect(offered.map((action) => action.name)).toEqual(['publish', 'delete']);
    });
});
