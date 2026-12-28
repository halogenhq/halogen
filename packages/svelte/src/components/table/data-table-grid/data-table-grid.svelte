<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    // The rows that move, with the drag and drop, load once the user turns reordering on.
    const DataTableReorder = lazyPart(reorderChunk, 'DataTableReorder');
    const DataTableTreeReorder = lazyPart(treeReorderChunk, 'DataTableTreeReorder');
    const SortableInstructions = lazyPart(
        () => import('@/components/fields/sortable/sortable-instructions.svelte'),
        'SortableInstructions',
    );
</script>

<script lang="ts">
    import type { Column, RecordGroup, RecordVersions, Resource, TableLayout } from '@halogenhq/core';
    import {
        groupClass,
        groupSpans,
        summarizers,
        type GroupedRows,
        CELL,
        HEAD_SURFACE,
        SELECT,
        type RowRules,
    } from '@halogenhq/core/table';
    import { getContext, type Snippet } from 'svelte';
    import Suspense from '@/components/suspense.svelte';
    import { useRows } from '@/components/table/data-table-cells';
    import { useIsOnCard } from '@/components/table/list-frame';
    import { ReorderHead, reorderChunk, treeReorderChunk } from '@/components/table/reorder-controls';
    import { SELECTION_PLACE, type SelectionPlace } from '@/components/table/selection-place';
    import type { GroupProps, ListTableInstance } from '@/components/table/use-list-table.svelte';
    import type { RecordNesting } from '@/components/table/use-record-tree.svelte';
    import type { ListRow, RowStateOf } from '@/components/table/use-rows-context.svelte';
    import { Table, TableHead, TableHeader, TableRow } from '@/components/ui/table';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import { usePinnedOffsets, useScrollEdges, useStickyHeader, useTableFit } from '@/lib/use-table-scrolling.svelte';
    import { cellStyles, sameLayout, type CellLayout } from './cell-styles';
    import HeadCell from './head-cell.svelte';
    import RecordBody from './record-body.svelte';
    import RowCells from './row-cells.svelte';
    import ScrollShadow from './scroll-shadow.svelte';
    import TableSummary from './table-summary.svelte';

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

    let {
        table,
        resource,
        layout,
        schemaColumns,
        recordTitleColumn,
        pinning,
        levels,
        loading,
        runs,
        stateOf,
        rowIndexes,
        groupProps,
        isCollapsed,
        keepsHeader = false,
        nesting,
        reordering,
        onTable,
        empty,
    }: {
        table: ListTableInstance;
        resource: Resource;
        layout: TableLayout;
        schemaColumns: Map<string, Column>;
        // The one whose cell heads its row.
        recordTitleColumn: string | undefined;
        pinning: CellLayout['columnPinning'];
        // How many columns sort the list.
        levels: number;
        runs: GroupedRows<ListRow>[];
        loading: boolean;
        stateOf: RowStateOf;
        // The place of each shown row by row id, which the keyboard moves along.
        rowIndexes: Map<string, number>;
        groupProps: (group: RecordGroup) => GroupProps;
        isCollapsed: (group: RecordGroup | null) => boolean;
        // Whether the header stays over an empty table, whose records a search, a filter or a tab leaves out.
        keepsHeader?: boolean;
        // How the rows of a tree stand.
        nesting?: RecordNesting;
        // Where the rows send their order as they move, `{panel}/{resource}`, and what a move to another parent asks for.
        reordering?: { base: string; rules: RowRules; versions: RecordVersions };
        onTable: (element: HTMLTableElement | null) => void;
        empty?: Snippet;
    } = $props();

    const rows = useRows();
    const t = useTranslator();
    const instructions = $props.id();
    const isOnCard = useIsOnCard();
    const bar = getContext<SelectionPlace | undefined>(SELECTION_PLACE);

    // Carries the density and the shadows of the columns that scroll.
    let frame = $state<HTMLElement | null>(null);
    let head = $state.raw<HTMLTableSectionElement | null>(null);
    let cover = $state<HTMLElement | null>(null);
    let tableElement = $state.raw<HTMLTableElement | null>(null);
    function setTable(element: HTMLTableElement) {
        tableElement = element;
        onTable(element);
        return () => {
            tableElement = null;
            onTable(null);
        };
    }
    function setHead(element: HTMLTableSectionElement) {
        head = element;
        return () => (head = null);
    }
    function setBar(element: HTMLElement) {
        bar!.element = element;
        return () => (bar!.element = null);
    }

    const modelRows = $derived(table.getRowModel().rows);
    const headless = $derived(!loading && !keepsHeader && modelRows.length === 0);
    const columns = $derived(table.getVisibleLeafColumns());
    useStickyHeader(
        () => tableElement,
        () => head,
        () => cover,
    );
    useScrollEdges(
        () => frame,
        () => tableElement,
    );
    usePinnedOffsets(
        () => tableElement,
        () => JSON.stringify(pinning),
    );
    const fitKey = $derived(
        JSON.stringify([
            modelRows.map((row) => row.id),
            columns.map((column) => column.id),
            layout.columnSizing,
            layout.density,
        ]),
    );
    useTableFit(
        () => tableElement,
        () => fitKey,
        () => rows.reserved.primary,
    );
    // The table's last column has nothing to scroll under it, and a shadow past it would make the table scroll.
    const startEdge = $derived.by(() => {
        const pinned = table.getStartVisibleLeafColumns();
        return pinned.length < columns.length ? pinned.at(-1)?.id : undefined;
    });
    const endEdge = $derived(table.getEndVisibleLeafColumns()[0]?.id);
    // The props come in one object, which changes as a visit starts and ends, and the table's adapter builds the columns
    // anew with each of its options. A new layout draws every cell again, so the same one is held.
    let heldLayout: CellLayout | undefined;
    const cellLayout = $derived.by(() => {
        const next: CellLayout = {
            schemaColumns,
            recordTitleColumn,
            columns,
            columnPinning: pinning,
            columnSizing: layout.columnSizing,
            startEdge,
            endEdge,
        };
        heldLayout = heldLayout && sameLayout(heldLayout, next) ? heldLayout : next;
        return heldLayout;
    });

    // A row of summaries keeps each column's alignment and pinned place, on the footer's surface, in the order of the rows'
    // cells, which put the pinned columns, as the record actions before the columns, at their edges.
    const pinnedOrder = $derived([
        ...table.getStartVisibleLeafColumns(),
        ...table.getCenterVisibleLeafColumns(),
        ...table.getEndVisibleLeafColumns(),
    ]);
    const summaryCells = $derived.by(() => {
        const { pinnedProps, cellClass, pinnedClass, cellStyle } = cellStyles(cellLayout);
        return pinnedOrder.map((column) => ({
            id: column.id,
            props: {
                ...pinnedProps(column),
                class: cn(cellClass(column), pinnedClass(column, 'z-2', 'bg-card')),
                style: cellStyle(column),
            },
        }));
    });
    // A summary row with no column of its own in view would show its heading alone.
    const summarized = $derived(
        pinnedOrder
            .map((column) => schemaColumns.get(column.id))
            .filter((column): column is Column => column !== undefined && summarizers(column).length > 0),
    );

    const columnGroups = $derived(resource.table.columnGroups ?? []);
    const isGrouped = (id: string) => columnGroups.some((group) => group.columns.includes(id));
    const grouped = $derived(columns.some((column) => isGrouped(column.id)));
    const headers = $derived(new Map(table.getHeaderGroups()[0]?.headers.map((header) => [header.column.id, header])));
    const spans = $derived(groupSpans([...headers.keys()], columnGroups));
    const names = $derived([...headers.values()].filter(({ column }) => !grouped || isGrouped(column.id)));
    const headed = $derived({ layout: cellLayout, levels, grouped });
    const isFirst = (id: string) => !reordering && id === pinnedOrder[0]?.id;

    const body = $derived({
        resource,
        runs,
        hasRows: modelRows.length > 0,
        loading,
        stateOf,
        rowIndexes,
        layout: cellLayout,
        groupProps,
        isCollapsed,
        summaryCells,
        summarized,
        onBranchToggle: nesting?.toggle,
    });
    const name = $derived(resource.table.heading ?? resource.navigationLabel);
    const grid = $derived(
        nesting && {
            role: 'treegrid',
            'aria-label': name,
            tabindex: -1,
            'aria-multiselectable': columns.some((column) => column.id === SELECT) || undefined,
        },
    );
    const pinnedTint = (row: ListRow) => rows.tint(row.original, rowIndexes.get(row.id) ?? 0, 'pinned');
