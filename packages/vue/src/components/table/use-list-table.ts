import {
    isReturning,
    MAX_COLUMN_WIDTH,
    MIN_COLUMN_WIDTH,
    type RecordGroup,
    type Records,
    type Resource,
    type ResourceRecord,
    type TableLayout,
    type TableQuery,
} from '@halogenhq/core';
import {
    ACTIONS,
    EXPAND,
    groupId,
    groupRows,
    groupTitle,
    joinGroups,
    MAX_SORT_LEVELS,
    SELECT,
    SELECT_WIDTH,
    shownRecords,
    sortParam,
    type RowRules,
} from '@halogenhq/core/table';
import { createColumnHelper, functionalUpdate, useTable, type SortingState } from '@tanstack/vue-table';
import { computed, h, onBeforeUnmount, onMounted, ref, shallowRef, type ComputedRef, type ShallowRef } from 'vue';
import {
    ActionsCell,
    DataCell,
    ExpandCell,
    SelectPageCheckbox,
    SelectRowCheckbox,
} from '@/components/table/data-table-cells';
import type { ListProps } from '@/components/table/data-table-props';
import type { LayoutUpdate } from '@/components/table/use-table-layout';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { listFeatures, type ClientTable, type ListFeatures } from '@/lib/table-features';

const helper = createColumnHelper<ListFeatures, ResourceRecord>();

// The rest of a long page follows in a render of its own.
const EAGER_ROWS = 20;

export type ListTableInstance = ReturnType<typeof useListTable>['table'];

type Options = {
    resource: ComputedRef<Resource>;
    // The one that the headers show: the query's, or that of the visit on its way.
    sort: () => TableQuery['sort'];
    client?: ClientTable;
    records: ComputedRef<Records>;
    infinite: ComputedRef<boolean>;
    rules: ComputedRef<RowRules>;
    expands: ComputedRef<boolean>;
    layout: ShallowRef<TableLayout>;
    setLayout: (next: LayoutUpdate) => void;
    columnPinning: ComputedRef<{ start: string[]; end: string[] }>;
    // The rows set their selection, expansion and actions aside while they move.
    reordering: ComputedRef<boolean>;
    // The rows of a tree that no closed branch holds.
    open: ComputedRef<ReadonlySet<string> | undefined>;
    // The actions' column stays out while no row of the page has anything to put in it.
    showsActions: ComputedRef<boolean>;
    sortBy: (sort: string | undefined) => void;
};

