import type {
    Alignment,
    Column,
    ColumnGroup,
    ColumnSummaries,
    ContainerSize,
    RecordGroup,
    Resource,
    ResourceRecord,
    TableLayout,
    TableSummaries,
    VerticalAlignment,
} from '@halogenhq/core';
import { groupId, type GroupedRows } from '@halogenhq/core/table';
import type { Column as TanStackColumn, ReactTable, Row } from '@tanstack/react-table';
import { cn } from 'cn';
import {
    Fragment,
    lazy,
    type CSSProperties,
    type MouseEvent as ReactMouseEvent,
    type ReactNode,
    type RefObject,
} from 'react';
import { Suspense } from '@/components/suspense';
import {
    ACTIONS,
    EXPAND,
    Fixed,
    RowsContext,
    SELECT,
    SortIcon,
    type RowsContextValue,
} from '@/components/data-table-cells';
import { Button } from '@/components/ui/button';
import { Skeleton } from '@/components/ui/skeleton';
import { RecordRow, RecordRows } from '@/components/data-table-row';
import { Table, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { useTranslator } from '@/lib/i18n';
import type { ListFeatures } from '@/lib/table-features';

const HeaderTooltip = lazy(() =>
    import('@/components/data-table-header-tooltip').then((module) => ({
        default: module.DataTableHeaderTooltip,
    })),
);
// A grouped list's group rows load with the first list that has groups.
const DataTableGroupRow = lazy(() =>
    import('@/components/data-table-group-row').then((module) => ({
        default: module.DataTableGroupRow,
    })),
);
// The rows of summaries load with the first list whose columns summarize their values.
const DataTableSummary = lazy(() =>
    import('@/components/data-table-summary').then((module) => ({
        default: module.DataTableSummary,
    })),
);
const DataTableSummaryRow = lazy(() =>
    import('@/components/data-table-summary').then((module) => ({
        default: module.DataTableSummaryRow,
    })),
);

/** The rows a list that is loading its first records shows. */
export const SKELETON_ROWS = 5;

/**
 * The selection column's cells, `SELECT_WIDTH` wide at least, which a squeezed table keeps. A checkbox is smaller than
 * WCAG's 24px target, so the cell keeps that much space clear around it, up to the next cell, whose sort button reaches
 * into the cell's own padding and where a click on a row follows its link.
 */
const SELECT_CELL = 'w-10 min-w-10';

const ALIGNMENTS: Record<Alignment, string> = {
    start: 'text-start',
    center: 'text-center',
    end: 'text-end',
};

const VERTICAL_ALIGNMENTS: Record<VerticalAlignment, string> = {
    start: 'align-top',
    center: 'align-middle',
    end: 'align-bottom',
};

/** The cells of a table with borders between its columns. */
const COLUMN_BORDERS = '[&_td:not(:last-child)]:border-e [&_th:not(:last-child)]:border-e';

/** A column shown from a container size up is hidden in a narrower table. */
const VISIBLE_FROM: Record<ContainerSize, string> = {
    xs: 'hidden @xs:table-cell',
    sm: 'hidden @sm:table-cell',
    md: 'hidden @md:table-cell',
    lg: 'hidden @lg:table-cell',
    xl: 'hidden @xl:table-cell',
    '2xl': 'hidden @2xl:table-cell',
    '3xl': 'hidden @3xl:table-cell',
    '4xl': 'hidden @4xl:table-cell',
    '5xl': 'hidden @5xl:table-cell',
    '6xl': 'hidden @6xl:table-cell',
    '7xl': 'hidden @7xl:table-cell',
};

/** A grouped page's rows, as `groupRows` runs them under their groups. */
type Runs = GroupedRows<Row<ListFeatures, ResourceRecord>>[];

type Props = {
    table: ReactTable<ListFeatures, ResourceRecord>;
    resource: Resource;
    /** The viewer's layout of the table. */
    layout: TableLayout;
    /** The table's schema columns, by name. */
    schemaColumns: Map<string, Column>;
    runs: Runs;
    /**
     * Whether the records are sorted by more than one level whose first shows with its sort button, so that the headers
     * show each level's place in the sort from 1.
     */
    multiSort: boolean;
    loading: boolean;
    /** The box around the table, which shows its density and the shadows of its columns that scroll. */
    frame: RefObject<HTMLDivElement | null>;
    head: RefObject<HTMLTableSectionElement | null>;
    tableRef: (table: HTMLTableElement | null) => void;
    rowsContext: RowsContextValue;
    /** Selects the row of a record, or deselects it, from the keyboard. */
    onRowToggle: (key: string) => void;
    /** The place of each shown row among them, by row id, which the keyboard moves along. */
    rowIndexes: Map<string, number>;
    /** The props of a group's row: its title, and whether it collapses its records. */
    groupProps: (group: RecordGroup) => {
        title: string;
        collapsible: boolean;
        collapsed: boolean;
        onToggle: () => void;
    };
    /** Whether the rows of `group` hide under its collapsed row. */
    isCollapsed: (group: RecordGroup | null) => boolean;
    /** What the table shows without records. */
    empty: ReactNode;
    /** The summaries of the columns that summarize their values, which the table's footer shows. */
    summaries?: TableSummaries | null;
};

/**
 * A list's records as the rows of a table, under its header of sortable columns and their groups' headings, with the
 * columns that the viewer pins in view as the others scroll sideways, and the header in view as the page scrolls.
 */
export function DataTableGrid({
    table,
    resource,
    layout,
    schemaColumns,
    runs,
    multiSort,
    loading,
    frame,
    head,
    tableRef,
    rowsContext,
    onRowToggle,
    rowIndexes,
    groupProps,
    isCollapsed,
    empty,
    summaries,
}: Props) {
    const t = useTranslator();
    const heading = resource.table.heading;
    const visibleColumns = table.getVisibleLeafColumns().length;
    /** The width that a column keeps whatever its content: the one the viewer gave it, or kept as they pinned it. */
    const fixedWidth = (column: TableColumn) =>
        layout.columnSizing[column.id] !== undefined ? column.getSize() : undefined;
    const cellStyle = (column: TableColumn): CSSProperties | undefined => {
        const width = fixedWidth(column);
        const own = schemaColumns.get(column.id)?.width;
        return {
            ...(width === undefined ? (own ? { width: own } : {}) : { width, minWidth: width }),
            ...pinnedInset(column),
        };
    };
    const startEdge = table.getStartVisibleLeafColumns().at(-1)?.id;
    const endEdge = table.getEndVisibleLeafColumns()[0]?.id;
    /** The attributes of a pinned column's cells, which mark it and its side, and the edge of the pinned ones. */
    const pinnedProps = (column: TableColumn) => {
        const side = column.getIsPinned();
        if (!side) return {};
        const edge = column.id === startEdge ? 'start' : column.id === endEdge ? 'end' : undefined;
        return {
            'data-pinned': side,
            'data-pin-index': column.getPinnedIndex(),
            'data-pin-edge': edge,
        };
    };
    /**
     * A pinned column's cells stay in view as the rest scroll under them, on a surface of their own, and the last of
     * those at the start, or the first of those at the end, casts a shadow over them while there are some.
     */
    const pinnedClassName = (column: TableColumn, layer: string, surface: string) => {
        const side = column.getIsPinned();
        if (!side) return undefined;
        const edge = column.id === startEdge ? 'start' : column.id === endEdge ? 'end' : undefined;
        return cn('sticky', layer, surface, edge && PIN_EDGE[edge]);
    };
    const cellClassName = (column: TableColumn) =>
        column.id === ACTIONS
            ? 'w-px text-end whitespace-nowrap'
            : column.id === SELECT
              ? SELECT_CELL
              : column.id === EXPAND
                ? 'w-10 pe-0'
                : cn(columnClassName(schemaColumns.get(column.id)), verticalAlignment(schemaColumns.get(column.id)));

    // A row of summaries keeps each column's alignment and pinned place, on the footer's surface.
    const summaryCells = table.getVisibleLeafColumns().map((column) => ({
        id: column.id,
        props: {
            ...pinnedProps(column),
            className: cn(cellClassName(column), pinnedClassName(column, 'z-1', 'bg-muted')),
            style: cellStyle(column),
        },
    }));
    const groupSummaries = (group: RecordGroup | null) =>
        group?.summaries && Object.keys(group.summaries).length > 0 && !isCollapsed(group) ? (
            <Suspense>
                <DataTableSummaryRow
                    cells={summaryCells}
                    schemaColumns={schemaColumns}
                    heading={groupProps(group).title}
                    values={group.summaries as ColumnSummaries}
                />
            </Suspense>
        ) : null;

    // The heading over each group of columns, which spans its columns that show side by side, and a cell over each
    // column outside a group, which keeps its place among the pinned ones.
    const columnGroups = new Map(
        (resource.table.columnGroups ?? []).flatMap((group) => group.columns.map((name) => [name, group] as const)),
    );
    const groupSpans: GroupSpan[] = [];
    if (columnGroups.size > 0) {
        for (const { column } of table.getHeaderGroups()[0]?.headers ?? []) {
            const group = columnGroups.get(column.id);
            const last = groupSpans.at(-1);
            if (group && last?.group === group) last.columns += 1;
            else groupSpans.push({ id: column.id, group, column, columns: 1 });
        }
    }

    return (
        /*
         * Its own stacking context, which keeps the pinned cells and the header under the page's top bar,
         * and the container whose size shows the columns that show from one.
         */
        <div
            ref={frame}
            data-halogen-density={layout.density}
            className="group/table @container relative isolate overflow-hidden rounded-lg border"
        >
            {!startEdge && <ScrollShadow side="start" />}
            {!endEdge && <ScrollShadow side="end" />}
            <Table ref={tableRef} aria-busy={loading} className={cn(resource.table.columnBorders && COLUMN_BORDERS)}>
                {/* Named for assistive technology, and where the focus lands when no row is left to take it. */}
                <caption tabIndex={-1} className="sr-only">
                    {heading ?? resource.navigationLabel}
                </caption>
                <TableHeader ref={head} data-halogen-table-header="" className="relative z-2 bg-muted">
                    {groupSpans.length > 0 && (
                        <TableRow className="hover:bg-transparent">
                            {groupSpans.map((span) =>
                                span.group ? (
                                    <TableHead
                                        key={span.id}
                                        colSpan={span.columns}
                                        scope="colgroup"
                                        className={cn(
                                            'border-b',
                                            ALIGNMENTS[span.group.alignment ?? 'center'],
                                            span.group.wrapHeader && 'whitespace-normal',
                                        )}
                                    >
                                        {span.group.label}
                                    </TableHead>
                                ) : (
                                    <td
                                        key={span.id}
                                        aria-hidden
                                        {...pinnedProps(span.column)}
                                        className={pinnedClassName(span.column, 'z-1', 'bg-muted')}
                                        style={pinnedInset(span.column)}
                                    />
                                ),
                            )}
                        </TableRow>
                    )}
                    {table.getHeaderGroups().map((group) => (
                        <TableRow key={group.id}>
                            {group.headers.map((header) => {
                                const column = schemaColumns.get(header.column.id);
                                const content = header.isPlaceholder ? null : header.column.getCanSort() ? (
                                    <Button
                                        variant="ghost"
                                        size="sm"
                                        // The button's padding is the cell's, and its margin takes it back, so its
                                        // label lines up with the cells below and the button keeps to its own cell.
                                        className={cn('px-2 text-sm', column?.alignment === 'end' ? '-me-2' : '-ms-2')}
                                        onClick={header.column.getToggleSortingHandler()}
                                    >
                                        <table.FlexRender header={header} />
                                        <SortIcon direction={header.column.getIsSorted()} />
                                        {/*
                                         * Each level's place in the sort, for the eye: ARIA gives `aria-sort` to one
                                         * header at a time, the first level's.
                                         */}
                                        {multiSort && header.column.getIsSorted() && (
                                            <span
                                                aria-hidden="true"
                                                className="text-xs text-muted-foreground tabular-nums"
                                            >
                                                {header.column.getSortIndex() + 1}
                                            </span>
                                        )}
                                    </Button>
                                ) : (
                                    <table.FlexRender header={header} />
                                );
                                return (
                                    <TableHead
                                        key={header.id}
                                        data-column={column ? header.column.id : undefined}
                                        {...pinnedProps(header.column)}
                                        className={cn(
                                            header.column.id === SELECT ? SELECT_CELL : columnClassName(column),
                                            column?.wrapHeader && 'whitespace-normal',
                                            pinnedClassName(header.column, 'z-1', 'bg-muted'),
                                        )}
                                        style={cellStyle(header.column)}
                                        aria-sort={
                                            header.column.getCanSort()
                                                ? ariaSort(
                                                      header.column.getSortIndex() === 0 && header.column.getIsSorted(),
                                                  )
                                                : undefined
                                        }
                                    >
                                        <Fixed width={column && fixedWidth(header.column)}>
                                            {content}
                                            {column?.headerTooltip && (
                                                <Suspense>
                                                    <HeaderTooltip text={column.headerTooltip} />
                                                </Suspense>
                                            )}
                                        </Fixed>
                                    </TableHead>
                                );
                            })}
                        </TableRow>
                    ))}
                </TableHeader>
                {/* While a visit loads the next records, the rows stay, dimmed, rather than jump to placeholders. */}
                <RecordRows
                    className={cn(loading && 'opacity-60 transition-opacity duration-(--duration-fast)')}
                    onRowToggle={onRowToggle}
                >
                    <RowsContext value={rowsContext}>
                        {table.getRowModel().rows.length ? (
                            runs.map((run, runIndex) => (
                                <Fragment key={run.group ? groupId(run.group) : `rows-${runIndex}`}>
                                    {run.group && (
                                        <Suspense
                                            fallback={
                                                <TableRow className="hover:bg-transparent">
                                                    <TableCell colSpan={visibleColumns} className="h-10 bg-inset">
                                                        {groupProps(run.group).title}
                                                    </TableCell>
                                                </TableRow>
                                            }
                                        >
                                            <DataTableGroupRow columns={visibleColumns} {...groupProps(run.group)} />
                                        </Suspense>
                                    )}
                                    {!isCollapsed(run.group) &&
                                        run.rows.map((row) => {
                                            const index = rowIndexes.get(row.id) ?? 0;
                                            const tint = rowsContext.tint(row.original, index);
                                            const shown = rowsContext.expansion(row.original, row.id);
                                            const click = (event: ReactMouseEvent<HTMLElement>) =>
                                                rowsContext.click(event, row.original, () => row.toggleSelected());
                                            return (
                                                <Fragment key={row.id}>
                                                    {/*
                                                     * The row whose link was followed shows as chosen while its
                                                     * page loads. The row takes the focus, which the arrow keys move
                                                     * along the rows.
                                                     */}
                                                    <RecordRow
                                                        value={row.id}
                                                        index={index}
                                                        data-record-row=""
                                                        data-state={row.getIsSelected() ? 'selected' : undefined}
                                                        data-halogen-table-row=""
                                                        data-halogen-state={
                                                            row.getIsSelected() ? 'selected' : 'unselected'
                                                        }
                                                        aria-selected={
                                                            row.getCanSelect() ? row.getIsSelected() : undefined
                                                        }
                                                        onMouseDown={click}
                                                        onMouseUp={click}
                                                        onClick={click}
                                                        // At least the density's row height.
                                                        className={cn(
                                                            'group/row h-row has-[[data-row-link]]:cursor-pointer',
                                                            ROW_STATES,
                                                            tint,
                                                            rowsContext.clicks(row.original, row.getCanSelect()) &&
                                                                'cursor-pointer',
                                                        )}
                                                    >
                                                        {row.getVisibleCells().map((cell) => (
                                                            <TableCell
                                                                key={cell.id}
                                                                data-column={
                                                                    schemaColumns.has(cell.column.id)
                                                                        ? cell.column.id
                                                                        : undefined
                                                                }
                                                                data-halogen-table-cell={
                                                                    schemaColumns.has(cell.column.id)
                                                                        ? cell.column.id
                                                                        : ''
                                                                }
                                                                {...pinnedProps(cell.column)}
                                                                className={cn(
                                                                    cellClassName(cell.column),
                                                                    pinnedClassName(
                                                                        cell.column,
                                                                        'z-1',
                                                                        cn(PINNED_CELL, tint),
                                                                    ),
                                                                )}
                                                                style={cellStyle(cell.column)}
                                                            >
                                                                <Fixed
                                                                    width={
                                                                        schemaColumns.has(cell.column.id)
                                                                            ? fixedWidth(cell.column)
                                                                            : undefined
                                                                    }
                                                                >
                                                                    <table.FlexRender cell={cell} />
                                                                </Fixed>
                                                            </TableCell>
                                                        ))}
                                                    </RecordRow>
                                                    {shown && (
                                                        <TableRow className="hover:bg-transparent">
                                                            <TableCell colSpan={visibleColumns} className="p-0">
                                                                {shown}
                                                            </TableCell>
                                                        </TableRow>
                                                    )}
                                                </Fragment>
                                            );
                                        })}
                                    {groupSummaries(run.group)}
                                </Fragment>
                            ))
                        ) : loading ? (
                            <SkeletonRows
                                rows={SKELETON_ROWS}
                                columns={visibleColumns}
                                label={t('table.loading', {
                                    label: resource.pluralModelLabel,
                                })}
                            />
                        ) : (
                            <TableRow className="hover:bg-transparent">
                                <TableCell colSpan={visibleColumns} className="whitespace-normal">
                                    {empty}
                                </TableCell>
                            </TableRow>
                        )}
                    </RowsContext>
                </RecordRows>
                {summaries && table.getRowModel().rows.length > 0 && (
                    <Suspense>
                        <DataTableSummary
                            cells={summaryCells}
                            schemaColumns={schemaColumns}
                            summaries={summaries}
                            label={resource.pluralModelLabel}
                        />
                    </Suspense>
                )}
            </Table>
        </div>
    );
}

/** A heading over a group of columns, or the cell over a column outside a group, in the header's first row. */
type GroupSpan = {
    id: string;
    group: ColumnGroup | undefined;
    column: TableColumn;
    columns: number;
};

/** A column of the table, with its features. */
type TableColumn = TanStackColumn<ListFeatures, ResourceRecord, unknown>;

/**
 * A body row's surface in each of its states, opaque, which replaces the registry row's translucent hover and its grey
 * selection, so that the pinned cells can take it. The pointer's row is a step past a striped row's inset.
 */
const ROW_STATES =
    'hover:bg-(--row-hover) has-aria-expanded:bg-inset data-[state=selected]:bg-primary-subtle has-[[data-loading]]:bg-primary-subtle';

/**
 * The surface of a pinned body cell, which covers the cells that scroll under it: the page's, or its row's own while
 * the row is in one of `ROW_STATES`, so the whole row shows one state.
 */
const PINNED_CELL =
    'bg-background group-hover/row:bg-inherit group-has-aria-expanded/row:bg-inherit group-data-[state=selected]/row:bg-inherit group-has-[[data-loading]]/row:bg-inherit';

/**
 * The shadow that the edge of the pinned columns casts on the side the others scroll under, while some are there: a
 * gradient beyond the cell, which follows the reading direction.
 */
const PIN_EDGE = {
    start: 'after:pointer-events-none after:absolute after:inset-y-0 after:start-full after:w-3 after:bg-linear-to-r after:from-overlay/25 after:opacity-0 after:transition-opacity after:duration-(--duration-fast) rtl:after:bg-linear-to-l group-data-[scrolled-start]/table:after:opacity-100',
    end: 'after:pointer-events-none after:absolute after:inset-y-0 after:end-full after:w-3 after:bg-linear-to-l after:from-overlay/25 after:opacity-0 after:transition-opacity after:duration-(--duration-fast) rtl:after:bg-linear-to-r group-data-[scrolled-end]/table:after:opacity-100',
};

/**
 * The shadow at a side of a table that has no pinned columns there, while columns are scrolled out of view past it.
 */
function ScrollShadow({ side }: { side: 'start' | 'end' }) {
    return (
        <div
            aria-hidden
            className={cn(
                'pointer-events-none absolute inset-y-0 z-3 w-3 opacity-0 transition-opacity duration-(--duration-fast)',
                side === 'start'
                    ? 'start-0 bg-linear-to-r from-overlay/25 rtl:bg-linear-to-l group-data-[scrolled-start]/table:opacity-100'
                    : 'end-0 bg-linear-to-l from-overlay/25 rtl:bg-linear-to-r group-data-[scrolled-end]/table:opacity-100',
            )}
        />
    );
}

/** Where a pinned column's cells stick: past the pinned columns before them, which `usePinnedOffsets` measures. */
function pinnedInset(column: TableColumn): CSSProperties {
    const side = column.getIsPinned();
    if (!side) return {};
    const offset = `var(--pin-${side}-${column.getPinnedIndex()}, 0px)`;
    return side === 'start' ? { insetInlineStart: offset } : { insetInlineEnd: offset };
}

/** Rows of placeholders in the place of the records, while a visit loads the list's next ones. */
function SkeletonRows({ rows, columns, label }: { rows: number; columns: number; label: string }) {
    return Array.from({ length: rows }, (_, row) => (
        <TableRow key={row} aria-hidden={row > 0 ? true : undefined} className="hover:bg-transparent">
            {Array.from({ length: columns }, (_, column) => (
                <TableCell key={column}>
                    <Skeleton className="h-4 w-full max-w-48" />
                    {row === 0 && column === 0 && <span className="sr-only">{label}</span>}
                </TableCell>
            ))}
        </TableRow>
    ));
}

/**
 * The classes of a column's header and cells: its alignment, from which container size it shows, and the width that a
 * column that grows takes from the others.
 */
function columnClassName(column: Column | undefined) {
    if (!column) return undefined;
    return cn(
        column.alignment && ALIGNMENTS[column.alignment],
        column.visibleFrom && VISIBLE_FROM[column.visibleFrom],
        column.grow && 'w-full',
    );
}

/** Where a column's cells hold their content when it takes fewer lines than its row. */
function verticalAlignment(column: Column | undefined) {
    return column?.verticalAlignment ? VERTICAL_ALIGNMENTS[column.verticalAlignment] : undefined;
}

function ariaSort(direction: false | 'asc' | 'desc') {
    if (direction === 'asc') return 'ascending';
    if (direction === 'desc') return 'descending';
    return 'none';
}
