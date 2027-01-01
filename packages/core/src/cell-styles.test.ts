import { describe, expect, it } from 'vitest';
import { CELL, cellStyles, SELECT_CELL } from './cell-styles';
import type { Column } from './contract.gen';

type Pin = false | 'start' | 'end';
const column = (id: string, pinned: Pin = false, index = -1) => ({
    id,
    getSize: () => 120,
    getIsPinned: () => pinned,
    getPinnedIndex: () => index,
    getStart: () => 40,
    getAfter: () => 60,
});
const title = { name: 'title', component: 'TextColumn', alignment: 'end', verticalAlignment: 'start' } as Column;
const styles = (columnSizing: Record<string, number> = {}, own?: string) =>
    cellStyles({
        schemaColumns: new Map([['title', { ...title, ...(own && { width: own }) }]]),
        recordTitleColumn: 'title',
        columns: [column('title')],
        columnPinning: { start: [], end: [] },
        columnSizing,
        startEdge: 'title',
        endEdge: 'actions',
    });

describe("a list's cells", () => {
    it("take the viewer's width, or else the column's own", () => {
        expect(styles().cellStyle(column('title'))).toEqual({});
        expect(styles({}, '12rem').cellStyle(column('title'))).toEqual({
            width: '12rem',
            minWidth: '12rem',
        });
        expect(styles({ title: 120 }, '12rem').cellStyle(column('title'))).toEqual({
            width: '120px',
            minWidth: '120px',
        });
        expect(styles({ title: 120 }).fixedWidth(column('title'))).toBe(120);
        expect(styles().fixedWidth(column('title'))).toBeUndefined();
    });

    it('stick past the pinned columns before them, the end one a pixel over the edge', () => {
        expect(styles().cellStyle(column('title', 'start', 1))).toEqual({
            insetInlineStart: 'var(--pin-start-1, 40px)',
        });
        expect(styles().cellStyle(column('actions', 'end', 0))).toEqual({ insetInlineEnd: 'var(--pin-end-0, 59px)' });
    });

    it('name their side, their place and the edge that casts the shadow', () => {
        const { pinnedProps, pinnedClass } = styles();
        expect(pinnedProps(column('title'))).toEqual({});
        expect(pinnedProps(column('title', 'start', 1))).toEqual({
            'data-pinned': 'start',
            'data-pin-index': 1,
            'data-pin-edge': 'start',
        });
        expect(pinnedClass(column('title'), 'z-2', 'bg-card')).toBeUndefined();
        expect(pinnedClass(column('select', 'start', 0), 'z-2', 'bg-card')).toBe('sticky z-2 bg-card');
        expect(pinnedClass(column('title', 'start', 1), 'z-4', '')).toMatch(/^sticky z-4 after:.*after:start-full/);
    });

    it("take a column's alignment, and the list's own columns their widths", () => {
        const { cellClass } = styles();
        expect(cellClass(column('title'))).toMatch(/^px-\(--cell-padding\).*text-end.* align-top$/);
        expect(cellClass(column('select'))).toBe(SELECT_CELL);
        expect(cellClass(column('actions'))).toBe(`${CELL} w-px text-end whitespace-nowrap`);
        expect(cellClass(column('expand'))).toContain('w-10');
    });
});
