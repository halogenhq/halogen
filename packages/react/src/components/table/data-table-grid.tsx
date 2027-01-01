import type {
    Column,
    ColumnSummaries,
    RecordGroup,
    RecordVersions,
    Resource,
    ResourceRecord,
    TableLayout,
} from '@halogenhq/core';
import {
    ariaSort,
    CELL,
    cellStyles,
    columnClass,
    groupClass,
    groupId,
    groupSpans,
    groupSummaryPlace,
    HEAD_SURFACE,
    isSelecting,
    PINNED_CELL,
    SELECT,
    SELECT_CELL,
    summarizers,
    underGroupClass,
    type CellLayout as CoreCellLayout,
    type GroupedRows,
    type RowRules,
    type RowState,
    type RecordNesting,
    sameRow,
} from '@halogenhq/core/table';
import { FlexRender, type Cell, type Header, type Column as TanStackColumn, type Row } from '@tanstack/react-table';
import {
    Fragment,
    memo,
    use,
    useId,
    useMemo,
    useRef,
    useState,
    type ComponentProps,
    type MouseEvent as ReactMouseEvent,
    type ReactNode,
    type RefObject,
} from 'react';
import { Suspense } from '@/components/suspense';
import { Fixed, RowContext, RowsContext, SortIcon } from '@/components/table/data-table-cells';
import { ListCardContext } from '@/components/table/list-frame';
import { ReorderHead, reorderChunk, treeReorderChunk } from '@/components/table/reorder-controls';
import { RecordRow, RecordRows } from '@/components/table/data-table-row';
import { SummariesContext } from '@/components/table/late-props';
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
const DataTableTreeReorder = lazyExport(treeReorderChunk, 'DataTableTreeReorder');
const SortableInstructions = lazyExport(() => import('@/components/fields/sortable'), 'SortableInstructions');

export const SKELETON_ROWS = 5;

// 24 px between the end of a column and the start of the next, and 16 px in a table that would scroll (`useTableFit`).
// There a column of icons or numbers, which its heading alone keeps wide, takes the room of its heading's button on one
// side, 7 px, and 2 px on the other.
const CELL_PADDING = '[--cell-padding:0.75rem] data-tight:[--cell-padding:0.5rem]';

// The rows' lines, drawn by their cells. A collapsed border belongs to the table, and a pinned cell's background covers it
// where a row ends between two pixels.
const ROW_LINES =
    'border-separate border-spacing-0 [&>tbody>tr:not(:last-child)>*]:border-b [&>tfoot>tr>*]:border-t [&>thead>tr>*]:border-b';

const COLUMN_BORDERS = '[&_td:not(:last-child)]:border-e [&_th:not(:last-child)]:border-e';

// Above the rows' pinned cells (z-2), which are above the links' coarse targets (z-1) that scroll under them, and its own
// pinned cells above the cells that scroll under them.
const HEADER =
    'relative z-3 [&_th]:translate-y-(--table-head-offset) [&_th:not([data-pinned])]:relative [&_th:not([data-pinned])]:z-3';

