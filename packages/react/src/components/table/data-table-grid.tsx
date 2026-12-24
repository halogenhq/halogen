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
    VerticalAlignment,
} from '@halogenhq/core';
import { groupId, summarizers, type GroupedRows } from '@halogenhq/core/table';
import { FlexRender, type Cell, type Header, type Column as TanStackColumn, type Row } from '@tanstack/react-table';
import {
    Fragment,
    memo,
    use,
    useId,
    useMemo,
    useRef,
    type ComponentProps,
    type CSSProperties,
    type MouseEvent as ReactMouseEvent,
    type ReactNode,
    type RefObject,
} from 'react';
import { Suspense } from '@/components/suspense';
import {
    ACTIONS,
    CELL,
    EXPAND,
    Fixed,
    RowContext,
    RowsContext,
    sameRow,
    SELECT,
    SortIcon,
    type RowState,
} from '@/components/table/data-table-cells';
import { ListCardContext } from '@/components/table/list-frame';
import { ReorderHead, reorderChunk } from '@/components/table/reorder-controls';
import { RecordRow, RecordRows } from '@/components/table/data-table-row';
import { SummariesContext } from '@/components/table/late-props';
import { isSelecting } from '@/components/table/selection-strip';
import type { ListTable } from '@/components/table/use-list-table';
import type { RowStateOf } from '@/components/table/use-rows-context';
import { Button } from '@/components/patterns/button';
import { Skeleton } from '@/components/ui/skeleton';
import { Table, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import type { Slot } from '@/hooks/use-slot';
import { WithSnapshot } from '@/hooks/use-snapshot';
import { useTableFit, usePinnedOffsets, useScrollEdges, useStickyHeader } from '@/hooks/use-table-scrolling';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import type { ListFeatures } from '@/lib/table-features';

const HeaderTooltip = lazyExport(
    () => import('@/components/table/data-table-header-tooltip'),
    'DataTableHeaderTooltip',
);
// A grouped list's group rows load with the first list that has groups.
const DataTableGroupRow = lazyExport(() => import('@/components/table/data-table-group-row'), 'DataTableGroupRow');
// The rows of summaries load with the first list whose columns summarize their values.
const GroupSummary = lazyExport(() => import('@/components/table/data-table-summary'), 'GroupSummary');
const DataTableSummary = lazyExport(() => import('@/components/table/data-table-summary'), 'DataTableSummary');
const DataTableSummaryRow = lazyExport(() => import('@/components/table/data-table-summary'), 'DataTableSummaryRow');
// The rows that move, with the drag and drop, load once the user turns reordering on.
const DataTableReorder = lazyExport(reorderChunk, 'DataTableReorder');
const SortableInstructions = lazyExport(() => import('@/components/fields/sortable'), 'SortableInstructions');

export const SKELETON_ROWS = 5;

// A checkbox is smaller than WCAG's 24px target, so its cell keeps that much space clear around it: `SELECT_WIDTH` in
// every density, where the pinned column after it starts.
const SELECT_CELL = 'w-[2.5rem] min-w-[2.5rem] ps-(--select-padding,var(--cell-padding))';

// `text-align` moves a cell's text and its inline boxes, and auto margins a block that the cell holds alone, as an icon
// or a control's placeholder. A cell with a checkbox gets back the end padding that the registry drops for the
// selection's, so that the box lines up with its heading.
const ALIGNMENTS: Record<Alignment, string> = {
    start: 'text-start',
    center: 'in-data-tight:ps-1.75 in-data-tight:pe-0.5 text-center [&:has([role=checkbox])]:pe-(--cell-padding) [&_:is(svg,[data-slot=skeleton]):not(:is(span,button)_*)]:mx-auto',
    end: 'in-data-tight:ps-0.5 in-data-tight:pe-1.75 text-end [&:has([role=checkbox])]:pe-(--cell-padding) [&_:is(svg,[data-slot=skeleton]):not(:is(span,button)_*)]:ms-auto',
};

// The start of a name that is the first of the header's second row, but not of its table: its cells' own.
const UNDER_GROUP: Record<Alignment, string> = {
    start: 'first:ps-(--cell-padding)',
    center: 'first:ps-(--cell-padding) first:in-data-tight:ps-1.75',
    end: 'first:ps-(--cell-padding) first:in-data-tight:ps-0.5',
};

// 24 px between the end of a column and the start of the next, and 16 px in a table that would scroll (`useTableFit`).
// There a column of icons or numbers, which its heading alone keeps wide, takes the room of its heading's button on one
// side, 7 px, and 2 px on the other.
const CELL_PADDING = '[--cell-padding:0.75rem] data-tight:[--cell-padding:0.5rem]';
const VERTICAL_ALIGNMENTS: Record<VerticalAlignment, string> = {
    start: 'align-top',
    center: 'align-middle',
    end: 'align-bottom',
};

// The rows' lines, drawn by their cells. A collapsed border belongs to the table, and a pinned cell's background covers it
// where a row ends between two pixels.
const ROW_LINES =
    'border-separate border-spacing-0 [&>tbody>tr:not(:last-child)>*]:border-b [&>tfoot>tr>*]:border-t [&>thead>tr>*]:border-b';

const COLUMN_BORDERS = '[&_td:not(:last-child)]:border-e [&_th:not(:last-child)]:border-e';

// The names' surface, a step from the rows'.
const HEAD_SURFACE = 'bg-card-muted';

// Above the rows' pinned cells (z-2), which are above the links' coarse targets (z-1) that scroll under them, and its own
// pinned cells above the cells that scroll under them.
const HEADER =
    'relative z-3 [&_th]:translate-y-(--table-head-offset) [&_th:not([data-pinned])]:relative [&_th:not([data-pinned])]:z-3';

// The selection's bar, over the header but not the checkbox before the names, and above the header's own layers. It
// stands on the names' row, and the groups' above is blank under it.
const COVER =
    'absolute start-(--table-head-start) end-0 top-0 z-5 h-(--table-head-height) translate-y-(--table-head-offset) pt-(--table-head-top)';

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
    table: ListTable;
    resource: Resource;
    layout: TableLayout;
    schemaColumns: Map<string, Column>;
    // The one whose cell heads its row.
    recordTitleColumn: string | undefined;
    runs: Runs;
    loading: boolean;
    tableRef: RefObject<HTMLTableElement | null>;
    // Where the selection bar shows, of a list whose records have actions to select them for.
    bar: Slot | undefined;
    stateOf: RowStateOf;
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
    // Whether the header stays over an empty table, whose records a search, a filter or a tab leaves out.
    keepsHeader?: boolean;
    // Where the rows send their order as they move: `{panel}/{resource}`.
    reordering?: { base: string };
};

