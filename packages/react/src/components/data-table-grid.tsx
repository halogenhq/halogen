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
import {
    Fragment,
    lazy,
    useId,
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
import { DataTableReorder, ReorderHead } from '@/components/data-table-reorder';
import { RecordRow, RecordRows } from '@/components/data-table-row';
import { SortableInstructions } from '@/components/fields/sortable';
import { Button } from '@/components/ui/button';
import { Skeleton } from '@/components/ui/skeleton';
import { Table, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { cn } from '@/lib/cn';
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

export const SKELETON_ROWS = 5;

// A checkbox is smaller than WCAG's 24px target, so its cell keeps that much space clear around it.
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

const COLUMN_BORDERS = '[&_td:not(:last-child)]:border-e [&_th:not(:last-child)]:border-e';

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

type Runs = GroupedRows<Row<ListFeatures, ResourceRecord>>[];

type Props = {
    table: ReactTable<ListFeatures, ResourceRecord>;
    resource: Resource;
    layout: TableLayout;
    schemaColumns: Map<string, Column>;
    runs: Runs;
    // The headers number each level of a sort by more than one, whose first shows with its sort button.
    multiSort: boolean;
    loading: boolean;
    // Carries the density and the shadows of the columns that scroll.
    frame: RefObject<HTMLDivElement | null>;
    head: RefObject<HTMLTableSectionElement | null>;
    tableRef: (table: HTMLTableElement | null) => void;
    rowsContext: RowsContextValue;
    onRowToggle: (key: string) => void;
    // The place of each shown row by row id, which the keyboard moves along.
    rowIndexes: Map<string, number>;
    groupProps: (group: RecordGroup) => {
        title: string;
        collapsible: boolean;
        collapsed: boolean;
        onToggle: () => void;
    };
    isCollapsed: (group: RecordGroup | null) => boolean;
    empty: ReactNode;
    summaries?: TableSummaries | null;
    // Where the rows send their order as they move: `{panel}/{resource}`.
    reordering?: { base: string };
};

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
    reordering,
}: Props) {
    const t = useTranslator();
    const instructions = useId();
    const heading = resource.table.heading;
    const visibleColumns = table.getVisibleLeafColumns().length;
    // The width the viewer gave a column, or kept as they pinned it, holds whatever its content.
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
    // A pinned column's cells cover the cells that scroll under them, and its edge draws a hairline and a shadow while
    // some do: a shadow alone barely shows on a dark card.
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
            className: cn(cellClassName(column), pinnedClassName(column, 'z-1', 'bg-card')),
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

    const rowCells = (row: Row<ListFeatures, ResourceRecord>, tint: string | undefined) =>
        row.getVisibleCells().map((cell) => (
            <TableCell
                key={cell.id}
                data-column={schemaColumns.has(cell.column.id) ? cell.column.id : undefined}
                data-halogen-table-cell={schemaColumns.has(cell.column.id) ? cell.column.id : ''}
                {...pinnedProps(cell.column)}
                className={cn(cellClassName(cell.column), pinnedClassName(cell.column, 'z-1', cn(PINNED_CELL, tint)))}
                style={cellStyle(cell.column)}
            >
                <Fixed width={schemaColumns.has(cell.column.id) ? fixedWidth(cell.column) : undefined}>
                    <table.FlexRender cell={cell} />
                </Fixed>
            </TableCell>
        ));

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
        // Its own stacking context keeps the pinned cells and the header under the page's top bar.
        <div
            ref={frame}
            data-halogen-density={layout.density}
            className="group/table @container relative isolate overflow-hidden rounded-xl border bg-card"
        >
            {!startEdge && <ScrollShadow side="start" />}
            {!endEdge && <ScrollShadow side="end" />}
            <Table ref={tableRef} aria-busy={loading} className={cn(resource.table.columnBorders && COLUMN_BORDERS)}>
                {/* Named for assistive technology, and where the focus lands when no row is left to take it. */}
                <caption tabIndex={-1} className="sr-only">
                    {heading ?? resource.navigationLabel}
                </caption>
                <TableHeader ref={head} data-halogen-table-header="" className="relative z-2 bg-card">
                    {groupSpans.length > 0 && (
                        <TableRow className="hover:bg-transparent">
                            {reordering && <td aria-hidden />}
                            {groupSpans.map((span) =>
                                span.group ? (
                                    <TableHead
                                        key={span.id}
                                        colSpan={span.columns}
                                        scope="colgroup"
                                        className={cn(
                                            'border-b text-muted-foreground',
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
                                        className={pinnedClassName(span.column, 'z-1', 'bg-card')}
                                        style={pinnedInset(span.column)}
                                    />
                                ),
                            )}
                        </TableRow>
                    )}
                    {table.getHeaderGroups().map((group) => (
                        <TableRow key={group.id} className="hover:bg-transparent">
                            {reordering && <ReorderHead />}
                            {group.headers.map((header) => {
                                const column = schemaColumns.get(header.column.id);
                                const content = header.isPlaceholder ? null : header.column.getCanSort() ? (
                                    <Button
                                        variant="ghost"
                                        size="sm"
                                        // The button's padding is the cell's, and its margin takes it back, so its
                                        // label lines up with the cells below and the button keeps to its own cell.
                                        className={cn(
                                            'px-2 text-sm',
                                            column?.alignment === 'end' ? '-me-2' : '-ms-2',
                                            header.column.getIsSorted() && 'text-foreground',
                                        )}
                                        onClick={header.column.getToggleSortingHandler()}
                                    >
                                        <table.FlexRender header={header} />
                                        <SortIcon direction={header.column.getIsSorted()} />
                                        {/* For the eye: ARIA gives `aria-sort` to the first level's header alone. */}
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
                                            'text-muted-foreground',
                                            header.column.id === SELECT ? SELECT_CELL : columnClassName(column),
                                            column?.wrapHeader && 'whitespace-normal',
                                            pinnedClassName(header.column, 'z-1', 'bg-card'),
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
                {reordering ? (
                    <RowsContext value={rowsContext}>
                        <DataTableReorder
                            resource={resource}
                            base={reordering.base}
                            rows={table.getRowModel().rows}
                            cells={(row) => rowCells(row, rowsContext.tint(row.original, rowIndexes.get(row.id) ?? 0))}
                            instructions={instructions}
                            className={cn(loading && 'opacity-60 transition-opacity duration-(--duration-fast)')}
                        />
                    </RowsContext>
                ) : (
                    // While a visit loads the next records, the rows stay, dimmed, rather than jump to placeholders.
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
                                                <DataTableGroupRow
                                                    columns={visibleColumns}
                                                    {...groupProps(run.group)}
                                                />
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
                                                            {rowCells(row, tint)}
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
                )}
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
            {reordering && <SortableInstructions id={instructions} />}
        </div>
    );
}

type GroupSpan = {
    id: string;
    group: ColumnGroup | undefined;
    column: TableColumn;
    columns: number;
};

type TableColumn = TanStackColumn<ListFeatures, ResourceRecord, unknown>;

// Opaque, over the registry row's translucent hover and grey selection, so that the pinned cells can take it.
const ROW_STATES =
    'hover:bg-(--row-hover) has-aria-expanded:bg-inset data-[state=selected]:bg-primary-subtle has-[[data-loading]]:bg-primary-subtle';

// The card's, or its row's own while the row is in one of `ROW_STATES`, so the whole row shows one state.
const PINNED_CELL =
    'bg-card group-hover/row:bg-inherit group-has-aria-expanded/row:bg-inherit group-data-[state=selected]/row:bg-inherit group-has-[[data-loading]]/row:bg-inherit';

const PIN_EDGE = {
    start: 'after:pointer-events-none after:absolute after:inset-y-0 after:start-full after:w-3 after:border-s after:border-border after:bg-linear-to-r after:from-overlay/10 after:opacity-0 after:transition-opacity after:duration-(--duration-fast) rtl:after:bg-linear-to-l group-data-[scrolled-start]/table:after:opacity-100',
    end: 'after:pointer-events-none after:absolute after:inset-y-0 after:end-full after:w-3 after:border-e after:border-border after:bg-linear-to-l after:from-overlay/10 after:opacity-0 after:transition-opacity after:duration-(--duration-fast) rtl:after:bg-linear-to-r group-data-[scrolled-end]/table:after:opacity-100',
};

// At a side of a table without pinned columns there, while columns are scrolled out of view past it.
function ScrollShadow({ side }: { side: 'start' | 'end' }) {
    return (
        <div
            aria-hidden
            className={cn(
                'pointer-events-none absolute inset-y-0 z-3 w-3 opacity-0 transition-opacity duration-(--duration-fast)',
                side === 'start'
                    ? 'start-0 bg-linear-to-r from-overlay/10 rtl:bg-linear-to-l group-data-[scrolled-start]/table:opacity-100'
                    : 'end-0 bg-linear-to-l from-overlay/10 rtl:bg-linear-to-r group-data-[scrolled-end]/table:opacity-100',
            )}
        />
    );
}

// Past the pinned columns before it, which `usePinnedOffsets` measures.
function pinnedInset(column: TableColumn): CSSProperties {
    const side = column.getIsPinned();
    if (!side) return {};
    const offset = `var(--pin-${side}-${column.getPinnedIndex()}, 0px)`;
    return side === 'start' ? { insetInlineStart: offset } : { insetInlineEnd: offset };
}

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

function columnClassName(column: Column | undefined) {
    if (!column) return undefined;
    return cn(
        column.alignment && ALIGNMENTS[column.alignment],
        column.visibleFrom && VISIBLE_FROM[column.visibleFrom],
        column.grow && 'w-full',
    );
}

function verticalAlignment(column: Column | undefined) {
    return column?.verticalAlignment ? VERTICAL_ALIGNMENTS[column.verticalAlignment] : undefined;
}

function ariaSort(direction: false | 'asc' | 'desc') {
    if (direction === 'asc') return 'ascending';
    if (direction === 'desc') return 'descending';
    return 'none';
}
