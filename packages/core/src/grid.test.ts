import { describe, expect, it } from 'vitest';
import { choiceLayout, gridColumns, gridItem, tracks } from './grid';

describe('a responsive grid', () => {
    it('takes each size’s columns from the size below it, from one', () => {
        expect(gridColumns({ md: 2, xl: 3 })).toEqual({
            default: 1,
            xs: 1,
            sm: 1,
            md: 2,
            lg: 2,
            xl: 3,
            '2xl': 3,
            '3xl': 3,
            '4xl': 3,
            '5xl': 3,
            '6xl': 3,
            '7xl': 3,
        });
    });

    it('floors its columns and keeps one at least', () => {
        const columns = gridColumns({ default: 0, sm: 2.7 });
        expect([columns.default, columns.sm, columns['7xl']]).toEqual([1, 2, 2]);
    });

    it('gives a class and a property to the sizes whose columns change', () => {
        expect(tracks(gridColumns({ md: 2 }))).toEqual({
            className: 'grid-cols-(--grid-columns) @md:grid-cols-(--grid-columns-md)',
            style: { '--grid-columns': 'repeat(1, minmax(0, 1fr))', '--grid-columns-md': 'repeat(2, minmax(0, 1fr))' },
        });
    });

    it('flows a choice down its columns in the column direction', () => {
        expect(choiceLayout(gridColumns({ sm: 2 }), 'column')).toEqual({
            className:
                'block gap-5 *:mb-3 *:break-inside-avoid columns-(--choice-columns) @sm:columns-(--choice-columns-sm)',
            style: { '--choice-columns': '1', '--choice-columns-sm': '2' },
        });
    });
});

describe('a grid’s item', () => {
    const columns = gridColumns({ default: 2, lg: 4 });

    it('spans no more columns than the grid has, and every column as one class', () => {
        expect(gridItem(columns, { columnSpan: { default: 3 } }, 1)).toEqual({
            className: 'col-(--grid-column) @lg:col-(--grid-column-lg)',
            style: { '--grid-column': '1 / -1', '--grid-column-lg': 'span 3 / span 3' },
        });
        expect(gridItem(columns, {}, 'full')).toEqual({
            className: 'col-(--grid-column)',
            style: { '--grid-column': '1 / -1' },
        });
    });

    it('starts no later than the grid’s last column', () => {
        expect(gridItem(columns, { columnStart: { default: 9 }, columnSpan: { default: 2 } }, 1)).toEqual({
            className: 'col-(--grid-column) @lg:col-(--grid-column-lg)',
            style: { '--grid-column': '2 / span 1', '--grid-column-lg': '4 / span 1' },
        });
    });

    it('takes an order only with its own', () => {
        expect(gridItem(columns, { columnOrder: { lg: 2 } }, 1)).toEqual({
            className: 'col-(--grid-column) order-(--grid-order) @lg:order-(--grid-order-lg)',
            style: { '--grid-column': 'span 1 / span 1', '--grid-order': '0', '--grid-order-lg': '2' },
        });
        expect(gridItem(columns, { columnOrder: {} }, 1).className).toBe('col-(--grid-column)');
    });
});
