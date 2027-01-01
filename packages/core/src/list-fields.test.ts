import { describe, expect, it } from 'vitest';
import type { Repeater } from './contract.gen';
import { columnSize, foldsTogether, listAbilities, blockType, itemsOf } from './list-fields';

describe('columnSize', () => {
    const action = { name: 'copy', label: 'Copy', requiresConfirmation: false };
    const size = (count: number, disabled = false) => {
        const repeater = { extraItemActions: Array.from({ length: count }, () => action) } as unknown as Repeater;
        return columnSize({ label: 'Title' }, repeater, listAbilities({}, disabled, false)).minWidth;
    };

    it("keeps a column's own width as its minimum", () => {
        const column = { label: 'Minutes', width: '8rem' };
        expect(columnSize(column, {} as Repeater, listAbilities({}, false, false))).toEqual({
            width: '8rem',
            minWidth: '8rem',
        });
    });

    it("gives a column's room to the buttons of its row, down to a floor", () => {
        expect(size(0, true)).toBe('calc(var(--spacing) * 48)');
        expect(size(0)).toBe('calc(var(--spacing) * 40)');
        expect(size(1)).toBe('calc(var(--spacing) * 32)');
        expect(size(9)).toBe('calc(var(--spacing) * 24)');
    });
});

it("reads a list field's items, and what each block is", () => {
    const values = { sections: [{ type: 'quote' }, null], title: 'Post' };
    expect(itemsOf({ values }, 'sections')).toBe(values.sections);
    expect([itemsOf({ values }, 'title'), itemsOf({ values }, 'missing')]).toEqual([[], []]);
    expect(values.sections.map(blockType)).toEqual(['quote', '']);
});

describe('foldsTogether', () => {
    it('takes two items or more that each fold', () => {
        expect(foldsTogether({ collapsible: true }, 2)).toBe(true);
        expect(foldsTogether({ collapsible: true }, 1)).toBe(false);
        expect(foldsTogether({}, 2)).toBe(false);
        expect(foldsTogether({ collapsible: true, simple: true }, 2)).toBe(false);
        expect(foldsTogether({ collapsible: true, table: [{}] }, 2)).toBe(false);
    });
});
