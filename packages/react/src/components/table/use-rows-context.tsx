import {
    cellState,
    colorClass,
    recordTitle,
    recordUrl,
    type ActionItem,
    type ContainerSize,
    type RecordActionStates,
    type RecordVersions,
    type Records,
    type Resource,
    type ResourceRecord,
} from '@halogenhq/core';
import { actionUrl, actionsOf } from '@halogenhq/core/action-run';
import { ROW_PROPS, type Selection } from '@halogenhq/core/table';
import type { Row } from '@tanstack/react-table';
import { useCallback, useLayoutEffect, useMemo, useRef, type ReactNode, type RefObject } from 'react';
import { menusOf } from '@/components/actions/action-group-menu';
import type { ActionRunner } from '@/components/actions/action-runner';
import {
    isShown,
    recordActionRun,
    RowActions,
    RowMenuItems,
    foldedSlots,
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
import type { EmbeddedTable } from '@/components/table/data-table-props';
import type { RowRules } from '@/components/table/use-row-target';
import type { useRowExpansion } from '@/components/table/use-row-expansion';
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
    // The list's query, which the links to its records carry.
    carried: string | undefined;
    panelPath: string;
    embedded?: EmbeddedTable;
    runner: ActionRunner;
    selection: Selection;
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
    carried,
    panelPath,
    embedded,
    runner,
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
    const selectableRows = () => shownRows.filter((row) => rules.isSelectable(row.original)).map((row) => row.id);
    const current = { runnerFor, selectableRows, onPreview, versions: recordVersions };
    const latest = useRef(current);
    useLayoutEffect(() => {
        latest.current = current;
    });

    const tableActions = useMemo(() => actionsOf(resource.table.recordActions), [resource.table.recordActions]);
    const stateOf = (row: ListRow): RowState => {
        const record = row.original;
        const url = embedded?.recordUrl(record) ?? recordUrl(base, resource, record);
        const actions = (!reordering && recordActions[row.id]) || NO_STATES;
        const canSelect = rules.isSelectable(record);
        const { running } = runnerFor(record);
        return {
            key: row.id,
            record,
            title: recordTitle(resource, record),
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
    const folded = useMemo(() => foldedSlots(slots), [slots]);
    const menus = useMemo(() => {
        const items = [slots.primary, slots.menu, folded.menu].filter((item) => item !== undefined);
        return [...new Set(items.flatMap(menusOf))];
    }, [slots, folded]);
    const fills = (item: ActionItem | undefined) =>
        !!item && records.data.some((record) => isShown(item, recordActions[rules.key(record)] ?? NO_STATES));
    const hasPrimary = fills(slots.primary);
    const hasMenu = fills(slots.menu);
    const hasFoldedMenu = fills(folded.menu);
    const { expands, expandToggle, expansion: expansionOf, toggleExpanded } = expansion;
    const tableProp = embedded?.prop;
    const withoutLinks = !!embedded?.choosing;
    const choosesOne = embedded?.choosing?.multiple === false;

    const runOf = useCallback(
        ({ actions, record, url, running }: RowState, selected?: SelectedRecords) => {
            const runner: ActionRunner = {
                run: (...args) => latest.current.runnerFor(record).run(...args),
                running,
                modal: null,
            };
            return {
                items: rowItems,
                states: actions,
                resource,
                record,
                recordUrl: url,
                list: carried,
                runner,
                selected,
                tableProp,
            };
        },
        [rowItems, resource, carried, tableProp],
    );
    // Those that any row shows.
    const keyed = tableActions.filter(
        ({ name, keyBindings }) =>
            keyBindings && records.data.some((record) => recordActions[rules.key(record)]?.[name]),
    );
    useRowKeyBindings(keyed, list, (key) => {
        const row = shownRows.find(({ id }) => id === key);
        const { keys } = selection.getSnapshot();
        const selected = { isEmpty: keys.size === 0, keys: () => [...keys] };
        return row ? recordActionRun(runOf(stateOf(row), selected), t) : null;
    });

    const rows = useMemo((): RowsContextValue => {
        const readsSelection = tableActions.some((action) => action.selectedRecordsField);
        const withSelected = (shown: (selected?: SelectedRecords) => ReactNode) =>
            readsSelection ? <WithSelected>{shown}</WithSelected> : shown();
        const recordClick = resource.table.recordClick ?? 'page';
        return {
            selection,
            selectRow: (key, isSelected, range) =>
                selection.toggle(key, isSelected, range ? latest.current.selectableRows() : undefined),
            choosesOne,
            linkColumns,
            title,
            withoutLinks,
            panelPath,
            focusableLinks: cards,
            columnAction: (row, name, selected) => {
                const action = tableActions.find((candidate) => candidate.name === name);
                const { states, run } = recordActionRun(runOf(row, selected), t);
                if (!action || !states[name] || states[name].disabled) return null;
                return { label: action.label, run: (trigger) => run(action, trigger) };
            },
            readsSelection: (name) => !!tableActions.find((action) => action.name === name)?.selectedRecordsField,
            edit: (row, column) => {
                if (!row.canUpdate || cellState(row.record, column)?.disabled === true) return null;
                return {
                    url: `${recordUrl(listBase, resource, row.record)}/columns/${encodeURIComponent(column)}`,
                    optionsUrl: `${listBase}/columns/${encodeURIComponent(column)}/options`,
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
            actions: (row, place) => {
                const isFolded = place === 'folded';
                const actions = withSelected((selected) => (
                    <RowActions
                        {...runOf(row, selected)}
                        view="link"
                        slots={isFolded ? folded : slots}
                        reserved={{ primary: hasPrimary, menu: isFolded ? hasFoldedMenu : hasMenu }}
                        inline={place === 'inline'}
                        only={place === 'primary' || place === 'menu' ? place : undefined}
                    />
                ));
                if (!hasRowHooks || place === 'primary') return actions;
                return (
                    <div className="flex items-center justify-end gap-1">
                        <RenderHook hook="tableRecordActionsBefore" recordKey={row.key} />
                        {actions}
                        <RenderHook hook="tableRecordActionsAfter" recordKey={row.key} />
                    </div>
                );
            },
            hooks: (row) =>
                hasRowHooks && (
                    <div className="flex items-center justify-end gap-1">
                        <RenderHook hook="tableRecordActionsBefore" recordKey={row.key} />
                        <RenderHook hook="tableRecordActionsAfter" recordKey={row.key} />
                    </div>
                ),
            hasPrimaryAction: hasPrimary,
            menus,
            menuItems: (row, group, trigger) =>
                withSelected((selected) => <RowMenuItems {...runOf(row, selected)} group={group} trigger={trigger} />),
            expands,
            expansion: expansionOf,
            tint: (record, index) => {
                const color = recordColor(record);
                if (color) return colorClass(color, 'tint');
                return resource.table.striped && index % 2 === 1 ? 'bg-muted' : undefined;
            },
            click: (event, row) => {
                if (recordClick === 'page') return forwardToRowLink(event);
                if (event.type !== 'click' || !isRowClick(event) || !row.clicks) return;
                if (recordClick === 'select') selection.toggleRow(row.key);
                else if (recordClick === 'expand') toggleExpanded(row.key);
                else latest.current.onPreview(row.key);
            },
        };
    }, [
        selection,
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
        folded,
        menus,
        hasPrimary,
        hasMenu,
        hasFoldedMenu,
        hasRowHooks,
    ]);
    return { rows, stateOf };
}
