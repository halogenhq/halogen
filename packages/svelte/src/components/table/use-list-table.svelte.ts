import {
    isReturning,
    MAX_COLUMN_WIDTH,
    MIN_COLUMN_WIDTH,
    type RecordGroup,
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
import {
    createColumnHelper,
    createTable,
    functionalUpdate,
    renderComponent,
    type SortingState,
} from '@tanstack/svelte-table';
import { onMount, untrack } from 'svelte';
import {
    ActionsCell,
    DataCell,
    ExpandCell,
    HiddenHead,
    SelectPageCheckbox,
    SelectRowCheckbox,
} from '@/components/table/data-table-cells';
import type { ListProps } from '@/components/table/data-table-props';
import type { LayoutUpdate } from '@/components/table/use-table-layout.svelte';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context.svelte';
import { listFeatures, type ClientTable, type ListFeatures } from '@/lib/table-features';

const helper = createColumnHelper<ListFeatures, ResourceRecord>();

// The rest of a long page follows in a render of its own.
const EAGER_ROWS = 20;

export type ListTableInstance = ReturnType<typeof useListTable>['table'];

type Options = {
    readonly resource: Resource;
    // The one that the headers show: the query's, or that of the visit on its way.
    readonly sort: TableQuery['sort'];
    client: ClientTable | undefined;
    readonly infinite: boolean;
    readonly rules: RowRules;
    readonly expands: boolean;
    readonly layout: TableLayout;
    setLayout: (next: LayoutUpdate) => void;
    readonly columnPinning: { start: string[]; end: string[] };
    // The rows set their selection, expansion and actions aside while they move.
    readonly reordering: boolean;
    // The rows of a tree that no closed branch holds.
    readonly open: ReadonlySet<string> | undefined;
    // The actions' column stays out while no row of the page has anything to put in it.
    readonly showsActions: boolean;
    sortBy: (sort: string | undefined) => void;
};

// A list's TanStack table over the server's records, whose server sorts, searches and pages them, and its rows as the
// page shows them: under their groups, a collapsed group's hidden.
export function useListTable(list: Pick<ListProps, 'records' | 'query' | 'groups'>, options: Options) {
    const t = useTranslator();
    const panel = usePanel();
    const { client, setLayout, sortBy } = options;
    const selectable = $derived(options.rules.selectable);
    const expands = $derived(options.expands);
    // The column definitions change with the schema alone: what a cell needs of its record besides its value, its link
    // and actions, it reads from `ROW`, so a visit draws the rows it changed without rebuilding the columns.
    const columns = $derived(
        helper.columns([
            ...(selectable
                ? [
                      helper.display({
                          id: SELECT,
                          size: SELECT_WIDTH,
                          enableHiding: false,
                          header: () => renderComponent(SelectPageCheckbox),
                          cell: () => renderComponent(SelectRowCheckbox),
                      }),
                  ]
                : []),
            ...(expands
                ? [
                      helper.display({
                          id: EXPAND,
                          size: SELECT_WIDTH,
                          enableHiding: false,
                          header: () => renderComponent(HiddenHead, { label: t('table.expand.label') }),
                          cell: () => renderComponent(ExpandCell),
                      }),
                  ]
                : []),
            ...options.resource.table.columns.map((column) =>
                helper.accessor((row) => row[column.name], {
                    id: column.name,
                    header: column.label,
                    enableSorting: column.sortable,
                    enableHiding: column.toggleable,
                    minSize: MIN_COLUMN_WIDTH,
                    maxSize: MAX_COLUMN_WIDTH,
                    // `getValue()` reads the table's options, which every sort sets anew, and would draw each cell again.
                    cell: ({ row }) => renderComponent(DataCell, { column, value: row.original[column.name] }),
                }),
            ),
            helper.display({
                id: ACTIONS,
                header: () => renderComponent(HiddenHead, { label: t('table.actions.label') }),
                enableHiding: false,
                cell: () => renderComponent(ActionsCell),
            }),
        ]),
    );

    const sorting = $derived<SortingState>(options.sort.map((level) => ({ id: level.name, desc: level.descending })));
    const columnVisibility = $derived({
        ...options.layout.columnVisibility,
        ...(options.reordering && { [SELECT]: false, [EXPAND]: false }),
        ...(!options.reordering && !options.showsActions && { [ACTIONS]: false }),
    });
    const state = $derived({
        sorting,
        columnVisibility,
        columnOrder: options.layout.columnOrder,
        columnPinning: options.columnPinning,
        columnSizing: options.layout.columnSizing,
        ...client?.state(list.query),
    });
    const table = createTable({
        // The options and the state of the features that only a client-side table loads, which every list's types leave
        // out.
        ...client?.options(() => options.resource.table.columns),
        features: client?.features ?? listFeatures,
        get columns() {
            return columns;
        },
        get data() {
            return list.records.data;
        },
        getRowId: (record: ResourceRecord) => options.rules.key(record),
        // A tree comes in its own order.
        get manualSorting() {
            return !client || !!options.open;
        },
        // A shift-click on a header adds its column to the sort, as the next level.
        enableMultiSort: true,
        maxMultiSortColCount: MAX_SORT_LEVELS,
        // With a default sort, a list the user stops sorting is sorted by default again, so the toggle only flips the
        // direction.
        get enableSortingRemoval() {
            return !options.resource.table.defaultSort;
        },
        get state() {
            return state;
        },
        onSortingChange: (updater) => {
            const next = functionalUpdate(updater, sorting);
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

    const rows = $derived(table.getRowModel().rows);
    // A long page shows its first rows at once, and the rest in a render of their own that doesn't hold the first
    // paint. One that the user came back to shows them all, since its scroll needs every row's height.
    let settled = $state(untrack(() => rows.length <= EAGER_ROWS || isReturning()));
    onMount(() => {
        const timer = setTimeout(() => (settled = true));
        return () => clearTimeout(timer);
    });
    // A client-side table's pages count the records that its search in the browser leaves, which its rows are.
    const paged = $derived(
        client
            ? shownRecords(
                  list.records,
                  rows.map((row) => row.original),
              )
            : list.records,
    );
    let toggled = $state.raw<Record<string, boolean>>({});
    const drawn = $derived(options.open ? rows.filter((row) => options.open?.has(row.id)) : rows);
    const runs = $derived(
        groupRows(
            settled ? drawn : drawn.slice(0, EAGER_ROWS),
            list.query.group ? (options.infinite ? joinGroups(list.groups) : list.groups) : null,
        ),
    );
    const groupSpec = $derived(
        (options.resource.table.groups ?? []).find((group) => group.name === list.query.group?.name),
    );
    const isCollapsed = (group: RecordGroup | null) => !!group && (toggled[groupId(group)] ?? !!groupSpec?.collapsed);
    const shownRows = $derived(runs.flatMap((run) => (isCollapsed(run.group) ? [] : run.rows)));
    const rowIndexes = $derived(new Map(shownRows.map((row, index) => [row.id, index])));
    return {
        table,
        get rows() {
            return rows;
        },
        get paged() {
            return paged;
        },
        get runs() {
            return runs;
        },
        get shownRows() {
            return shownRows;
        },
        get rowIndexes() {
            return rowIndexes;
        },
        isCollapsed,
        groupProps: (group: RecordGroup) => ({
            title: groupTitle(group, groupSpec, t, panel.current.formattingLocale),
            collapsible: !!groupSpec?.collapsible,
            collapsed: isCollapsed(group),
            onToggle: () => (toggled = { ...toggled, [groupId(group)]: !isCollapsed(group) }),
        }),
    };
}

export type GroupProps = ReturnType<ReturnType<typeof useListTable>['groupProps']>;
