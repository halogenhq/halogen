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
import { createColumnHelper, functionalUpdate, useTable, type SortingState } from '@tanstack/react-table';
import { useCallback, useDeferredValue, useMemo, useState, type Dispatch, type SetStateAction } from 'react';
import {
    ActionsCell,
    DataCell,
    ExpandCell,
    SelectPageCheckbox,
    SelectRowCheckbox,
} from '@/components/table/data-table-cells';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { listFeatures, type ClientTable, type ListFeatures } from '@/lib/table-features';

const helper = createColumnHelper<ListFeatures, ResourceRecord>();

const NO_CLIENT = { options: {}, state: {} };

// The rest of a long page follows in a render of its own (React's deferred value).
const EAGER_ROWS = 20;

export type ListTable = ReturnType<typeof useListTable>['table'];

type Options = {
    resource: Resource;
    records: Records;
    query: TableQuery;
    // The one that the headers show: the query's, or that of the visit on its way.
    sort: TableQuery['sort'];
    groups?: RecordGroup[] | null;
    client?: ClientTable;
    infinite: boolean;
    rules: RowRules;
    expands: boolean;
    layout: TableLayout;
    setLayout: Dispatch<SetStateAction<TableLayout>>;
    columnPinning: { start: string[]; end: string[] };
    // The rows set their selection and expansion aside while they move, and their actions for the menu that moves them.
    reordering: boolean;
    // The rows of a tree that no closed branch holds.
    open: ReadonlySet<string> | undefined;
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
    sort,
    groups,
    client,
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
}: Options) {
    const t = useTranslator();
    const panel = usePanel();
    const { key, selectable } = rules;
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
                              header: () => <SelectPageCheckbox />,
                              cell: () => <SelectRowCheckbox />,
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
        () => sort.map((level) => ({ id: level.name, desc: level.descending })),
        [sort],
    );
    const columnVisibility = useMemo(
        () => ({
            ...layout.columnVisibility,
            ...(reordering && { [SELECT]: false, [EXPAND]: false }),
            ...(!reordering && !showsActions && { [ACTIONS]: false }),
        }),
        [layout.columnVisibility, reordering, showsActions],
    );
    // A client-side table's options and state of the features that only it loads, which every list's types leave out.
    const { options: clientOptions, state: clientState } = useMemo(
        () => client?.table(resource.table.columns, query) ?? NO_CLIENT,
        [client, resource.table.columns, query],
    );
    const table = useTable({
        ...clientOptions,
        features: client?.features ?? listFeatures,
        columns,
        data: records.data,
        getRowId: key,
        // A tree comes in its own order.
        manualSorting: !client || !!open,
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
    });

    const rows = table.getRowModel().rows;
    // A long page shows its first rows at once, and the rest in a render of their own that doesn't hold the first paint.
    // React renders again after any initial value, so a short page has none, and nor has one that the user came back to,
    // whose scroll needs every row's height.
    const [returns] = useState(isReturning);
    const settled = useDeferredValue(true, rows.length > EAGER_ROWS && !returns ? false : undefined);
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
    const [toggled, setToggled] = useState<Record<string, boolean>>({});
    const runs = useMemo(() => {
        const drawn = open ? rows.filter((row) => open.has(row.id)) : rows;
        return groupRows(
            settled ? drawn : drawn.slice(0, EAGER_ROWS),
            query.group ? (infinite ? joinGroups(groups) : groups) : null,
        );
    }, [settled, rows, open, query.group, infinite, groups]);
    const groupSpec = (resource.table.groups ?? []).find((group) => group.name === query.group?.name);
    const startsCollapsed = !!groupSpec?.collapsed;
    const isCollapsed = useCallback(
        (group: RecordGroup | null) => !!group && (toggled[groupId(group)] ?? startsCollapsed),
        [toggled, startsCollapsed],
    );
    const shownRows = useMemo(
        () => runs.flatMap((run) => (isCollapsed(run.group) ? [] : run.rows)),
        [runs, isCollapsed],
    );
    const rowIndexes = useMemo(() => new Map(shownRows.map((row, index) => [row.id, index])), [shownRows]);
    return {
        table,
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
            onToggle: () => setToggled((current) => ({ ...current, [groupId(group)]: !isCollapsed(group) })),
        }),
    };
}