// The selection's bar, over the header but not the checkbox before the names, and above the header's own layers.
const COVER =
    'absolute start-(--table-head-start) end-0 top-0 z-5 h-(--table-head-height) translate-y-(--table-head-offset)';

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
    // How the rows of a tree stand.
    nesting?: RecordNesting;
    // Where the rows send their order as they move, `{panel}/{resource}`, and what a move to another parent asks for.
    reordering?: { base: string; rules: RowRules; versions: RecordVersions };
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
    nesting,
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
    const { cellStyle, pinnedProps, pinnedClass, cellClass, fixedWidth } = cellStyles(cellLayout);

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
            className: cn(cellClass(column), pinnedClass(column, 'z-2', 'bg-card')),
            style: cellStyle(column),
        },
    }));
    // A summary row with no column of its own in view would show its heading alone.
    const summarized = pinnedOrder
        .map((column) => schemaColumns.get(column.id))
        .filter((column) => column !== undefined && summarizers(column).length > 0) as Column[];
    const summaryPlace = (group: RecordGroup) => groupSummaryPlace(group, summarized, isCollapsed(group));
    const headingSummary = (group: RecordGroup) =>
        summaryPlace(group) === 'heading' ? (
            <Suspense failed={null}>
                <GroupSummary
                    columns={summarized}
                    values={group.summaries as ColumnSummaries}
                    className="ms-0 justify-start"
                />
            </Suspense>
        ) : null;
    const groupSummaries = (group: RecordGroup | null) =>
        group && summaryPlace(group) === 'row' ? (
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
    const columnGroups = resource.table.columnGroups ?? [];
    const isGrouped = (id: string) => columnGroups.some((group) => group.columns.includes(id));
    const grouped = columns.some((column) => isGrouped(column.id));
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
                    // whether the arrows show or not. A tooltip's button after it ends the cell instead.
                    className={cn(
                        'px-1.5 pointer-coarse:focus-visible:ring-inset',
                        column?.alignment === 'end' ? 'flex-row-reverse text-end' : '-ms-1.75 text-start',
                        column?.alignment === 'end' && !column.headerTooltip && '-me-1.75',
                        column?.wrapHeader && 'h-auto min-h-8 whitespace-normal',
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
                    header.column.id === SELECT ? SELECT_CELL : columnClass(column),
                    grouped &&
                        !rowSpan &&
                        (reordering || header.column.id !== pinnedOrder[0]?.id) &&
                        underGroupClass(column),
                    column?.wrapHeader && 'whitespace-normal',
                    pinnedClass(header.column, 'z-4', ''),
                )}
                style={cellStyle(header.column)}
                aria-sort={
                    header.column.getCanSort() || header.column.getSortIndex() === 0
                        ? ariaSort(header.column.getSortIndex() === 0 && direction)
                        : undefined
                }
            >
                <Fixed width={column && fixedWidth(header.column)}>
                    {content}
                    {column?.headerTooltip && (
                        <Suspense fallback={<span className="ms-1 inline-block size-3.5 align-middle" />} failed={null}>
                            {uncovered((tabIndex) => (
                                <HeaderTooltip text={column.headerTooltip!} tabIndex={tabIndex} />
                            ))}
                        </Suspense>
                    )}
                </Fixed>
            </TableHead>
        );
    };

    const headers = new Map(table.getHeaderGroups()[0]?.headers.map((header) => [header.column.id, header]));
    const spans = groupSpans([...headers.keys()], columnGroups);

    // While a visit loads the next records, the rows stay, dimmed, rather than jump to placeholders.
    const recordRows = (
        <RecordRows
            className={cn(loading && 'opacity-60 transition-opacity duration-100')}
            onRowToggle={rows.selection.toggleRow}
            onBranchToggle={nesting?.toggle}
        >
            {table.getRowModel().rows.length ? (
                runs.map((run, runIndex) => (
                    <Fragment key={run.group ? groupId(run.group) : `rows-${runIndex}`}>
                        {run.group && (
                            <Suspense
                                fallback={<PlainGroupRow columns={columns.length} {...groupProps(run.group)} />}
                                failed={<PlainGroupRow columns={columns.length} {...groupProps(run.group)} />}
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

    const movingTint = (row: Row<ListFeatures, ResourceRecord>) =>
        rows.tint(row.original, rowIndexes.get(row.id) ?? 0, 'pinned');
    const movingCells = (row: Row<ListFeatures, ResourceRecord>, level?: number) => {
        const state = stateOf(row);
        const { tree } = state;
        return (
            <RowContext value={tree && level ? { ...state, tree: { ...tree, level } } : state}>
                {rowCells(row.getVisibleCells(), movingTint(row), cellLayout)}
            </RowContext>
        );
    };
    const moving = {
        resource,
        rows: table.getRowModel().rows,
        tint: movingTint,
        instructions,
        className: cn(loading && 'opacity-60 transition-opacity duration-100'),
    };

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
                    className={cn(
                        'flex border-b px-3 has-[>:empty]:hidden print:hidden',
                        HEAD_SURFACE,
                        headless ? 'h-10' : COVER,
                    )}
                >
                    <div ref={bar.ref} className="flex min-w-0 flex-1" />
                </div>
            )}
            <Table
                ref={tableRef}
                aria-busy={loading}
                {...(nesting && {
                    role: 'treegrid',
                    'aria-label': heading ?? resource.navigationLabel,
                    tabIndex: -1,
                    'aria-multiselectable': columns.some((column) => column.id === SELECT) || undefined,
                })}
                className={cn(
                    CELL_PADDING,
                    ROW_LINES,
                    resource.table.columnBorders && COLUMN_BORDERS,
                    nesting && 'outline-none',
                )}
            >
                {/* Named for assistive technology, and where the focus lands when no row is left to take it. */}
                {!nesting && (
                    <caption tabIndex={-1} className="sr-only">
                        {heading ?? resource.navigationLabel}
                    </caption>
                )}
                {/* Without a record yet, the empty state stands alone. */}
                {/* Each header cell carries the header's offset, layer and surface: WebKit stacks no table section of
                    its own, so a row's pinned or positioned cells would draw over a header that moved as one. */}
                <TableHeader ref={head} data-halogen-table-header="" hidden={headless} className={HEADER}>
                    {grouped && (
                        <TableRow className="hover:bg-transparent">
                            {reordering && <ReorderHead rowSpan={2} className={HEAD_SURFACE} />}
                            {spans.map((span) =>
                                span.group ? (
                                    <TableHead
                                        key={span.first}
                                        colSpan={span.columns}
                                        scope="colgroup"
                                        className={cn(
                                            CELL,
                                            'h-7 text-xs text-muted-foreground',
                                            HEAD_SURFACE,
                                            groupClass(span.group),
                                            span.group.wrapHeader && 'whitespace-normal',
                                        )}
                                    >
                                        {span.group.label}
                                    </TableHead>
                                ) : (
                                    headCell(headers.get(span.first)!, 2)
                                ),
                            )}
                        </TableRow>
                    )}
                    {table.getHeaderGroups().map((group) => (
                        <TableRow key={group.id} className="hover:bg-transparent">
                            {reordering && !grouped && <ReorderHead className={HEAD_SURFACE} />}
                            {group.headers
                                .filter((header) => !grouped || isGrouped(header.column.id))
                                .map((header) => headCell(header))}
                        </TableRow>
                    ))}
                </TableHeader>
                {reordering ? (
                    // The rows stay as they are while the code that moves them loads, on the first reorder.
                    <Suspense fallback={recordRows} failed={recordRows}>
                        {nesting ? (
                            <DataTableTreeReorder {...reordering} {...moving} nesting={nesting} cells={movingCells} />
                        ) : (
                            <DataTableReorder base={reordering.base} {...moving} cells={movingCells} />
                        )}
                    </Suspense>
                ) : (
                    recordRows
                )}
                {summarized.length > 0 && table.getRowModel().rows.length > 0 && (
                    <Summary cells={summaryCells} schemaColumns={schemaColumns} label={resource.pluralModelLabel} />
                )}
            </Table>
            {reordering &&
                (nesting ? (
                    <span id={instructions} hidden>
                        {t('table.tree.instructions')}
                    </span>
                ) : (
                    <Suspense fallback={null}>
                        <SortableInstructions id={instructions} />
                    </Suspense>
                ))}
        </div>
    );
}

// As high as the group's row that comes, whose button that folds it is the higher.
function PlainGroupRow({ columns, title, collapsible }: { columns: number; title: string; collapsible: boolean }) {
    return (
        <TableRow className="hover:bg-transparent">
            <TableCell colSpan={columns} className={cn(CELL, 'bg-muted py-1')}>
                <div className={cn('flex items-center font-medium', collapsible && 'min-h-7')}>{title}</div>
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

type TableColumn = TanStackColumn<ListFeatures, ResourceRecord, unknown>;

type TableCells = Cell<ListFeatures, ResourceRecord, unknown>[];

type CellLayout = CoreCellLayout<TableColumn>;

// `tint` is the row's, drawn over each pinned cell's own surface.
function rowCells(cells: TableCells, tint: string | undefined, layout: CellLayout) {
    const { cellStyle, pinnedProps, pinnedClass, cellClass, fixedWidth } = cellStyles(layout);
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
                    cellClass(cell.column),
                    pinnedClass(cell.column, 'z-2', cn(PINNED_CELL, tint)),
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
    function RecordTableRow({ row, state: next, index, cellLayout }: RecordTableRowProps) {
        const rows = use(RowsContext)!;
        // A branch that opens or closes moves the rows after it, whose cells stay as they are.
        const [state, setState] = useState(next);
        if (!sameRow(state, next)) setState(next);
        const tint = rows.tint(state.record, index);
        const pinnedTint = rows.tint(state.record, index, 'pinned');
        const expansion = rows.expansion(state);
        const click = (event: ReactMouseEvent<HTMLElement>) => rows.click(event, state);
        const cells = useMemo(
            () => rowCells(row.getVisibleCells(), pinnedTint, cellLayout),
            [row, pinnedTint, cellLayout],
        );
        return (
            <RowContext value={state}>
                <WithSnapshot source={rows.selection} select={({ keys }) => keys.has(state.key)}>
                    {(selected) => (
                        <RecordRow
                            value={state.key}
                            index={index}
                            data-record-row={state.key}
                            {...treeRowProps(state.tree)}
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

function treeRowProps(place: RowState['tree']) {
    return (
        place && {
            'aria-level': place.level,
            'aria-posinset': place.position,
            'aria-setsize': place.size,
            'aria-expanded': place.isBranch ? place.isOpen : undefined,
        }
    );
}

type ColumnHeader = Header<ListFeatures, ResourceRecord, unknown>;

// At a side of a table without pinned columns there, while columns are scrolled out of view past it.
function ScrollShadow({ side }: { side: 'start' | 'end' }) {
    return (
        <div
            aria-hidden
            className={cn(
                'pointer-events-none absolute inset-y-0 z-4 w-3 opacity-0 transition-opacity duration-100 print:hidden',
                side === 'start'
                    ? 'start-0 bg-linear-to-r from-black/10 rtl:bg-linear-to-l group-data-[scrolled-start]/table:opacity-100'
                    : 'end-0 bg-linear-to-l from-black/10 rtl:bg-linear-to-r group-data-[scrolled-end]/table:opacity-100',
            )}
        />
    );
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