export function DataTableGrid({
    table,
    resource,
    layout,
    schemaColumns,
    recordTitleColumn,
    runs,
    loading,
    tableRef,
    bar,
    stateOf,
    rowIndexes,
    groupProps,
    isCollapsed,
    empty,
    keepsHeader = false,
    reordering,
}: Props) {
    const t = useTranslator();
    const rows = use(RowsContext)!;
    const instructions = useId();
    const isOnCard = use(ListCardContext);
    // Carries the density and the shadows of the columns that scroll.
    const frame = useRef<HTMLDivElement>(null);
    const head = useRef<HTMLTableSectionElement>(null);
    const cover = useRef<HTMLDivElement>(null);
    const headless = !loading && !keepsHeader && table.getRowModel().rows.length === 0;
    const heading = resource.table.heading;
    const columns = table.getVisibleLeafColumns();
    const { columnPinning } = table.state;
    useStickyHeader(tableRef, head, cover);
    useScrollEdges(frame, tableRef);
    usePinnedOffsets(tableRef, JSON.stringify(columnPinning));
    const fitKey = JSON.stringify([
        table.getRowModel().rows.map((row) => row.id),
        columns.map((column) => column.id),
        layout.columnSizing,
        layout.density,
    ]);
    useTableFit(tableRef, fitKey, rows.hasPrimaryAction);
    // The table's last column has nothing to scroll under it, and a shadow past it would make the table scroll.
    const pinnedStart = table.getStartVisibleLeafColumns();
    const startEdge = pinnedStart.length < columns.length ? pinnedStart.at(-1)?.id : undefined;
    const endEdge = table.getEndVisibleLeafColumns()[0]?.id;
    const cellLayout = useMemo<CellLayout>(
        () => ({
            schemaColumns,
            recordTitleColumn,
            columns,
            columnPinning,
            columnSizing: layout.columnSizing,
            startEdge,
            endEdge,
        }),
        [schemaColumns, recordTitleColumn, columns, columnPinning, layout.columnSizing, startEdge, endEdge],
    );
    const { cellStyle, pinnedProps, pinnedClassName, cellClassName, fixedWidth } = cellStyles(cellLayout);

    // A row of summaries keeps each column's alignment and pinned place, on the footer's surface, in the order of the
    // rows' cells, which put the pinned columns, as the record actions before the columns, at their edges.
    const pinnedOrder = [
        ...table.getStartVisibleLeafColumns(),
        ...table.getCenterVisibleLeafColumns(),
        ...table.getEndVisibleLeafColumns(),
    ];
    const summaryCells = pinnedOrder.map((column) => ({
        id: column.id,
        props: {
            ...pinnedProps(column),
            className: cn(cellClassName(column), pinnedClassName(column, 'z-2', 'bg-card')),
            style: cellStyle(column),
        },
    }));
    // A summary row with no column of its own in view would show its heading alone.
    const summarized = pinnedOrder
        .map((column) => schemaColumns.get(column.id))
        .filter((column) => column !== undefined && summarizers(column).length > 0) as Column[];
    const summed = (group: RecordGroup | null) =>
        summarized.length > 0 && !!group?.summaries && Object.keys(group.summaries).length > 0;
    // A single column's summary fits the group's heading, and a collapsed group shows nothing but its heading.
    const inHeading = (group: RecordGroup) => summarized.length === 1 || isCollapsed(group);
    const headingSummary = (group: RecordGroup) =>
        summed(group) && inHeading(group) ? (
            <Suspense failed={null}>
                <GroupSummary
                    columns={summarized}
                    values={group.summaries as ColumnSummaries}
                    className="ms-0 justify-start"
                />
            </Suspense>
        ) : null;
    const groupSummaries = (group: RecordGroup | null) =>
        group && summed(group) && !inHeading(group) ? (
            <Suspense failed={null}>
                <DataTableSummaryRow
                    cells={summaryCells}
                    schemaColumns={schemaColumns}
                    heading={groupProps(group).title}
                    values={group.summaries as ColumnSummaries}
                />
            </Suspense>
        ) : null;

    // The selection bar covers the columns' names, which still head their cells for assistive technology, so the focus
    // skips their controls meanwhile.
    const uncovered = (control: (tabIndex?: number) => ReactNode) =>
        bar ? (
            <WithSnapshot source={rows.selection} select={isSelecting}>
                {(selecting) => control(selecting ? -1 : undefined)}
            </WithSnapshot>
        ) : (
            control()
        );
    const grouped = (resource.table.columnGroups ?? []).some((group) =>
        group.columns.some((name) => columns.some((column) => column.id === name)),
    );
    const headCell = (header: ColumnHeader, rowSpan?: number) => {
        const column = schemaColumns.get(header.column.id);
        const direction = header.column.getIsSorted();
        // The levels of a sort by more than one, for the eye: ARIA gives `aria-sort` to the first's header alone.
        const level = direction && table.state.sorting.length > 1 && (
            <span aria-hidden="true" className="text-xs text-muted-foreground tabular-nums">
                {header.column.getSortIndex() + 1}
            </span>
        );
        const content = header.isPlaceholder ? null : header.column.getCanSort() ? (
            uncovered((tabIndex) => (
                <Button
                    tabIndex={tabIndex}
                    variant="ghost"
                    // The button's margin takes back its padding and border, so its label lines up with the cells below, and
                    // the two stay within the cell's own padding, so that neighbours never overlap.
                    // An end-aligned label ends the button, its arrows before it, so it lines up with the values' end
                    // whether the arrows show or not.
                    className={cn(
                        'px-1.5',
                        column?.alignment === 'end' ? '-me-1.75 flex-row-reverse' : '-ms-1.75',
                        direction && 'text-foreground',
                    )}
                    onClick={header.column.getToggleSortingHandler()}
                >
                    <table.FlexRender header={header} />
                    <SortIcon direction={direction} />
                    {level}
                </Button>
            ))
        ) : direction ? (
            // The list's own order may start with a column that the user can't sort by.
            <span
                className={cn(
                    'inline-flex items-center gap-1.5 text-foreground [&_svg]:size-4',
                    column?.alignment === 'end' && 'flex-row-reverse',
                )}
            >
                <table.FlexRender header={header} />
                <SortIcon direction={direction} />
                {level}
            </span>
        ) : (
            <table.FlexRender header={header} />
        );
        return (
            <TableHead
                key={header.id}
                rowSpan={rowSpan}
                data-column={column ? header.column.id : undefined}
                data-select-head={header.column.id === SELECT ? '' : undefined}
                {...pinnedProps(header.column)}
                className={cn(
                    CELL,
                    'text-muted-foreground',
                    HEAD_SURFACE,
                    grouped && 'h-8',
                    rowSpan && 'align-bottom',
                    header.column.id === SELECT ? SELECT_CELL : columnClassName(column),
                    grouped &&
                        !rowSpan &&
                        (reordering || header.column.id !== pinnedOrder[0]?.id) &&
                        UNDER_GROUP[column?.alignment ?? 'start'],
                    column?.wrapHeader && 'whitespace-normal',
                    pinnedClassName(header.column, 'z-4', ''),
                )}
                style={cellStyle(header.column)}
                aria-sort={
                    header.column.getCanSort() || header.column.getSortIndex() === 0
                        ? ariaSort(header.column.getSortIndex() === 0 && direction)
                        : undefined
                }
            >
                <NameRow spans={rowSpan !== undefined}>
                    <Fixed width={column && fixedWidth(header.column)}>
                        {content}
                        {column?.headerTooltip && (
                            <Suspense
                                fallback={<span className="ms-1 inline-block size-3.5 align-middle" />}
                                failed={null}
                            >
                                {uncovered((tabIndex) => (
                                    <HeaderTooltip text={column.headerTooltip!} tabIndex={tabIndex} />
                                ))}
                            </Suspense>
                        )}
                    </Fixed>
                </NameRow>
            </TableHead>
        );
    };

    // The heading over each group of columns spans its columns that show side by side, above their own headers, and a
    // column outside a group heads both rows, so that no empty band runs over the columns that no group holds. Its name
    // stands in the second, beside the others', which the selection's bar covers.
    const columnGroups = new Map(
        (resource.table.columnGroups ?? []).flatMap((group) => group.columns.map((name) => [name, group] as const)),
    );
    const groupSpans: GroupSpan[] = [];
    for (const header of columnGroups.size > 0 ? (table.getHeaderGroups()[0]?.headers ?? []) : []) {
        const group = columnGroups.get(header.column.id);
        const last = groupSpans.at(-1);
        if (group && last?.group === group) last.columns += 1;
        else groupSpans.push({ header, group, columns: 1 });
    }

    // While a visit loads the next records, the rows stay, dimmed, rather than jump to placeholders.
    const recordRows = (
        <RecordRows
            className={cn(loading && 'opacity-60 transition-opacity duration-100')}
            onRowToggle={rows.selection.toggleRow}
        >
            {table.getRowModel().rows.length ? (
                runs.map((run, runIndex) => (
                    <Fragment key={run.group ? groupId(run.group) : `rows-${runIndex}`}>
                        {run.group && (
                            <Suspense
                                fallback={
                                    <PlainGroupRow columns={columns.length} title={groupProps(run.group).title} />
                                }
                                failed={<PlainGroupRow columns={columns.length} title={groupProps(run.group).title} />}
                            >
                                <DataTableGroupRow
                                    columns={columns.length}
                                    summary={headingSummary(run.group)}
                                    {...groupProps(run.group)}
                                />
                            </Suspense>
                        )}
                        {!isCollapsed(run.group) &&
                            run.rows.map((row) => (
                                <RecordTableRow
                                    key={row.id}
                                    row={row}
                                    state={stateOf(row)}
                                    index={rowIndexes.get(row.id) ?? 0}
                                    cellLayout={cellLayout}
                                />
                            ))}
                        {groupSummaries(run.group)}
                    </Fragment>
                ))
            ) : loading ? (
                <SkeletonRows
                    rows={SKELETON_ROWS}
                    columns={columns.length}
                    label={t('table.loading', {
                        label: resource.pluralModelLabel,
                    })}
                />
            ) : (
                <TableRow className="hover:bg-transparent">
                    <TableCell colSpan={columns.length} className="p-0 whitespace-normal">
                        {/* In the middle of the table's box, however wide the columns are. */}
                        <div className="sticky start-0 w-[100cqw] p-2">{empty}</div>
                    </TableCell>
                </TableRow>
            )}
        </RecordRows>
    );

    return (
        // Its own stacking context keeps the pinned cells and the header under the page's top bar.
        <div
            ref={frame}
            data-halogen-density={layout.density}
            className={cn(
                'group/table @container relative isolate overflow-hidden bg-card',
                isOnCard ? 'border-t [--select-padding:1rem]' : 'rounded-xl border',
            )}
        >
            {!startEdge && <ScrollShadow side="start" />}
            {!endEdge && <ScrollShadow side="end" />}
            {bar && (
                <div
                    ref={cover}
                    className={cn('flex border-b px-3 has-[>:empty]:hidden', HEAD_SURFACE, headless ? 'h-10' : COVER)}
                >
                    <div ref={bar.ref} className="flex min-w-0 flex-1" />
                </div>
            )}
            <Table
                ref={tableRef}
                aria-busy={loading}
                className={cn(CELL_PADDING, ROW_LINES, resource.table.columnBorders && COLUMN_BORDERS)}
            >
                {/* Named for assistive technology, and where the focus lands when no row is left to take it. */}
                <caption tabIndex={-1} className="sr-only">
                    {heading ?? resource.navigationLabel}
                </caption>
                {/* Without a record yet, the empty state stands alone. */}
                {/* Each header cell carries the header's offset, layer and surface: WebKit stacks no table section of
                    its own, so a row's pinned or positioned cells would draw over a header that moved as one. */}
                <TableHeader ref={head} data-halogen-table-header="" hidden={headless} className={HEADER}>
                    {grouped && (
                        <TableRow className="hover:bg-transparent">
                            {reordering && <ReorderHead rowSpan={2} className={HEAD_SURFACE} />}
                            {groupSpans.map((span) =>
                                span.group ? (
                                    <TableHead
                                        key={span.header.id}
                                        colSpan={span.columns}
                                        scope="colgroup"
                                        className={cn(
                                            CELL,
                                            'h-7 text-xs text-muted-foreground',
                                            HEAD_SURFACE,
                                            ALIGNMENTS[span.group.alignment ?? 'center'],
                                            span.group.wrapHeader && 'whitespace-normal',
                                        )}
                                    >
                                        {span.group.label}
                                    </TableHead>
                                ) : (
                                    headCell(span.header, 2)
                                ),
                            )}
                        </TableRow>
                    )}
                    {table.getHeaderGroups().map((group) => (
                        <TableRow key={group.id} className="hover:bg-transparent">
                            {reordering && !grouped && <ReorderHead className={HEAD_SURFACE} />}
                            {group.headers
                                .filter((header) => !grouped || columnGroups.has(header.column.id))
                                .map((header) => headCell(header))}
                        </TableRow>
                    ))}
                </TableHeader>
                {reordering ? (
                    // The rows stay as they are while the code that moves them loads, on the first reorder.
                    <Suspense fallback={recordRows} failed={recordRows}>
                        <DataTableReorder
                            resource={resource}
                            base={reordering.base}
                            rows={table.getRowModel().rows}
                            cells={(row) => (
                                <RowContext value={stateOf(row)}>
                                    {rowCells(
                                        row.getVisibleCells(),
                                        rows.tint(row.original, rowIndexes.get(row.id) ?? 0, 'pinned'),
                                        cellLayout,
                                    )}
                                </RowContext>
                            )}
                            tint={(row) => rows.tint(row.original, rowIndexes.get(row.id) ?? 0, 'pinned')}
                            instructions={instructions}
                            className={cn(loading && 'opacity-60 transition-opacity duration-100')}
                        />
                    </Suspense>
                ) : (
                    recordRows
                )}
                {summarized.length > 0 && table.getRowModel().rows.length > 0 && (
                    <Summary cells={summaryCells} schemaColumns={schemaColumns} label={resource.pluralModelLabel} />
                )}
            </Table>
            {reordering && (
                <Suspense fallback={null}>
                    <SortableInstructions id={instructions} />
                </Suspense>
            )}
        </div>
    );
}

