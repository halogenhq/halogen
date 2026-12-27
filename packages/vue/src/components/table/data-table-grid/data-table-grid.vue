<script lang="ts">
import { lazyPart } from '@/lib/lazy';

// The rows that move, with the drag and drop, load once the user turns reordering on.
const DataTableReorder = lazyPart(reorderChunk);
const DataTableTreeReorder = lazyPart(treeReorderChunk);
const SortableInstructions = lazyPart(() => import('@/components/fields/sortable/sortable-instructions.vue'));
</script>

<script setup lang="ts">
import type { Column, RecordGroup, RecordVersions, Resource, TableLayout } from '@halogenhq/core';
import {
    groupClass,
    groupSpans,
    summarizers,
    type GroupedRows,
    CELL,
    cellStyles,
    HEAD_SURFACE,
    SELECT,
    type RowRules,
} from '@halogenhq/core/table';
import { computed, inject, shallowRef, useId, useTemplateRef, type ComponentPublicInstance } from 'vue';
import PartSuspense from '@/components/suspense.vue';
import { useRows } from '@/components/table/data-table-cells';
import { useIsOnCard } from '@/components/table/list-frame';
import { ReorderHead, reorderChunk, treeReorderChunk } from '@/components/table/reorder-controls';
import { SELECTION_PLACE } from '@/components/table/selection-place';
import type { GroupProps, ListTableInstance } from '@/components/table/use-list-table';
import type { RecordNesting } from '@/components/table/use-record-tree';
import type { ListRow, RowStateOf } from '@/components/table/use-rows-context';
import { Table, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { cn } from '@/lib/cn';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';
import { usePinnedOffsets, useScrollEdges, useStickyHeader, useTableFit } from '@/lib/use-table-scrolling';
import type { CellLayout } from './cell-layout';
import HeadCell from './head-cell.vue';
import RecordBody from './record-body.vue';
import RowCells from './row-cells.vue';
import ScrollShadow from './scroll-shadow.vue';
import TableSummary from './table-summary.vue';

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

const {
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
} = defineProps<{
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
}>();
const emit = defineEmits<{ table: [element: HTMLTableElement | null] }>();
defineSlots<{ empty?: () => unknown }>();
const rows = useRows();
const t = useTranslator();
const instructions = useId();
const isOnCard = useIsOnCard();
const bar = inject(SELECTION_PLACE);

// Carries the density and the shadows of the columns that scroll.
const frame = useTemplateRef('frame');
const head = shallowRef<HTMLTableSectionElement | null>(null);
const cover = useTemplateRef('cover');
const tableElement = shallowRef<HTMLTableElement | null>(null);
type Drawn = ComponentPublicInstance | Element | null;
const setHead = (drawn: Drawn) => (head.value = elementOf(drawn) as HTMLTableSectionElement | null);
const setTable = (drawn: Drawn) => {
    tableElement.value = elementOf(drawn)?.querySelector<HTMLTableElement>(':scope > table') ?? null;
    emit('table', tableElement.value);
};
const setBar = (element: Drawn) => bar && (bar.place.value = element as HTMLElement | null);

const modelRows = computed(() => table.getRowModel().rows);
const headless = computed(() => !loading && !keepsHeader && modelRows.value.length === 0);
const columns = computed(() => table.getVisibleLeafColumns());
useStickyHeader(tableElement, head, cover);
useScrollEdges(frame, tableElement);
usePinnedOffsets(
    tableElement,
    computed(() => JSON.stringify(pinning)),
);
const fitKey = computed(() =>
    JSON.stringify([
        modelRows.value.map((row) => row.id),
        columns.value.map((column) => column.id),
        layout.columnSizing,
        layout.density,
    ]),
);
useTableFit(tableElement, fitKey, () => rows.reserved.primary);
// The table's last column has nothing to scroll under it, and a shadow past it would make the table scroll.
const startEdge = computed(() => {
    const pinned = table.getStartVisibleLeafColumns();
    return pinned.length < columns.value.length ? pinned.at(-1)?.id : undefined;
});
const endEdge = computed(() => table.getEndVisibleLeafColumns()[0]?.id);
const cellLayout = computed<CellLayout>(() => ({
    schemaColumns,
    recordTitleColumn,
    columns: columns.value,
    columnPinning: pinning,
    columnSizing: layout.columnSizing,
    startEdge: startEdge.value,
    endEdge: endEdge.value,
}));

// A row of summaries keeps each column's alignment and pinned place, on the footer's surface, in the order of the rows'
// cells, which put the pinned columns, as the record actions before the columns, at their edges.
const pinnedOrder = computed(() => [
    ...table.getStartVisibleLeafColumns(),
    ...table.getCenterVisibleLeafColumns(),
    ...table.getEndVisibleLeafColumns(),
]);
const summaryCells = computed(() => {
    const { pinnedProps, cellClass, pinnedClass, cellStyle } = cellStyles(cellLayout.value);
    return pinnedOrder.value.map((column) => ({
        id: column.id,
        props: {
            ...pinnedProps(column),
            class: cn(cellClass(column), pinnedClass(column, 'z-2', 'bg-card')),
            style: cellStyle(column),
        },
    }));
});
// A summary row with no column of its own in view would show its heading alone.
const summarized = computed(() =>
    pinnedOrder.value
        .map((column) => schemaColumns.get(column.id))
        .filter((column): column is Column => column !== undefined && summarizers(column).length > 0),
);

const columnGroups = computed(() => resource.table.columnGroups ?? []);
const isGrouped = (id: string) => columnGroups.value.some((group) => group.columns.includes(id));
const grouped = computed(() => columns.value.some((column) => isGrouped(column.id)));
const headers = computed(
    () => new Map(table.getHeaderGroups()[0]?.headers.map((header) => [header.column.id, header])),
);
const spans = computed(() => groupSpans([...headers.value.keys()], columnGroups.value));
const names = computed(() =>
    [...headers.value.values()].filter(({ column }) => !grouped.value || isGrouped(column.id)),
);
const headed = computed(() => ({ layout: cellLayout.value, levels, grouped: grouped.value }));
const isFirst = (id: string) => !reordering && id === pinnedOrder.value[0]?.id;

const body = computed(() => ({
    resource,
    runs,
    hasRows: modelRows.value.length > 0,
    loading,
    stateOf,
    rowIndexes,
    layout: cellLayout.value,
    groupProps,
    isCollapsed,
    summaryCells: summaryCells.value,
    summarized: summarized.value,
}));
const name = computed(() => resource.table.heading ?? resource.navigationLabel);
const grid = computed(() =>
    nesting
        ? {
              role: 'treegrid',
              'aria-label': name.value,
              tabindex: -1,
              'aria-multiselectable': columns.value.some((column) => column.id === SELECT) || undefined,
          }
        : {},
);
const pinnedTint = (row: ListRow) => rows.tint(row.original, rowIndexes.get(row.id) ?? 0, 'pinned');
</script>

<template>
    <!-- Its own stacking context keeps the pinned cells and the header under the page's top bar. -->
    <div
        ref="frame"
        :data-halogen-density="layout.density"
        :class="
            cn(
                'group/table @container relative isolate overflow-hidden bg-card',
                isOnCard ? 'border-t [--select-padding:1rem]' : 'rounded-xl border',
            )
        "
    >
        <ScrollShadow v-if="!startEdge" side="start" />
        <ScrollShadow v-if="!endEdge" side="end" />
        <div
            v-if="bar?.shows()"
            ref="cover"
            :class="cn('flex border-b px-3 has-[>:empty]:hidden print:hidden', HEAD_SURFACE, headless ? 'h-10' : COVER)"
        >
            <div :ref="setBar" class="flex min-w-0 flex-1" />
        </div>
        <Table
            :ref="setTable"
            :aria-busy="loading"
            v-bind="grid"
            :class="
                cn(CELL_PADDING, ROW_LINES, resource.table.columnBorders && COLUMN_BORDERS, nesting && 'outline-none')
            "
        >
            <!-- Named for assistive technology, and where the focus lands when no row is left to take it. -->
            <caption v-if="!nesting" tabindex="-1" class="sr-only">
                {{ name }}
            </caption>
            <!-- Without a record yet, the empty state stands alone. Each header cell carries the header's offset, layer and
                 surface: WebKit stacks no table section of its own, so a row's pinned or positioned cells would draw over a
                 header that moved as one. -->
            <TableHeader :ref="setHead" data-halogen-table-header="" :hidden="headless" :class="HEADER">
                <TableRow v-if="grouped" class="hover:bg-transparent">
                    <ReorderHead v-if="reordering" :row-span="2" :class="HEAD_SURFACE" />
                    <template v-for="span in spans" :key="span.first">
                        <TableHead
                            v-if="span.group"
                            :colspan="span.columns"
                            scope="colgroup"
                            :class="
                                cn(
                                    CELL,
                                    'h-7 text-xs text-muted-foreground',
                                    HEAD_SURFACE,
                                    groupClass(span.group),
                                    span.group.wrapHeader && 'whitespace-normal',
                                )
                            "
                        >
                            {{ span.group.label }}
                        </TableHead>
                        <HeadCell
                            v-else
                            :header="headers.get(span.first)!"
                            v-bind="headed"
                            :row-span="2"
                            :is-first="isFirst(span.first)"
                        />
                    </template>
                </TableRow>
                <TableRow class="hover:bg-transparent">
                    <ReorderHead v-if="reordering && !grouped" :class="HEAD_SURFACE" />
                    <HeadCell
                        v-for="header in names"
                        :key="header.id"
                        :header="header"
                        v-bind="headed"
                        :is-first="isFirst(header.column.id)"
                    />
                </TableRow>
            </TableHeader>
            <!-- The rows stay as they are while the code that moves them loads, on the first reorder. -->
            <PartSuspense v-if="reordering">
                <DataTableTreeReorder
                    v-if="nesting"
                    v-bind="reordering"
                    :resource="resource"
                    :rows="modelRows"
                    :nesting="nesting"
                    :layout="cellLayout"
                    :tint="pinnedTint"
                    :state-of="stateOf"
                    :instructions="instructions"
                    :class="cn(loading && 'opacity-60 transition-opacity duration-100')"
                />
                <DataTableReorder
                    v-else
                    :resource="resource"
                    :base="reordering.base"
                    :rows="modelRows"
                    :tint="pinnedTint"
                    :state-of="stateOf"
                    :instructions="instructions"
                    :class="cn(loading && 'opacity-60 transition-opacity duration-100')"
                >
                    <template #cells="{ row }">
                        <RowCells :row="row" :layout="cellLayout" :tint="pinnedTint(row)" />
                    </template>
                </DataTableReorder>
                <template #fallback
                    ><RecordBody v-bind="body"
                        ><template #empty><slot name="empty" /></template></RecordBody
                ></template>
                <template #failed
                    ><RecordBody v-bind="body"
                        ><template #empty><slot name="empty" /></template></RecordBody
                ></template>
            </PartSuspense>
            <RecordBody v-else v-bind="body" :on-branch-toggle="nesting?.toggle"
                ><template #empty><slot name="empty" /></template
            ></RecordBody>
            <TableSummary
                v-if="summarized.length > 0 && modelRows.length > 0"
                :cells="summaryCells"
                :schema-columns="schemaColumns"
                :label="resource.pluralModelLabel"
            />
        </Table>
        <span v-if="reordering && nesting" :id="instructions" hidden>{{ t('table.tree.instructions') }}</span>
        <PartSuspense v-else-if="reordering"><SortableInstructions :id="instructions" /></PartSuspense>
    </div>
</template>
