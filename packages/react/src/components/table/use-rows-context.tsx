import {
    cellState,
    colorClass,
    recordUrl,
    type ActionItem,
    type ContainerSize,
    type RecordActionStates,
    type RecordVersions,
    type Records,
    type Resource,
    type ResourceRecord,
} from '@halogenhq/core';
import { ROW_PROPS } from '@halogenhq/core/table';
import type { Row } from '@tanstack/react-table';
import { useCallback, useLayoutEffect, useMemo, useRef, type ReactNode, type RefObject } from 'react';
import { actionsOf, menusOf } from '@/components/actions/action-group-menu';
import type { ActionRunner } from '@/components/actions/action-runner';
import {
    actionUrl,
    isShown,
    recordActionRun,
    RowActions,
    RowMenuItems,
    rowSlots,
    type SelectedRecords,
} from '@/components/actions/record-actions';
import { RenderHook } from '@/components/render-hook';
import {
    forwardToRowLink,
    isRowClick,
    recordColor,
    WithSelected,
    type RowsContextValue,
    type RowState,
} from '@/components/table/data-table-cells';
import type { EmbeddedTable } from '@/components/table/data-table';
import type { RowRules } from '@/components/table/use-row-target';
import type { useRowExpansion } from '@/components/table/use-row-expansion';
import { isNoneSelected, type BulkSelection, type SelectionTable } from '@/hooks/use-bulk-selection';
import { useRowKeyBindings } from '@/hooks/use-key-bindings';
import { useTranslator } from '@/lib/i18n';
import type { ListFeatures } from '@/lib/table-features';

const ROW_ACTIONS_LABELED_FROM: ContainerSize = '4xl';

const NO_STATES: RecordActionStates[string] = {};

type ListRow = Row<ListFeatures, ResourceRecord>;

export type RowStateOf = (row: ListRow) => RowState;

type Options = {
    // The list's element, which the shortcuts of its rows look for the focus in.
    list: RefObject<HTMLElement | null>;
    resource: Resource;
    records: Records;
    recordActions: RecordActionStates;
    recordVersions: RecordVersions;
    // The resource's address, which its records' are under, and the list's own.
    base: string;
    listBase: string;
    panelPath: string;
    embedded?: EmbeddedTable;
    runner: ActionRunner;
    table: SelectionTable;
    selection: BulkSelection;
    shownRows: ListRow[];
    linkColumns: string[];
    title: string | undefined;
    // A card's links take the focus themselves, since a card has no row to take it.
    cards: boolean;
    infinite: boolean;
    rules: RowRules;
    expansion: ReturnType<typeof useRowExpansion>;
    hasRowHooks: boolean;
    // The rows move by their handles, and set what a click on them does aside.
    reordering: boolean;
    // Previews the record whose route key is given in the View modal.
    onPreview: (key: string) => void;
};

