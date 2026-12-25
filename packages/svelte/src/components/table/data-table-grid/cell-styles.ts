import type { Column, ResourceRecord, TableLayout } from '@halogenhq/core';
import { ACTIONS, columnClass, EXPAND, PIN_END_OVERLAP, SELECT, verticalClass } from '@halogenhq/core/table';
import type { Column as TanStackColumn } from '@tanstack/svelte-table';
import { CELL } from '@/components/table/data-table-cells';
import { cn } from '@/lib/cn';
import { styleOf } from '@/lib/style';
import type { ListFeatures } from '@/lib/table-features';

export type TableColumn = TanStackColumn<ListFeatures, ResourceRecord, unknown>;

// What a row's cells read of the table's columns. It keeps its identity while the columns stay as they are.
export type CellLayout = {
    schemaColumns: Map<string, Column>;
    recordTitleColumn: string | undefined;
    // In the order they show.
    columns: TableColumn[];
    columnPinning: { start: string[]; end: string[] };
    columnSizing: TableLayout['columnSizing'];
    startEdge: string | undefined;
    endEdge: string | undefined;
};

// A checkbox is smaller than WCAG's 24px target, so its cell keeps that much space clear around it: `SELECT_WIDTH` in
// every density, where the pinned column after it starts.
export const SELECT_CELL = 'w-[2.5rem] min-w-[2.5rem] ps-(--select-padding,var(--cell-padding))';

// The names' surface, a step from the rows'.
export const HEAD_SURFACE = 'bg-card-muted';

// The registry's row fills half of `--muted` on hover, which would let the cells that scroll under a pinned one show
// through. The cell draws the same fill as an image over its own opaque surface.
export const PINNED_CELL =
    'bg-card bg-linear-to-r from-transparent to-transparent group-hover/row:from-muted/50 group-hover/row:to-muted/50 group-has-aria-expanded/row:from-muted/50 group-has-aria-expanded/row:to-muted/50 group-has-[[data-loading]]/row:from-muted/50 group-has-[[data-loading]]/row:to-muted/50 group-data-[state=selected]/row:from-muted group-data-[state=selected]/row:to-muted';

const PIN_EDGE = {
    start: 'after:pointer-events-none after:absolute after:inset-y-0 after:start-full after:w-3 after:border-s after:border-border after:bg-linear-to-r after:from-black/5 after:opacity-0 after:transition-opacity after:duration-100 rtl:after:bg-linear-to-l group-data-[scrolled-start]/table:after:opacity-100',
    end: 'after:pointer-events-none after:absolute after:inset-y-0 after:end-full after:w-3 after:border-e after:border-border after:bg-linear-to-l after:from-black/5 after:opacity-0 after:transition-opacity after:duration-100 rtl:after:bg-linear-to-r group-data-[scrolled-end]/table:after:opacity-100',
};

export function cellStyles({ schemaColumns, columnSizing, startEdge, endEdge }: CellLayout) {
    // The width the viewer gave a column, or kept as they pinned it, holds whatever its content.
    const fixedWidth = (column: TableColumn) => (columnSizing[column.id] !== undefined ? column.getSize() : undefined);
    const edgeOf = (column: TableColumn) =>
        column.id === startEdge ? 'start' : column.id === endEdge ? 'end' : undefined;
    return {
        fixedWidth,
        cellStyle: (column: TableColumn): string => {
            const width = fixedWidth(column);
            const own = schemaColumns.get(column.id)?.width;
            return styleOf({
                ...(width === undefined
                    ? own
                        ? { width: own }
                        : {}
                    : { width: `${width}px`, 'min-width': `${width}px` }),
                ...pinnedInset(column),
            });
        },
        pinnedProps: (column: TableColumn) => {
            const side = column.getIsPinned();
            if (!side) return {};
            return {
                'data-pinned': side,
                'data-pin-index': column.getPinnedIndex(),
                'data-pin-edge': edgeOf(column),
            };
        },
        // A pinned column's cells cover the cells that scroll under them, and its edge draws a hairline and a shadow
        // while some do: a shadow alone barely shows on a dark surface.
        pinnedClassName: (column: TableColumn, layer: string, surface: string) => {
            if (!column.getIsPinned()) return undefined;
            const edge = edgeOf(column);
            return cn('sticky', layer, surface, edge && PIN_EDGE[edge]);
        },
        cellClassName: (column: TableColumn) =>
            column.id === ACTIONS
                ? cn(CELL, 'w-px text-end whitespace-nowrap')
                : column.id === SELECT
                  ? SELECT_CELL
                  : column.id === EXPAND
                    ? 'w-10 ps-(--cell-padding) pe-0'
                    : cn(CELL, columnClass(schemaColumns.get(column.id)), verticalClass(schemaColumns.get(column.id))),
    };
}

// Past the pinned columns before it, by TanStack's sizes of them until `usePinnedOffsets` finds another width. The
// selection's is exact, so a list that pins its title after it alone lays out once.
function pinnedInset(column: TableColumn): Record<string, string> {
    const side = column.getIsPinned();
    if (!side) return {};
    const size = side === 'start' ? column.getStart('start') : column.getAfter('end') - PIN_END_OVERLAP;
    const offset = `var(--pin-${side}-${column.getPinnedIndex()}, ${size}px)`;
    return side === 'start' ? { 'inset-inline-start': offset } : { 'inset-inline-end': offset };
}
