import { describe, expect, it } from 'vitest';
import { exceptAfter, isOfferedOnPage, rangeKeys, selectionCount } from './table-selection';

describe('table selection', () => {
    const keys = ['1', '2', '3', '4', '5'];

    it('selects the rows between the last row clicked and the row shift-clicked, either way', () => {
        expect(rangeKeys(keys, '2', '4')).toEqual(['2', '3', '4']);
        expect(rangeKeys(keys, '5', '3')).toEqual(['3', '4', '5']);
        expect(rangeKeys(keys, '3', '3')).toEqual(['3']);
    });

    it('selects the row alone without a row clicked before it, or one that the page no longer shows', () => {
        expect(rangeKeys(keys, null, '4')).toEqual(['4']);
        expect(rangeKeys(keys, '9', '4')).toEqual(['4']);
    });

    it('leaves out of every matching record the rows deselected, and takes back those selected again', () => {
        const selected = { '1': true, '2': false, '3': true };
        expect(exceptAfter([], ['1', '2', '3'], selected)).toEqual(['2']);
        expect(exceptAfter(['2', '9'], ['1', '2', '3'], { ...selected, '2': true })).toEqual(['9']);
    });

    it('counts every matching record but those left out, or the rows selected one by one', () => {
        expect(selectionCount({ all: true, except: ['2', '3'] }, 340, 25)).toBe(338);
        expect(selectionCount({ all: true, except: [] }, null, 25)).toBe(25);
        expect(selectionCount({ keys: ['1', '2'] }, 340, 2)).toBe(2);
    });

    it('offers the built-in restore, delete for good and delete only while a record of the page allows them', () => {
        const kept = { '1': ['delete', 'publish'], '2': ['delete'] };
        expect(isOfferedOnPage('restore', 'restore', kept)).toBe(false);
        expect(isOfferedOnPage('force-delete', 'force-delete', kept)).toBe(false);
        expect(isOfferedOnPage('delete', 'delete', kept)).toBe(true);
        const trashed = { '3': ['restore', 'force-delete'] };
        expect(isOfferedOnPage('delete', 'delete', trashed)).toBe(false);
        expect(isOfferedOnPage('restore', 'restore', { ...kept, ...trashed })).toBe(true);
    });

    it("offers every other action, and every action on a page that lists no record's allowances", () => {
        expect(isOfferedOnPage(undefined, 'publish', { '1': [] })).toBe(true);
        expect(isOfferedOnPage('export', 'export', { '1': [] })).toBe(true);
        expect(isOfferedOnPage('restore', 'restore', {})).toBe(true);
    });
});