// A name that spans the header's two rows stands in the height of the second.
function NameRow({ spans, children }: { spans: boolean; children: ReactNode }) {
    return spans ? <div className="min-h-8 content-center">{children}</div> : children;
}

function PlainGroupRow({ columns, title }: { columns: number; title: ReactNode }) {
    return (
        <TableRow className="hover:bg-transparent">
            <TableCell colSpan={columns} className={cn(CELL, 'h-10 bg-muted')}>
                {title}
            </TableCell>
        </TableRow>
    );
}

function Summary(props: Omit<ComponentProps<typeof DataTableSummary>, 'summaries'>) {
    const summaries = use(SummariesContext);
    if (!summaries) return null;
    return (
        <Suspense failed={null}>
            <DataTableSummary {...props} summaries={summaries} />
        </Suspense>
    );
}

type GroupSpan = {
    header: ColumnHeader;
    group: ColumnGroup | undefined;
    columns: number;
};

type TableColumn = TanStackColumn<ListFeatures, ResourceRecord, unknown>;

type TableCells = Cell<ListFeatures, ResourceRecord, unknown>[];

// What a row's cells read of the table's columns, whose own methods read their place, pin and width out of sight of
// `memo`. It keeps its identity while the columns stay as they are.
type CellLayout = {
    schemaColumns: Map<string, Column>;
    recordTitleColumn: string | undefined;
    // In the order they show.
    columns: TableColumn[];
    columnPinning: ListTable['state']['columnPinning'];
    columnSizing: TableLayout['columnSizing'];
    startEdge: string | undefined;
    endEdge: string | undefined;
};