// A list's TanStack table over the server's records, whose server sorts, searches and pages them, and its rows as the
// page shows them: under their groups, a collapsed group's hidden.
export function useListTable(
    props: Pick<ListProps, 'query' | 'groups'>,
    {
        resource,
        sort,
        client,
        records,
        infinite,
        rules,
        expands,
        layout,
        setLayout,
        columnPinning,
        reordering,
        open,
        showsActions,
        sortBy,
    }: Options,
) {
    const t = useTranslator();
    const panel = usePanel();
    const selectable = computed(() => rules.value.selectable);
    // The column definitions change with the schema alone: what a cell needs of its record besides its value, its link
    // and actions, it reads from `ROW`, so a visit draws the rows it changed without rebuilding the columns.
    const columns = computed(() =>
        helper.columns([
            ...(selectable.value
                ? [
                      helper.display({
                          id: SELECT,
                          size: SELECT_WIDTH,
                          enableHiding: false,
                          header: () => h(SelectPageCheckbox),
                          cell: () => h(SelectRowCheckbox),
                      }),
                  ]
                : []),
            ...(expands.value
                ? [
                      helper.display({
                          id: EXPAND,
                          size: SELECT_WIDTH,
                          enableHiding: false,
                          header: () => h('span', { class: 'sr-only' }, t('table.expand.label')),
                          cell: () => h(ExpandCell),
                      }),
                  ]
                : []),
            ...resource.value.table.columns.map((column) =>
                helper.accessor((row) => row[column.name], {
                    id: column.name,
                    header: column.label,
                    enableSorting: column.sortable,
                    enableHiding: column.toggleable,
                    minSize: MIN_COLUMN_WIDTH,
                    maxSize: MAX_COLUMN_WIDTH,
                    cell: (info) => h(DataCell, { column, value: info.getValue() }),
                }),
            ),
            helper.display({
                id: ACTIONS,
                header: () => h('span', { class: 'sr-only' }, t('table.actions.label')),
                enableHiding: false,
                cell: () => h(ActionsCell),
            }),
        ]),
    );

    const sorting = computed<SortingState>(() => sort().map((level) => ({ id: level.name, desc: level.descending })));
    const columnVisibility = computed(() => ({
        ...layout.value.columnVisibility,
        ...(reordering.value && { [SELECT]: false, [EXPAND]: false }),
        ...((reordering.value || !showsActions.value) && { [ACTIONS]: false }),
    }));
    const state = computed(() => ({
        sorting: sorting.value,
        columnVisibility: columnVisibility.value,
        columnOrder: layout.value.columnOrder,
        columnPinning: columnPinning.value,
        columnSizing: layout.value.columnSizing,
        ...client?.state(props.query),
    }));
    const table = useTable({
        // The options and the state of the features that only a client-side table loads, which every list's types leave
        // out.
        ...client?.options(() => resource.value.table.columns),
        features: client?.features ?? listFeatures,
        columns,
        data: computed(() => records.value.data),
        getRowId: (record: ResourceRecord) => rules.value.key(record),
        // A tree comes in its own order.
        get manualSorting() {
            return !client || !!open.value;
        },
        // A shift-click on a header adds its column to the sort, as the next level.
        enableMultiSort: true,
        maxMultiSortColCount: MAX_SORT_LEVELS,
        // With a default sort, a list the user stops sorting is sorted by default again, so the toggle only flips the
        // direction.
        get enableSortingRemoval() {
            return !resource.value.table.defaultSort;
        },
        state,
        onSortingChange: (updater) => {
            const next = functionalUpdate(updater, sorting.value);
            sortBy(sortParam(next.map((level) => ({ name: level.id, descending: level.desc }))));
        },
        onColumnVisibilityChange: (updater) =>
            setLayout((current) => ({
                ...current,
                columnVisibility: functionalUpdate(updater, current.columnVisibility),
            })),
        onColumnSizingChange: (updater) =>
            setLayout((current) => ({ ...current, columnSizing: functionalUpdate(updater, current.columnSizing) })),
    });

    const rows = computed(() => table.getRowModel().rows);
    // A long page shows its first rows at once, and the rest in a render of their own that doesn't hold the first paint.
    // One that the user came back to shows them all, since its scroll needs every row's height.
    const settled = ref(rows.value.length <= EAGER_ROWS || isReturning());
    let timer: ReturnType<typeof setTimeout> | undefined;
    onMounted(() => (timer = setTimeout(() => (settled.value = true))));
    onBeforeUnmount(() => clearTimeout(timer));
    // A client-side table's pages count the records that its search in the browser leaves, which its rows are.
    const paged = computed(() =>
        client
            ? shownRecords(
                  records.value,
                  rows.value.map((row) => row.original),
              )
            : records.value,
    );
    const toggled = shallowRef<Record<string, boolean>>({});
    const runs = computed(() => {
        const drawn = open.value ? rows.value.filter((row) => open.value?.has(row.id)) : rows.value;
        return groupRows(
            settled.value ? drawn : drawn.slice(0, EAGER_ROWS),
            props.query.group ? (infinite.value ? joinGroups(props.groups) : props.groups) : null,
        );
    });
    const groupSpec = computed(() =>
        (resource.value.table.groups ?? []).find((group) => group.name === props.query.group?.name),
    );
    const isCollapsed = (group: RecordGroup | null) =>
        !!group && (toggled.value[groupId(group)] ?? !!groupSpec.value?.collapsed);
    const shownRows = computed(() => runs.value.flatMap((run) => (isCollapsed(run.group) ? [] : run.rows)));
    return {
        table,
        rows,
        paged,
        runs,
        sorting,
        shownRows,
        rowIndexes: computed(() => new Map(shownRows.value.map((row, index) => [row.id, index]))),
        isCollapsed,
        groupProps: (group: RecordGroup) => ({
            title: groupTitle(group, groupSpec.value, t, panel.value.formattingLocale),
            collapsible: !!groupSpec.value?.collapsible,
            collapsed: isCollapsed(group),
            onToggle: () => (toggled.value = { ...toggled.value, [groupId(group)]: !isCollapsed(group) }),
        }),
    };
}

export type GroupProps = ReturnType<ReturnType<typeof useListTable>['groupProps']>;
