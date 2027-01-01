import { describe, expect, it } from 'vitest';
import type { FusedGroup } from './contract.gen';
import {
    balancedColumns,
    choiceLayout,
    fillingSpans,
    gridColumns,
    gridItem,
    statPlaces,
    tracks,
    rowColumns,
    widgetPlaces,
} from './grid';

describe('statPlaces', () => {
    // How many figures each row holds.
    const rows = (stats: Parameters<typeof statPlaces>[0], size: '2xl' | '4xl' | '7xl') => {
        const { columns, spans } = statPlaces(stats);
        const held: number[] = [];
        let used = columns[size];
        for (const span of spans) {
            const width = Number(span[size]);
            if (used + width > columns[size]) {
                held.push(0);
                used = 0;
            }
            held[held.length - 1]++;
            used += width;
            expect(used).toBeLessThanOrEqual(columns[size]);
        }
        expect(used).toBe(columns[size]);
        return held;
    };
    const figures = (count: number) => Array.from({ length: count }, () => ({}));

    it('fills every row of figures, the fuller rows first', () => {
        expect([1, 2, 3, 4, 5, 6, 7, 8, 9, 10].map((count) => rows(figures(count), '4xl'))).toEqual([
            [1],
            [2],
            [3],
            [4],
            [3, 2],
            [3, 3],
            [4, 3],
            [4, 4],
            [3, 3, 3],
            [4, 3, 3],
        ]);
        expect([4, 5, 7].map((count) => rows(figures(count), '2xl'))).toEqual([
            [2, 2],
            [3, 2],
            [3, 2, 2],
        ]);
    });

    it('fits five figures from 80rem where none is wide', () => {
        expect([5, 10].map((count) => rows(figures(count), '7xl'))).toEqual([[5], [5, 5]]);
        expect(rows([{ isWide: true }, ...figures(4)], '7xl')).toEqual([3, 2]);
    });

    it('gives a wide figure the row of a phone, more room than the others from 42rem and as much from 56rem', () => {
        const { columns, spans } = statPlaces([{ isWide: true }, {}, {}]);
        const at = (size: 'default' | '2xl' | '4xl') => [columns[size], ...spans.map((span) => span[size])];
        expect(at('default')).toEqual([2, 'full', 1, 1]);
        expect(at('2xl')).toEqual([7, 3, 2, 2]);
        expect(at('4xl')).toEqual([3, 1, 1, 1]);
    });

    it('gives a long figure the row of a phone alone', () => {
        const { spans } = statPlaces([{ isLong: true }, { isLong: true }]);
        expect(spans.map((span) => [span.default, span.md])).toEqual([
            ['full', 1],
            ['full', 1],
        ]);
    });

    it('puts every line under its figure where a long figure leaves its own no room', () => {
        const line = { isWide: true, hasLine: true };
        expect(statPlaces([line, line]).isLineUnder).toBe(false);
        expect(statPlaces([line, { ...line, isLong: true }]).isLineUnder).toBe(true);
        expect(statPlaces([line, { isLong: true }]).isLineUnder).toBe(false);
    });
});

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

    it("holds a fitting grid's columns open to their content's longest word", () => {
        expect(tracks(gridColumns({}), true).style).toEqual({
            '--grid-columns': 'repeat(1, minmax(min-content, 1fr))',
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

describe('fillingSpans', () => {
    const two = gridColumns({ default: 1, md: 2 });

    it('spans the row with an item that it would hold alone, at the sizes where it would', () => {
        const [first, second, third] = fillingSpans(two, [{}, {}, {}], 1);
        expect([first.default, first.md, second.md]).toEqual([1, 1, 1]);
        expect([third.default, third.md]).toEqual([1, 'full']);
        expect(fillingSpans(two, [{}], 1)[0].md).toBe('full');
    });

    it('leaves an item room beside a wider one, and fills after an item that the size hides', () => {
        const three = gridColumns({ default: 3 });
        const [wide, narrow] = fillingSpans(three, [{ columnSpan: { default: 2 } }, {}], 1);
        expect([wide.default, narrow.default]).toEqual([2, 1]);
        const [hidden, shown] = fillingSpans(two, [{ visibleFrom: 'lg' }, {}], 1);
        expect([hidden.md, shown.md, shown.lg]).toEqual([1, 'full', 1]);
    });

    it('keeps the spans of items that a start or an order places', () => {
        const [first, second, third] = fillingSpans(two, [{}, {}, { columnOrder: { default: -1 } }], 1);
        expect([first.md, second.md, third.md]).toEqual([1, 1, 1]);
    });
});

describe('widgetPlaces', () => {
    // The widgets' shares of their rows, a row a list.
    const rows = (widgets: Parameters<typeof widgetPlaces>[1], size: 'xl' | '2xl' | '5xl') => {
        const { columns, spans } = widgetPlaces({}, widgets);
        const held: number[][] = [];
        for (const span of spans) {
            const share = Number(span[size]) / columns[size];
            const last = held.at(-1);
            if (!last || last.reduce((sum, each) => sum + each, 0) + share > 1.001) held.push([share]);
            else last.push(share);
        }
        for (const row of held) expect(row.reduce((sum, each) => sum + each, 0)).toBeCloseTo(1);
        return held.map((row) => row.length);
    };
    const widgets = (count: number) => Array.from({ length: count }, () => ({}));

    it('fills every row, the wider widgets first', () => {
        expect([1, 2, 3, 4, 5, 7, 8].map((count) => rows(widgets(count), '5xl'))).toEqual([
            [1],
            [2],
            [3],
            [2, 2],
            [2, 3],
            [2, 2, 3],
            [2, 3, 3],
        ]);
        expect(rows(widgets(5), '2xl')).toEqual([1, 2, 2]);
        expect(rows(widgets(2), 'xl')).toEqual([1, 1]);
    });

    it('gives a widget of every column its row, between rows that fill', () => {
        const full = { columnSpan: { default: 'full' as const } };
        expect(rows([full, ...widgets(4), full, {}], '5xl')).toEqual([1, 2, 2, 1, 1]);
    });

    it('keeps the widths of widgets beside each other in proportion', () => {
        const { columns, spans } = widgetPlaces(undefined, [{ columnSpan: { default: 2 } }, {}, {}]);
        expect([columns['5xl'], ...spans.map((span) => span['5xl'])]).toEqual([3, 2, 1, 3]);
    });

    it('leaves out the widgets that a size hides', () => {
        const { columns, spans } = widgetPlaces({}, [{}, { visibleFrom: '5xl' }, {}]);
        expect([columns['2xl'], spans[0]['2xl'], spans[2]['2xl']]).toEqual([2, 1, 1]);
        expect(columns['5xl']).toBe(3);
    });

    it('keeps the columns that the dashboard sets', () => {
        const { columns, spans } = widgetPlaces({ default: 1, md: 2 }, widgets(3));
        expect([columns.md, columns['7xl'], ...spans.map((span) => span.md)]).toEqual([2, 2, 1, 1, 'full']);
    });
});

describe('balancedColumns', () => {
    const stages = [91, 103, 117, 102];

    it('splits four buttons that one row lacks the room for two and two, not three and one', () => {
        expect(balancedColumns(stages, 8, 351)).toBe(2);
    });

    it('takes the fewest rows whose columns fit, each as wide as its widest button', () => {
        expect(balancedColumns([60, 60, 60, 60, 60, 60], 8, 200)).toBe(3);
        expect(balancedColumns([60, 60, 60, 60, 60, 60], 8, 150)).toBe(2);
        expect(balancedColumns([60, 200, 60, 60], 8, 250)).toBe(1);
    });

    it('has none where not even one button to a row fits', () => {
        expect(balancedColumns(stages, 8, 100)).toBeNull();
    });
});

describe('rowColumns', () => {
    it('keeps a fused group on one row of its widest count, with no container steps', () => {
        const children = ['code', 'city'].map((name) => ({
            component: 'TextInput',
            name,
            label: name,
            required: false,
        }));
        const group = { label: 'Address', columns: { default: 1, md: 2, '2xl': 3 }, children } as FusedGroup;
        expect(rowColumns(group)).toEqual({ default: 3 });
        expect(rowColumns({ ...group, columns: {} })).toEqual({ default: 2 });
    });
});