function cellStyles({ schemaColumns, columnSizing, startEdge, endEdge }: CellLayout) {
    // The width the viewer gave a column, or kept as they pinned it, holds whatever its content.
    const fixedWidth = (column: TableColumn) => (columnSizing[column.id] !== undefined ? column.getSize() : undefined);
    const edgeOf = (column: TableColumn) =>
        column.id === startEdge ? 'start' : column.id === endEdge ? 'end' : undefined;
    return {
        fixedWidth,
        cellStyle: (column: TableColumn): CSSProperties | undefined => {
            const width = fixedWidth(column);
            const own = schemaColumns.get(column.id)?.width;
            return {
                ...(width === undefined ? (own ? { width: own } : {}) : { width, minWidth: width }),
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
        pinnedClassName: (column: TableColumn, layer: string, surface: string) => {
            const side = column.getIsPinned();
            if (!side) return undefined;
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
                    : cn(
                          CELL,
                          columnClassName(schemaColumns.get(column.id)),
                          verticalAlignment(schemaColumns.get(column.id)),
                      ),
    };
}

// `tint` is the row's, drawn over each pinned cell's own surface.
function rowCells(cells: TableCells, tint: string | undefined, layout: CellLayout) {
    const { cellStyle, pinnedProps, pinnedClassName, cellClassName, fixedWidth } = cellStyles(layout);
    return cells.map((cell) => {
        const column = layout.schemaColumns.get(cell.column.id);
        const width = column && fixedWidth(cell.column);
        const headsRow = cell.column.id === layout.recordTitleColumn;
        const RowCell = headsRow ? TableHead : TableCell;
        return (
            <RowCell
                key={cell.id}
                data-column={column && cell.column.id}
                data-halogen-table-cell={column ? cell.column.id : ''}
                data-align={column?.alignment ?? undefined}
                data-fluid={column && width === undefined && !column.width ? '' : undefined}
                {...(headsRow && { scope: 'row' })}
                {...pinnedProps(cell.column)}
                className={cn(
                    'group/cell',
                    // The registry's header cell in a body cell's type and room.
                    headsRow && 'h-auto py-2 font-normal',
                    cellClassName(cell.column),
                    pinnedClassName(cell.column, 'z-2', cn(PINNED_CELL, tint)),
                )}
                style={cellStyle(cell.column)}
            >
                <Fixed width={width}>
                    <FlexRender cell={cell} />
                </Fixed>
            </RowCell>
        );
    });
}

type RecordTableRowProps = {
    row: Row<ListFeatures, ResourceRecord>;
    state: RowState;
    index: number;
    cellLayout: CellLayout;
};

// A record's row renders again only when what it shows changes, so a list that renders for its toolbar, a visit's
// loading or a poll leaves the rows of the records that stay. TanStack builds `row` anew with each visit's records, and
// its cells show what `state` and `cellLayout` hold. Only what shows the selection renders with it.
const RecordTableRow = memo(
    function RecordTableRow({ row, state, index, cellLayout }: RecordTableRowProps) {
        const rows = use(RowsContext)!;
        const tint = rows.tint(state.record, index);
        const expansion = rows.expansion(state);
        const click = (event: ReactMouseEvent<HTMLElement>) => rows.click(event, state);
        const cells = rowCells(row.getVisibleCells(), rows.tint(state.record, index, 'pinned'), cellLayout);
        return (
            <RowContext value={state}>
                <WithSnapshot source={rows.selection} select={({ keys }) => keys.has(state.key)}>
                    {(selected) => (
                        <RecordRow
                            value={state.key}
                            index={index}
                            data-record-row={state.key}
                            data-state={selected ? 'selected' : undefined}
                            data-halogen-table-row=""
                            data-halogen-state={selected ? 'selected' : 'unselected'}
                            aria-selected={state.canSelect ? selected : undefined}
                            onMouseDown={click}
                            onMouseUp={click}
                            onClick={click}
                            // At least the density's row height.
                            className={cn(
                                'group/row h-[2.5rem] group-data-[halogen-density=comfortable]/table:h-12 has-[[data-loading]]:bg-muted/50 has-[[data-row-link]]:cursor-pointer',
                                tint,
                                state.clicks && 'cursor-pointer',
                            )}
                        >
                            {cells}
                        </RecordRow>
                    )}
                </WithSnapshot>
                {expansion && (
                    <TableRow className="hover:bg-transparent">
                        <TableCell colSpan={cellLayout.columns.length} className="p-0">
                            {expansion}
                        </TableCell>
                    </TableRow>
                )}
            </RowContext>
        );
    },
    (previous, next) =>
        previous.index === next.index && previous.cellLayout === next.cellLayout && sameRow(previous.state, next.state),
);

type ColumnHeader = Header<ListFeatures, ResourceRecord, unknown>;

// The registry's row fills half of `--muted` on hover, which would let the cells that scroll under a pinned one show
// through. The cell draws the same fill as an image over its own opaque surface.
const PINNED_CELL =
    'bg-card bg-linear-to-r from-transparent to-transparent group-hover/row:from-muted/50 group-hover/row:to-muted/50 group-has-aria-expanded/row:from-muted/50 group-has-aria-expanded/row:to-muted/50 group-has-[[data-loading]]/row:from-muted/50 group-has-[[data-loading]]/row:to-muted/50 group-data-[state=selected]/row:from-muted group-data-[state=selected]/row:to-muted';

const PIN_EDGE = {
    start: 'after:pointer-events-none after:absolute after:inset-y-0 after:start-full after:w-3 after:border-s after:border-border after:bg-linear-to-r after:from-black/5 after:opacity-0 after:transition-opacity after:duration-100 rtl:after:bg-linear-to-l group-data-[scrolled-start]/table:after:opacity-100',
    end: 'after:pointer-events-none after:absolute after:inset-y-0 after:end-full after:w-3 after:border-e after:border-border after:bg-linear-to-l after:from-black/5 after:opacity-0 after:transition-opacity after:duration-100 rtl:after:bg-linear-to-r group-data-[scrolled-end]/table:after:opacity-100',
};

// At a side of a table without pinned columns there, while columns are scrolled out of view past it.
function ScrollShadow({ side }: { side: 'start' | 'end' }) {
    return (
        <div
            aria-hidden
            className={cn(
                'pointer-events-none absolute inset-y-0 z-4 w-3 opacity-0 transition-opacity duration-100',
                side === 'start'
                    ? 'start-0 bg-linear-to-r from-black/10 rtl:bg-linear-to-l group-data-[scrolled-start]/table:opacity-100'
                    : 'end-0 bg-linear-to-l from-black/10 rtl:bg-linear-to-r group-data-[scrolled-end]/table:opacity-100',
            )}
        />
    );
}

// Past the pinned columns before it, by TanStack's sizes of them until `usePinnedOffsets` finds another width. The
// selection's is exact, so a list that pins its title after it alone lays out once.
function pinnedInset(column: TableColumn): CSSProperties {
    const side = column.getIsPinned();
    if (!side) return {};
    const size = side === 'start' ? column.getStart('start') : column.getAfter('end');
    const offset = `var(--pin-${side}-${column.getPinnedIndex()}, ${size}px)`;
    return side === 'start' ? { insetInlineStart: offset } : { insetInlineEnd: offset };
}

function SkeletonRows({ rows, columns, label }: { rows: number; columns: number; label: string }) {
    return Array.from({ length: rows }, (_, row) => (
        <TableRow
            key={row}
            aria-hidden={row > 0 ? true : undefined}
            className="h-10 group-data-[halogen-density=comfortable]/table:h-12 hover:bg-transparent"
        >
            {Array.from({ length: columns }, (_, column) => (
                <TableCell key={column} className={CELL}>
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