// What a list's rows share, which keeps its identity while a visit changes the records alone, and what each row shows
// of its record, which the row compares with what it showed. What the rows only call as the user acts reads the latest
// render's.
export function useRowsContext({
    list,
    resource,
    records,
    recordActions,
    recordVersions,
    base,
    listBase,
    panelPath,
    embedded,
    runner,
    table,
    selection,
    shownRows,
    linkColumns,
    title,
    cards,
    infinite,
    rules,
    expansion,
    hasRowHooks,
    reordering,
    onPreview,
}: Options): { rows: RowsContextValue; stateOf: RowStateOf } {
    const t = useTranslator();
    const runnerFor = (record: ResourceRecord) => embedded?.runnerFor(record) ?? runner;
    const current = { runnerFor, selection, shownRows, onPreview, versions: recordVersions };
    const latest = useRef(current);
    useLayoutEffect(() => {
        latest.current = current;
    });

    const tableActions = useMemo(() => actionsOf(resource.table.recordActions), [resource.table.recordActions]);
    const stateOf = (row: ListRow): RowState => {
        const record = row.original;
        const url = embedded?.recordUrl(record) ?? recordUrl(base, resource, record);
        const actions = (!reordering && recordActions[row.id]) || NO_STATES;
        const canSelect = row.getCanSelect();
        const { running } = runnerFor(record);
        return {
            key: row.id,
            record,
            url,
            target: reordering ? null : rules.rowTarget(record),
            actions,
            running: tableActions.some((action) => actionUrl(action, actions, url) === running) ? running : null,
            canSelect,
            canUpdate: !reordering && !embedded && resource.table.readOnly !== true && rules.allows(record, 'update'),
            clicks: !reordering && rules.clicks(record, canSelect),
            expanded: !!expansion.expanded[row.id],
        };
    };

    // A row's actions with an icon show it alone, with their label as its name and tooltip, until the table is as wide
    // as `ROW_ACTIONS_LABELED_FROM`, unless they set where their labels show themselves.
    const rowItems = useMemo(
        () =>
            resource.table.recordActions.map((item): ActionItem =>
                'group' in item ? item : { ...item, labeledFrom: item.labeledFrom ?? ROW_ACTIONS_LABELED_FROM },
            ),
        [resource.table.recordActions],
    );
    // The rows' actions take the same slots on every row, which a slot keeps that any row of the page fills. Edit and
    // View only show inline where no row opens its record, as in a table without a record URL.
    const rowsOpenRecords = records.data.some((record) => rules.rowTarget(record) !== null);
    const slots = useMemo(() => rowSlots(rowItems, rowsOpenRecords), [rowItems, rowsOpenRecords]);
    const menus = useMemo(() => [slots.primary, slots.menu].flatMap((item) => (item ? menusOf(item) : [])), [slots]);
    const fills = (item: ActionItem | undefined) =>
        !!item && records.data.some((record) => isShown(item, recordActions[rules.key(record)] ?? NO_STATES));
    const hasPrimary = fills(slots.primary);
    const hasMenu = fills(slots.menu);
    const { expands, expandToggle, expansion: expansionOf, toggleExpanded } = expansion;
    const tableProp = embedded?.prop;
    const selectedRows = table.atoms.rowSelection;
    const withoutLinks = !!embedded?.choosing;
    const choosesOne = embedded?.choosing?.multiple === false;

    const runOf = useCallback(
        ({ actions, record, url, running }: RowState, selected?: SelectedRecords) => {
            const runner: ActionRunner = {
                run: (...args) => latest.current.runnerFor(record).run(...args),
                running,
                modal: null,
            };
            return { items: rowItems, states: actions, resource, record, recordUrl: url, runner, selected, tableProp };
        },
        [rowItems, resource, tableProp],
    );
    // Those that any row shows.
    const keyed = tableActions.filter(
        ({ name, keyBindings }) =>
            keyBindings && records.data.some((record) => recordActions[rules.key(record)]?.[name]),
    );
    useRowKeyBindings(keyed, list, (key) => {
        const row = shownRows.find(({ id }) => id === key);
        const selected = { isEmpty: isNoneSelected(selectedRows.get()), keys: () => Object.keys(selectedRows.get()) };
        return row ? recordActionRun(runOf(stateOf(row), selected), t) : null;
    });

    const rows = useMemo((): RowsContextValue => {
        const toggleRow = (key: string) => latest.current.selection.toggleRow(key);
        const readsSelection = tableActions.some((action) => action.selectedRecordsField);
        const withSelected = (shown: (selected?: SelectedRecords) => ReactNode) =>
            readsSelection ? <WithSelected>{shown}</WithSelected> : shown();
        const recordClick = resource.table.recordClick ?? 'page';
        return {
            selection: selectedRows,
            selectRow: (key, isSelected, range) =>
                latest.current.selection.toggle(
                    key,
                    isSelected,
                    range,
                    latest.current.shownRows.filter((row) => row.getCanSelect()).map((row) => row.id),
                ),
            toggleRow,
            selectPage: choosesOne ? null : (isSelected) => latest.current.selection.togglePage(isSelected),
            linkColumns,
            title,
            withoutLinks,
            panelPath,
            focusableLinks: cards,
            newTab: resource.table.openRecordUrlInNewTab === true,
            columnAction: (row, name, selected) => {
                const action = tableActions.find((candidate) => candidate.name === name);
                const { states, run } = recordActionRun(runOf(row, selected), t);
                if (!action || !states[name] || states[name].disabled) return null;
                return { label: action.label, run: (trigger) => run(action, trigger) };
            },
            readsSelection: (name) => !!tableActions.find((action) => action.name === name)?.selectedRecordsField,
            edit: (row, column) => {
                if (!row.canUpdate || cellState(row.record, column.name)?.disabled === true) return null;
                return {
                    url: `${recordUrl(listBase, resource, row.record)}/columns/${encodeURIComponent(column.name)}`,
                    optionsUrl: `${listBase}/columns/${encodeURIComponent(column.name)}/options`,
                    slug: resource.slug,
                    keyName: resource.recordRouteKeyName,
                    key: row.key,
                    // A write that waited for another sends the version that the latest visit brought.
                    version: () => latest.current.versions[row.key],
                    // A reload of every page that the list joined would lose its scroll, so the write reloads its row.
                    only: infinite ? ROW_PROPS : undefined,
                };
            },
            expandToggle,
            actions: (row, inline) => {
                const actions = withSelected((selected) => (
                    <RowActions
                        {...runOf(row, selected)}
                        view="link"
                        slots={slots}
                        reserved={{ primary: hasPrimary, menu: hasMenu }}
                        inline={inline}
                    />
                ));
                if (!hasRowHooks) return actions;
                return (
                    <div className="flex items-center justify-end gap-3">
                        <RenderHook hook="tableRecordActionsBefore" recordKey={row.key} />
                        {actions}
                        <RenderHook hook="tableRecordActionsAfter" recordKey={row.key} />
                    </div>
                );
            },
            menus,
            menuItems: (row, group, trigger) =>
                withSelected((selected) => <RowMenuItems {...runOf(row, selected)} group={group} trigger={trigger} />),
            expands,
            expansion: expansionOf,
            tint: (record, index) => {
                const color = recordColor(record);
                if (color) return colorClass(color, 'tint');
                return resource.table.striped && index % 2 === 1 ? 'bg-inset' : undefined;
            },
            click: (event, row) => {
                if (recordClick === 'page') return forwardToRowLink(event);
                if (event.type !== 'click' || !isRowClick(event) || !row.clicks) return;
                if (recordClick === 'select') toggleRow(row.key);
                else if (recordClick === 'expand') toggleExpanded(row.key);
                else latest.current.onPreview(row.key);
            },
        };
    }, [
        selectedRows,
        resource,
        tableActions,
        runOf,
        listBase,
        linkColumns,
        title,
        withoutLinks,
        choosesOne,
        panelPath,
        cards,
        t,
        infinite,
        expands,
        expandToggle,
        expansionOf,
        toggleExpanded,
        slots,
        menus,
        hasPrimary,
        hasMenu,
        hasRowHooks,
    ]);
    return { rows, stateOf };
}
