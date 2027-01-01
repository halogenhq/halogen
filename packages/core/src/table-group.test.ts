import { describe, expect, it } from 'vitest';
import type { MessageKey } from './i18n';
import type { RecordGroup, Table } from './contract.gen';
import { groupId, groupParam, groupRows, groupTitle, joinGroups, levelUnder } from './table-group';

const t = (key: MessageKey) => key;

const table = { columns: [], filters: [], recordActions: [] } as unknown as Table;

const group = (key: string | null, start: number, count: number): RecordGroup => ({ key, title: key, start, count });

describe('table groups', () => {
    it('write the group, or an empty one that turns a default group off', () => {
        expect(groupParam(table, { name: 'stage', descending: true })).toBe('-stage');
        expect(groupParam(table, null)).toBeUndefined();
        const grouped = { ...table, defaultGroup: { column: 'created_at', descending: true } };
        expect(groupParam(grouped, null)).toBe('');
        expect(groupParam(grouped, { name: 'created_at', descending: false })).toBe('created_at');
    });

    it("run a page's rows under the groups that the server marks", () => {
        const rows = ['a', 'b', 'c', 'd', 'e'];
        expect(groupRows(rows, [group('draft', 2, 3), group('pitch', 0, 2)])).toEqual([
            { group: group('pitch', 0, 2), rows: ['a', 'b'] },
            { group: group('draft', 2, 3), rows: ['c', 'd', 'e'] },
        ]);
    });

    it('run the rows that no group covers under none', () => {
        const rows = ['a', 'b', 'c', 'd'];
        expect(groupRows(rows, null)).toEqual([{ group: null, rows }]);
        expect(groupRows([], [])).toEqual([]);
        expect(groupRows(rows, [group('draft', 1, 2)])).toEqual([
            { group: null, rows: ['a'] },
            { group: group('draft', 1, 2), rows: ['b', 'c'] },
            { group: null, rows: ['d'] },
        ]);
    });

    it('tell the records without a value apart from a group of the text "null"', () => {
        expect(groupId(group(null, 0, 1))).not.toBe(groupId(group('null', 0, 1)));
    });

    it('title a group by its value, a day in the locale, or the word for none', () => {
        expect(groupTitle({ ...group('ready', 0, 1), title: 'Ready' }, undefined, t, 'en')).toBe('Ready');
        expect(groupTitle(group(null, 0, 1), undefined, t, 'en')).toBe('table.group.blank');
        const day = { name: 'created_at', label: 'Received', date: true };
        const title = groupTitle(group('2026-03-04', 0, 1), day, t, 'vi');
        expect(title).toBe(new Date('2026-03-04').toLocaleString('vi', { dateStyle: 'full', timeZone: 'UTC' }));
    });

    it('join the groups of pages that scroll one after another, which keep their summaries', () => {
        const day = (key: string, start: number, count: number) => ({
            ...group(key, start, count),
            summaries: { fee: { sum: 300 } },
        });
        expect(
            joinGroups([day('2026-12-07', 0, 2), day('2026-12-06', 2, 8), day('2026-12-06', 0, 3), group('x', 3, 1)]),
        ).toEqual([day('2026-12-07', 0, 2), day('2026-12-06', 2, 11), group('x', 13, 1)]);
        expect(joinGroups(null)).toBeNull();
    });
});

it("puts a group's heading a level under the list's, down to the last", () => {
    expect([levelUnder('h2'), levelUnder('h5'), levelUnder('h6')]).toEqual(['h3', 'h6', 'h6']);
});