</script>

<!-- Its own stacking context keeps the pinned cells and the header under the page's top bar. -->
<div
    class={cn(
        'group/table @container relative isolate overflow-hidden bg-card',
        isOnCard ? 'border-t [--select-padding:1rem]' : 'rounded-xl border',
    )}
    bind:this={frame}
    data-halogen-density={layout.density}
>
    {#if !startEdge}
        <ScrollShadow side="start" />
    {/if}
    {#if !endEdge}
        <ScrollShadow side="end" />
    {/if}
    {#if bar?.shows}
        <div
            class={cn('flex border-b px-3 has-[>:empty]:hidden print:hidden', HEAD_SURFACE, headless ? 'h-10' : COVER)}
            bind:this={cover}
        >
            <div class="flex min-w-0 flex-1" {@attach setBar}></div>
        </div>
    {/if}
    <Table
        class={cn(CELL_PADDING, ROW_LINES, resource.table.columnBorders && COLUMN_BORDERS, nesting && 'outline-none')}
        {@attach setTable}
        aria-busy={loading}
        {...grid}
    >
        <!-- Named for assistive technology, and where the focus lands when no row is left to take it. -->
        {#if !nesting}
            <caption class="sr-only" tabindex="-1">{name}</caption>
        {/if}
        <!-- Without a record yet, the empty state stands alone. Each header cell carries the header's offset, layer and
                 surface: WebKit stacks no table section of its own, so a row's pinned or positioned cells would draw over a
                 header that moved as one. -->
        <TableHeader class={HEADER} {@attach setHead} data-halogen-table-header="" hidden={headless}>
            {#if grouped}
                <TableRow class="hover:bg-transparent">
                    {#if reordering}
                        <ReorderHead class={HEAD_SURFACE} rowSpan={2} />
                    {/if}
                    {#each spans as span (span.first)}
                        {#if span.group}
                            <TableHead
                                class={cn(
                                    CELL,
                                    'h-7 text-xs text-muted-foreground',
                                    HEAD_SURFACE,
                                    groupClass(span.group),
                                    span.group.wrapHeader && 'whitespace-normal',
                                )}
                                colspan={span.columns}
                                scope="colgroup"
                            >
                                {span.group.label}
                            </TableHead>
                        {:else}
                            <HeadCell
                                header={headers.get(span.first)!}
                                {...headed}
                                rowSpan={2}
                                isFirst={isFirst(span.first)}
                            />
                        {/if}
                    {/each}
                </TableRow>
            {/if}
            <TableRow class="hover:bg-transparent">
                {#if reordering && !grouped}
                    <ReorderHead class={HEAD_SURFACE} />
                {/if}
                {#each names as header (header.id)}
                    <HeadCell {header} {...headed} isFirst={isFirst(header.column.id)} />
                {/each}
            </TableRow>
        </TableHeader>
        <!-- The rows stay as they are while the code that moves them loads, on the first reorder. -->
        {#if reordering}
            <Suspense>
                {#if nesting}
                    <DataTableTreeReorder
                        class={cn(loading && 'opacity-60 transition-opacity duration-100')}
                        {...reordering}
                        {resource}
                        rows={modelRows}
                        {nesting}
                        layout={cellLayout}
                        tint={pinnedTint}
                        {stateOf}
                        {instructions}
                    />
                {:else}
                    <DataTableReorder
                        class={cn(loading && 'opacity-60 transition-opacity duration-100')}
                        {resource}
                        base={reordering.base}
                        rows={modelRows}
                        tint={pinnedTint}
                        {stateOf}
                        {instructions}
                    >
                        {#snippet cells(row: ListRow)}
                            <RowCells {row} layout={cellLayout} tint={pinnedTint(row)} />
                        {/snippet}
                    </DataTableReorder>
                {/if}
                {#snippet fallback()}
                    <RecordBody {...body} {empty} />
                {/snippet}
                {#snippet failed()}
                    <RecordBody {...body} {empty} />
                {/snippet}
            </Suspense>
        {:else}
            <RecordBody {...body} {empty} />
        {/if}
        {#if summarized.length > 0 && modelRows.length > 0}
            <TableSummary cells={summaryCells} {schemaColumns} label={resource.pluralModelLabel} />
        {/if}
    </Table>
    {#if reordering && nesting}
        <span id={instructions} hidden>{t('table.tree.instructions')}</span>
    {:else if reordering}
        <Suspense><SortableInstructions id={instructions} /></Suspense>
    {/if}
</div>
