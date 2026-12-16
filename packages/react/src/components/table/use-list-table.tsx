import {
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
    groupId,
    groupRows,
    groupTitle,
    joinGroups,
    MAX_SORT_LEVELS,
    shownRecords,
    sortParam,
} from '@halogenhq/core/table';
import {
    createColumnHelper,
    functionalUpdate,
    useTable,
    type SortingState,
    type TableState,
} from '@tanstack/react-table';
import { useDeferredValue, useMemo, useState, type Dispatch, type SetStateAction } from 'react';
import {
    ACTIONS,
    ActionsCell,
    DataCell,
    EXPAND,
    ExpandCell,
    SELECT,
    SELECT_WIDTH,
    SelectPageCheckbox,
    SelectRowCheckbox,
} from '@/components/table/data-table-cells';
import type { RowRules } from '@/components/table/use-row-target';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { listFeatures, type ClientTable, type ListFeatures } from '@/lib/table-features';

const helper = createColumnHelper<ListFeatures, ResourceRecord>();

const NO_CLIENT = { options: {}, state: {} };

// The rest of a long page follows in a render of its own (React's deferred value).
const EAGER_ROWS = 20;

// What renders the list as it changes: its rows and the selection's bar subscribe to the selected rows themselves.
function withoutSelection(table: TableState<ListFeatures>) {
    const { rowSelection: _, ...state } = table;
    return state;
}

export type ListTable = ReturnType<typeof useListTable>['table'];

type Options = {
    resource: Resource;
    records: Records;
    query: TableQuery;
    groups?: RecordGroup[] | null;
    client?: ClientTable;
    infinite: boolean;
    rules: RowRules;
    expands: boolean;
    layout: TableLayout;
    setLayout: Dispatch<SetStateAction<TableLayout>>;
    columnPinning: { start: string[]; end: string[] };
    // The rows set their selection, expansion and actions aside while they move.
    reordering: boolean;
    // The actions' column stays out while no row of the page has anything to put in it.
    showsActions: boolean;
    sortBy: (sort: string | undefined) => void;
};

// A list's TanStack table over the server's records, whose server sorts, searches and pages them, and its rows as the
// page shows them: under their groups, a collapsed group's hidden.
export function useListTable({
    resource,
    records,
    query,
    groups,
    client,
    infinite,
    rules,
    expands,
    layout,
    setLayout,
    columnPinning,
    reordering,
    showsActions,
    sortBy,
}: Options) {
    const t = useTranslator();
    const panel = usePanel();
    const { key, isSelectable, selectable } = rules;
    // The column definitions change with the schema alone: what a cell needs of its record besides its value, its link
    // and actions, it reads from `RowContext`, so a visit renders the rows it changed without rebuilding the columns.
    const columns = useMemo(
        () =>
            helper.columns([
                ...(selectable
                    ? [
                          helper.display({
                              id: SELECT,
                              size: SELECT_WIDTH,
                              enableHiding: false,
                              header: ({ table }) => <SelectPageCheckbox table={table} />,
                              cell: ({ row }) => row.getCanSelect() && <SelectRowCheckbox />,
                          }),
                      ]
                    : []),
                ...(expands
                    ? [
                          helper.display({
                              id: EXPAND,
                              size: SELECT_WIDTH,
                              enableHiding: false,
                              header: () => <span className="sr-only">{t('table.expand.label')}</span>,
                              cell: () => <ExpandCell />,
                          }),
                      ]
                    : []),
                ...resource.table.columns.map((column) =>
                    helper.accessor((row) => row[column.name], {
                        id: column.name,
                        header: column.label,
                        enableSorting: column.sortable,
                        enableHiding: column.toggleable,
                        minSize: MIN_COLUMN_WIDTH,
                        maxSize: MAX_COLUMN_WIDTH,
                        cell: (info) => <DataCell column={column} value={info.getValue()} />,
                    }),
                ),
                helper.display({
                    id: ACTIONS,
                    header: () => <span className="sr-only">{t('table.actions.label')}</span>,
                    enableHiding: false,
                    cell: () => <ActionsCell />,
                }),
            ]),
        [resource.table.columns, selectable, expands, t],
    );

    // TanStack compares a slice of its state by identity, and draws every cell anew as the columns' change.
    const sorting = useMemo<SortingState>(
        () => query.sort.map((level) => ({ id: level.name, desc: level.descending })),
        [query.sort],
    );
    const columnVisibility = useMemo(
        () => ({
            ...layout.columnVisibility,
            ...(reordering && { [SELECT]: false, [EXPAND]: false }),
            ...((reordering || !showsActions) && { [ACTIONS]: false }),
        }),
        [layout.columnVisibility, reordering, showsActions],
    );
    // A client-side table's options and state of the features that only it loads, which every list's types leave out.
    const { options: clientOptions, state: clientState } = useMemo(
        () => client?.table(resource.table.columns, query) ?? NO_CLIENT,
        [client, resource.table.columns, query],
    );
    const table = useTable(
        {
            ...clientOptions,
            features: client?.features ?? listFeatures,
            columns,
            data: records.data,
            getRowId: key,
            enableRowSelection: (row) => isSelectable(row.original),
            manualSorting: !client,
            // A shift-click on a header adds its column to the sort, as the next level.
            enableMultiSort: true,
            maxMultiSortColCount: MAX_SORT_LEVELS,
            // With a default sort, a list the user stops sorting is sorted by default again, so the toggle only flips the
            // direction.
            enableSortingRemoval: !resource.table.defaultSort,
            state: {
                sorting,
                columnVisibility,
                columnOrder: layout.columnOrder,
                columnPinning,
                columnSizing: layout.columnSizing,
                ...clientState,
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
        },
        withoutSelection,
    );

    const rows = table.getRowModel().rows;
    // A long page shows its first rows at once, and the rest in a render of their own that doesn't hold the first paint.
    // React renders again after any initial value, so a short page has none.
    const settled = useDeferredValue(true, rows.length > EAGER_ROWS ? false : undefined);
    // A client-side table's pages count the records that its search in the browser leaves, which its rows are.
    const paged = useMemo(
        () =>
            client
                ? shownRecords(
                      records,
                      rows.map((row) => row.original),
                  )
                : records,
        [client, records, rows],
    );
    const [collapsed, setCollapsed] = useState<Record<string, boolean>>({});
    const runs = useMemo(
        () =>
            groupRows(
                settled ? rows : rows.slice(0, EAGER_ROWS),
                query.group ? (infinite ? joinGroups(groups) : groups) : null,
            ),
        [settled, rows, query.group, infinite, groups],
    );
    const isCollapsed = (group: RecordGroup | null) => !!group && !!collapsed[groupId(group)];
    const shownRows = useMemo(
        () => runs.flatMap((run) => (run.group && collapsed[groupId(run.group)] ? [] : run.rows)),
        [runs, collapsed],
    );
    const rowIndexes = useMemo(() => new Map(shownRows.map((row, index) => [row.id, index])), [shownRows]);
    const groupSpec = (resource.table.groups ?? []).find((group) => group.name === query.group?.name);
    return {
        table,
        sorting,
        rows,
        paged,
        runs,
        shownRows,
        rowIndexes,
        isCollapsed,
        groupProps: (group: RecordGroup) => ({
            title: groupTitle(group, groupSpec, t, panel.formattingLocale),
            collapsible: !!groupSpec?.collapsible,
            collapsed: isCollapsed(group),
            onToggle: () => setCollapsed((current) => ({ ...current, [groupId(group)]: !current[groupId(group)] })),
        }),
    };
}
