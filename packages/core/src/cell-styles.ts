import type { Column, TableLayout } from './contract.gen';
import { ACTIONS, columnClass, EXPAND, PIN_END_OVERLAP, SELECT, verticalClass } from './table-cells';

// What the styles read of a column of the renderer's table.
type PlacedColumn = {
    id: string;
    getSize: () => number;
    getIsPinned: () => false | 'start' | 'end';
    getPinnedIndex: () => number;
    getStart: (position: 'start') => number;
    getAfter: (position: 'end') => number;
};

// What a row's cells read of the table's columns, whose own methods read their place, pin and width out of sight of a
// renderer that compares it. It keeps its identity while the columns stay as they are.
export type CellLayout<TableColumn extends PlacedColumn> = {
    schemaColumns: Map<string, Column>;
    recordTitleColumn: string | undefined;
    // In the order they show.
    columns: TableColumn[];
    columnPinning: { start: string[]; end: string[] };
    columnSizing: TableLayout['columnSizing'];
    startEdge: string | undefined;
    endEdge: string | undefined;
};

type CellStyle = { width?: string; minWidth?: string; insetInlineStart?: string; insetInlineEnd?: string };

// A cell's room at its sides. At the card's edges it is the card's own.
export const CELL =
    'px-(--cell-padding) first:ps-(--select-padding,var(--cell-padding)) has-[[data-cell-description]]:py-2.5';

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

export function cellStyles<TableColumn extends PlacedColumn>({
    schemaColumns,
    columnSizing,
    startEdge,
    endEdge,
}: CellLayout<TableColumn>) {
    // The width the viewer gave a column, or kept as they pinned it, holds whatever its content.
    const fixedWidth = (column: TableColumn) => (columnSizing[column.id] !== undefined ? column.getSize() : undefined);
    const edgeOf = (column: TableColumn) =>
        column.id === startEdge ? 'start' : column.id === endEdge ? 'end' : undefined;
    return {
        fixedWidth,
        cellStyle: (column: TableColumn): CellStyle => {
            const width = fixedWidth(column);
            const own = schemaColumns.get(column.id)?.width;
            return {
                ...(width === undefined
                    ? own && { width: own, minWidth: own }
                    : { width: `${width}px`, minWidth: `${width}px` }),
                ...pinnedInset(column),
            };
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
        pinnedClass: (column: TableColumn, layer: string, surface: string) => {
            if (!column.getIsPinned()) return undefined;
            const edge = edgeOf(column);
            return joined('sticky', layer, surface, edge && PIN_EDGE[edge]);
        },
        cellClass: ({ id }: TableColumn) => {
            if (id === ACTIONS) return joined(CELL, 'w-px text-end whitespace-nowrap');
            if (id === SELECT) return SELECT_CELL;
            if (id === EXPAND) return 'w-10 ps-(--cell-padding) pe-0';
            return joined(CELL, columnClass(schemaColumns.get(id)), verticalClass(schemaColumns.get(id)));
        },
    };
}

function joined(...classes: (string | undefined)[]): string {
    return classes.filter(Boolean).join(' ');
}

// Past the pinned columns before it, by the table's sizes of them until `watchPinnedOffsets` finds another width. The
// selection's is exact, so a list that pins its title after it alone lays out once.
function pinnedInset(column: PlacedColumn): CellStyle {
    const side = column.getIsPinned();
    if (!side) return {};
    const size = side === 'start' ? column.getStart('start') : column.getAfter('end') - PIN_END_OVERLAP;
    const offset = `var(--pin-${side}-${column.getPinnedIndex()}, ${size}px)`;
    return side === 'start' ? { insetInlineStart: offset } : { insetInlineEnd: offset };
}
